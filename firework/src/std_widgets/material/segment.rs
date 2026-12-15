// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use core::cell::Cell;

use firework_adapter::{AdapterClickPhase, AdapterCommand, AdapterResult, RippleParams};

use crate::layout::{Constraints, Size};
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, TOUCH_HIT_GROUP, adapter_command};

const SEGMENT_HEIGHT: i32 = 40;
const SEGMENT_CORNER_RADIUS: u16 = 20;
const MINIMUM_SEGMENT_WIDTH: i32 = 48;
const SEGMENT_HORIZONTAL_PADDING: i32 = 16;
const SEGMENT_VERTICAL_PADDING: i32 = 8;
const DEFAULT_FONT_SIZE: u8 = 14;
const BORDER_WIDTH: u16 = 1;

const DEFAULT_SELECTED_BACKGROUND: [u8; 3] = [232, 222, 248]; // #E8DEF8
const DEFAULT_SELECTED_TEXT_COLOR: [u8; 3] = [29, 25, 43]; // #1D192B
const DEFAULT_UNSELECTED_TEXT_COLOR: [u8; 3] = [29, 27, 32]; // #1D1B20
const DEFAULT_OUTLINE_COLOR: [u8; 3] = [121, 116, 126]; // #79747E
const RIPPLE_ALPHA: u8 = 40;

const ITEM_CONFIGURED: u8 = 1 << 0;
const ITEM_SELECTED: u8 = 1 << 1;

const CORE_MULTI_SELECTION: u8 = 1 << 0;
const CORE_VISIBLE: u8 = 1 << 1;
const CORE_CLICK_PENDING: u8 = 1 << 2;

#[derive(Debug, Clone, Copy)]
struct SegmentItem {
    rect_handle: usize,
    text_handle: usize,
    text_size: (u16, u16),
    flags: u8,
}

impl SegmentItem {
    const fn empty() -> Self {
        Self {
            rect_handle: 0,
            text_handle: 0,
            text_size: (0, 0),
            flags: 0,
        }
    }
}

#[derive(Debug, Clone)]
struct SegmentCore {
    hit_handle: usize,
    position: (i32, i32),
    total_width: u16,
    explicit_width: u16,
    segment_height: u16,
    maximum_selected: usize,
    last_clicked_index: Cell<usize>,
    selected_background: [u8; 3],
    selected_text_color: [u8; 3],
    unselected_text_color: [u8; 3],
    outline_color: [u8; 3],
    font_size: u8,
    z_index: i16,
    vcanvas_handle: Option<usize>,
    layout: u16,
    flags: Cell<u8>,
}

impl SegmentCore {
    fn new(layout: u16) -> Option<Self> {
        let hit_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => return None,
        };

        let _ = adapter_command(AdapterCommand::SetHitGroup(hit_handle, TOUCH_HIT_GROUP));
        let _ = adapter_command(AdapterCommand::SetColor(hit_handle, (0, 0, 0, 0)));
        let _ = adapter_command(AdapterCommand::SetSize(hit_handle, (0, SEGMENT_HEIGHT)));

        Some(Self {
            hit_handle,
            position: (0, 0),
            total_width: 0,
            explicit_width: 0,
            segment_height: SEGMENT_HEIGHT as u16,
            maximum_selected: 0,
            last_clicked_index: Cell::new(0),
            selected_background: DEFAULT_SELECTED_BACKGROUND,
            selected_text_color: DEFAULT_SELECTED_TEXT_COLOR,
            unselected_text_color: DEFAULT_UNSELECTED_TEXT_COLOR,
            outline_color: DEFAULT_OUTLINE_COLOR,
            font_size: DEFAULT_FONT_SIZE,
            z_index: 0,
            vcanvas_handle: None,
            layout,
            flags: Cell::new(CORE_VISIBLE),
        })
    }

    fn set_button(&mut self, segments: &[Cell<SegmentItem>], label: &str, index: usize) {
        let Some(slot_index) = index.checked_sub(1) else {
            return;
        };
        let Some(cell) = segments.get(slot_index) else {
            return;
        };

        let mut item = cell.get();
        if (item.flags & ITEM_CONFIGURED) == 0 {
            let rect_handle = match adapter_command(AdapterCommand::NewRect {
                layout: self.layout,
            }) {
                AdapterResult::Handle(handle) => handle,
                _ => return,
            };

            let text_handle = match adapter_command(AdapterCommand::NewText {
                layout: self.layout,
            }) {
                AdapterResult::Handle(handle) => handle,
                _ => {
                    let _ = adapter_command(AdapterCommand::Remove(rect_handle));
                    return;
                }
            };

            let _ = adapter_command(AdapterCommand::SetFontSize(
                text_handle,
                self.font_size as u16,
            ));
            let _ = adapter_command(AdapterCommand::SetTextAlign(text_handle, 1));

            if let Some(vcanvas) = self.vcanvas_handle {
                let _ = adapter_command(AdapterCommand::SharedVCanvas(rect_handle, vcanvas));
                let _ = adapter_command(AdapterCommand::SharedVCanvas(text_handle, vcanvas));
            }

            item.rect_handle = rect_handle;
            item.text_handle = text_handle;
            item.flags |= ITEM_CONFIGURED;
        }

        let _ = adapter_command(AdapterCommand::ClearText(item.text_handle));
        if !label.is_empty() {
            let _ = adapter_command(AdapterCommand::PushText {
                handle: item.text_handle,
                text: label,
                mode: 0,
            });
            let (measured_width, measured_height) =
                match adapter_command(AdapterCommand::MeasureText(item.text_handle)) {
                    AdapterResult::Size(width, height) => (width as i32, height as i32),
                    _ => (40, 16),
                };
            let _ = adapter_command(AdapterCommand::SetSize(
                item.text_handle,
                (measured_width, measured_height),
            ));
            item.text_size = (
                measured_width.clamp(0, u16::MAX as i32) as u16,
                measured_height.clamp(0, u16::MAX as i32) as u16,
            );
        } else {
            item.text_size = (0, 0);
        }

        cell.set(item);
        self.apply_z(segments, self.z_index);
        self.sync_colors(segments);
        self.relayout(segments, None);
    }

    fn set_selected(&mut self, segments: &[Cell<SegmentItem>], index: usize) {
        let Some(slot_index) = index.checked_sub(1) else {
            return;
        };
        if slot_index >= segments.len() {
            return;
        }

        let is_multi = (self.flags.get() & CORE_MULTI_SELECTION) != 0;
        if !is_multi {
            for (current_index, cell) in segments.iter().enumerate() {
                let mut item = cell.get();
                if current_index == slot_index {
                    item.flags |= ITEM_SELECTED;
                } else {
                    item.flags &= !ITEM_SELECTED;
                }
                cell.set(item);
            }
        } else {
            let mut selected_count = 0usize;
            for cell in segments {
                if (cell.get().flags & ITEM_SELECTED) != 0 {
                    selected_count += 1;
                }
            }

            let mut item = segments[slot_index].get();
            if (item.flags & ITEM_SELECTED) == 0
                && (self.maximum_selected == 0 || selected_count < self.maximum_selected)
            {
                item.flags |= ITEM_SELECTED;
                segments[slot_index].set(item);
            }
        }

        self.sync_colors(segments);
    }

    fn sync_colors(&self, segments: &[Cell<SegmentItem>]) {
        let outline_rgba = (
            self.outline_color[0],
            self.outline_color[1],
            self.outline_color[2],
            255,
        );

        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }

            let is_selected = (item.flags & ITEM_SELECTED) != 0;
            let background_rgba = if is_selected {
                (
                    self.selected_background[0],
                    self.selected_background[1],
                    self.selected_background[2],
                    255,
                )
            } else {
                (0, 0, 0, 0)
            };

            let text_rgba = if is_selected {
                (
                    self.selected_text_color[0],
                    self.selected_text_color[1],
                    self.selected_text_color[2],
                    255,
                )
            } else {
                (
                    self.unselected_text_color[0],
                    self.unselected_text_color[1],
                    self.unselected_text_color[2],
                    255,
                )
            };

            let _ = adapter_command(AdapterCommand::SetColor(item.rect_handle, background_rgba));
            let _ = adapter_command(AdapterCommand::SetBorder(
                item.rect_handle,
                BORDER_WIDTH,
                outline_rgba,
            ));
            let _ = adapter_command(AdapterCommand::SetColor(item.text_handle, text_rgba));
        }
    }

    fn sync_visibility(&self, segments: &[Cell<SegmentItem>]) {
        let is_visible = (self.flags.get() & CORE_VISIBLE) != 0;
        let _ = adapter_command(AdapterCommand::SetVisible(self.hit_handle, is_visible));

        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }
            let _ = adapter_command(AdapterCommand::SetVisible(item.rect_handle, is_visible));
            let _ = adapter_command(AdapterCommand::SetVisible(item.text_handle, is_visible));
        }
    }

    fn relayout(&mut self, segments: &[Cell<SegmentItem>], constraints: Option<Constraints>) {
        let mut configured_count = 0usize;
        let mut max_text_width = 0i32;
        let mut max_text_height = 0i32;

        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) != 0 {
                configured_count += 1;
                max_text_width = max_text_width.max(item.text_size.0 as i32);
                max_text_height = max_text_height.max(item.text_size.1 as i32);
            }
        }

        if configured_count == 0 {
            self.total_width = self.explicit_width;
            let _ = adapter_command(AdapterCommand::SetSize(
                self.hit_handle,
                (self.total_width as i32, self.segment_height as i32),
            ));
            return;
        }

        let mut target_height = SEGMENT_HEIGHT.max(max_text_height + SEGMENT_VERTICAL_PADDING * 2);
        let natural_segment_width =
            MINIMUM_SEGMENT_WIDTH.max(max_text_width + SEGMENT_HORIZONTAL_PADDING * 2);
        let mut target_total_width = if self.explicit_width > 0 {
            self.explicit_width as i32
        } else {
            natural_segment_width * (configured_count as i32)
        };

        if let Some(constraint) = constraints {
            target_total_width =
                target_total_width.clamp(constraint.min_width, constraint.max_width);
            target_height = target_height.clamp(constraint.min_height, constraint.max_height);
        }

        self.total_width = target_total_width.clamp(0, u16::MAX as i32) as u16;
        self.segment_height = target_height.clamp(0, u16::MAX as i32) as u16;

        let _ = adapter_command(AdapterCommand::SetSize(
            self.hit_handle,
            (self.total_width as i32, self.segment_height as i32),
        ));
        let _ = adapter_command(AdapterCommand::SetPosition(self.hit_handle, self.position));

        let base_segment_width = (self.total_width as i32) / (configured_count as i32);
        let width_remainder = (self.total_width as i32) % (configured_count as i32);
        let height_i32 = self.segment_height as i32;
        let is_visible = (self.flags.get() & CORE_VISIBLE) != 0;

        let mut offset_x = 0i32;
        let mut visible_order = 0usize;

        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }

            let extra_pixel = if visible_order < (width_remainder as usize) {
                1
            } else {
                0
            };
            let current_width = base_segment_width + extra_pixel;
            let segment_x = self.position.0 + offset_x;

            let corners = if configured_count == 1 {
                (
                    SEGMENT_CORNER_RADIUS,
                    SEGMENT_CORNER_RADIUS,
                    SEGMENT_CORNER_RADIUS,
                    SEGMENT_CORNER_RADIUS,
                )
            } else if visible_order == 0 {
                (SEGMENT_CORNER_RADIUS, 0, 0, SEGMENT_CORNER_RADIUS)
            } else if visible_order + 1 == configured_count {
                (0, SEGMENT_CORNER_RADIUS, SEGMENT_CORNER_RADIUS, 0)
            } else {
                (0, 0, 0, 0)
            };

            let _ = adapter_command(AdapterCommand::SetVisible(item.rect_handle, is_visible));
            let _ = adapter_command(AdapterCommand::SetPosition(
                item.rect_handle,
                (segment_x, self.position.1),
            ));
            let _ = adapter_command(AdapterCommand::SetSize(
                item.rect_handle,
                (current_width, height_i32),
            ));
            let _ = adapter_command(AdapterCommand::SetCornerRadius(item.rect_handle, corners));

            let text_x = segment_x + current_width / 2;
            let text_y = self.position.1 + (height_i32 - (item.text_size.1 as i32)).max(0) / 2;

            let _ = adapter_command(AdapterCommand::SetVisible(item.text_handle, is_visible));
            let _ = adapter_command(AdapterCommand::SetPosition(
                item.text_handle,
                (text_x, text_y),
            ));

            offset_x += current_width;
            visible_order += 1;
        }
    }

    fn update_positions(&self, segments: &[Cell<SegmentItem>]) {
        let _ = adapter_command(AdapterCommand::SetPosition(self.hit_handle, self.position));

        let mut configured_count = 0usize;
        for cell in segments {
            if (cell.get().flags & ITEM_CONFIGURED) != 0 {
                configured_count += 1;
            }
        }
        if configured_count == 0 {
            return;
        }

        let base_segment_width = (self.total_width as i32) / (configured_count as i32);
        let width_remainder = (self.total_width as i32) % (configured_count as i32);
        let height_i32 = self.segment_height as i32;

        let mut offset_x = 0i32;
        let mut visible_order = 0usize;

        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }

            let extra_pixel = if visible_order < (width_remainder as usize) {
                1
            } else {
                0
            };
            let current_width = base_segment_width + extra_pixel;
            let segment_x = self.position.0 + offset_x;

            let _ = adapter_command(AdapterCommand::SetPosition(
                item.rect_handle,
                (segment_x, self.position.1),
            ));

            let text_x = segment_x + current_width / 2;
            let text_y = self.position.1 + (height_i32 - (item.text_size.1 as i32)).max(0) / 2;

            let _ = adapter_command(AdapterCommand::SetPosition(
                item.text_handle,
                (text_x, text_y),
            ));

            offset_x += current_width;
            visible_order += 1;
        }
    }

    fn apply_z(&mut self, segments: &[Cell<SegmentItem>], z_index: i16) {
        self.z_index = z_index;
        let mut current_z = z_index;

        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }
            let _ = adapter_command(AdapterCommand::SetZ(item.rect_handle, current_z));
            let _ = adapter_command(AdapterCommand::SetZ(
                item.text_handle,
                current_z.saturating_add(1),
            ));
            current_z = current_z.saturating_add(2);
        }

        let _ = adapter_command(AdapterCommand::SetZ(self.hit_handle, current_z));
    }

    fn apply_vcanvas(&self, segments: &[Cell<SegmentItem>], vcanvas_handle: usize) {
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.hit_handle,
            vcanvas_handle,
        ));
        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }
            let _ = adapter_command(AdapterCommand::SharedVCanvas(
                item.rect_handle,
                vcanvas_handle,
            ));
            let _ = adapter_command(AdapterCommand::SharedVCanvas(
                item.text_handle,
                vcanvas_handle,
            ));
        }
    }

    fn unmount(&self, segments: &[Cell<SegmentItem>]) {
        let _ = adapter_command(AdapterCommand::SetVisible(self.hit_handle, false));
        let _ = adapter_command(AdapterCommand::Remove(self.hit_handle));

        for cell in segments {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }
            let _ = adapter_command(AdapterCommand::SetVisible(item.text_handle, false));
            let _ = adapter_command(AdapterCommand::Remove(item.text_handle));
            let _ = adapter_command(AdapterCommand::SetVisible(item.rect_handle, false));
            let _ = adapter_command(AdapterCommand::Remove(item.rect_handle));
        }
    }

    fn handle_touch(
        &self,
        segments: &[Cell<SegmentItem>],
        pointer_position: (u32, u32),
        phase: AdapterClickPhase,
    ) {
        if !matches!(phase, AdapterClickPhase::Ended) {
            return;
        }

        let mut configured_count = 0usize;
        for cell in segments {
            if (cell.get().flags & ITEM_CONFIGURED) != 0 {
                configured_count += 1;
            }
        }
        if configured_count == 0 {
            return;
        }

        let base_segment_width = (self.total_width as i32) / (configured_count as i32);
        let width_remainder = (self.total_width as i32) % (configured_count as i32);
        let local_x = (pointer_position.0 as i32) - self.position.0;

        let mut offset_x = 0i32;
        let mut visible_order = 0usize;
        let mut clicked_slot: Option<usize> = None;

        for (slot_index, cell) in segments.iter().enumerate() {
            let item = cell.get();
            if (item.flags & ITEM_CONFIGURED) == 0 {
                continue;
            }

            let extra_pixel = if visible_order < (width_remainder as usize) {
                1
            } else {
                0
            };
            let current_width = base_segment_width + extra_pixel;

            if local_x >= offset_x && local_x < offset_x + current_width {
                clicked_slot = Some(slot_index);
                break;
            }

            offset_x += current_width;
            visible_order += 1;
        }

        let Some(target_slot) = clicked_slot else {
            return;
        };

        let is_multi = (self.flags.get() & CORE_MULTI_SELECTION) != 0;
        let mut selection_changed = false;

        if !is_multi {
            for (slot_index, cell) in segments.iter().enumerate() {
                let mut item = cell.get();
                let next_selected = slot_index == target_slot;
                let was_selected = (item.flags & ITEM_SELECTED) != 0;
                if was_selected != next_selected {
                    if next_selected {
                        item.flags |= ITEM_SELECTED;
                    } else {
                        item.flags &= !ITEM_SELECTED;
                    }
                    cell.set(item);
                    selection_changed = true;
                }
            }
        } else {
            let mut item = segments[target_slot].get();
            let was_selected = (item.flags & ITEM_SELECTED) != 0;

            if was_selected {
                item.flags &= !ITEM_SELECTED;
                segments[target_slot].set(item);
                selection_changed = true;
            } else {
                let mut selected_count = 0usize;
                for cell in segments {
                    if (cell.get().flags & ITEM_SELECTED) != 0 {
                        selected_count += 1;
                    }
                }

                if self.maximum_selected == 0 || selected_count < self.maximum_selected {
                    item.flags |= ITEM_SELECTED;
                    segments[target_slot].set(item);
                    selection_changed = true;
                }
            }
        }

        if selection_changed {
            self.sync_colors(segments);
        } else if is_multi {
            return;
        }

        let target_item = segments[target_slot].get();
        let ripple_color = if (target_item.flags & ITEM_SELECTED) != 0 {
            (
                self.selected_text_color[0],
                self.selected_text_color[1],
                self.selected_text_color[2],
                RIPPLE_ALPHA,
            )
        } else {
            (
                self.unselected_text_color[0],
                self.unselected_text_color[1],
                self.unselected_text_color[2],
                RIPPLE_ALPHA,
            )
        };

        let _ = adapter_command(AdapterCommand::Ripple(
            target_item.rect_handle,
            RippleParams {
                center: Some((pointer_position.0 as i32, pointer_position.1 as i32)),
                color: ripple_color,
                ..Default::default()
            },
        ));

        self.last_clicked_index.set(target_slot + 1);
        self.flags.set(self.flags.get() | CORE_CLICK_PENDING);
    }

    fn tick(&self) -> bool {
        let current_flags = self.flags.get();
        if (current_flags & CORE_CLICK_PENDING) != 0 {
            self.flags.set(current_flags & !CORE_CLICK_PENDING);
            return true;
        }
        false
    }
}

/// Сегментная кнопка Material Design 3 со статическим массивом
#[derive(Debug, Clone)]
pub struct MaterialSegment<const SEGMENT_COUNT: usize> {
    core: SegmentCore,
    segments: [Cell<SegmentItem>; SEGMENT_COUNT],
}

impl<const SEGMENT_COUNT: usize> MaterialSegment<SEGMENT_COUNT> {
    const EMPTY_SEGMENT: Cell<SegmentItem> = Cell::new(SegmentItem::empty());

    pub fn new(layout: u16) -> Option<Self> {
        let core = SegmentCore::new(layout)?;
        Some(Self {
            core,
            segments: [Self::EMPTY_SEGMENT; SEGMENT_COUNT],
        })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        if self.core.position != position {
            self.core.position = position;
            self.core.update_positions(&self.segments);
        }
        self.clone()
    }

    pub fn width(&mut self, width: i32) -> Self {
        let next_width = width.clamp(0, u16::MAX as i32) as u16;
        if self.core.explicit_width != next_width {
            self.core.explicit_width = next_width;
            self.core.relayout(&self.segments, None);
        }
        self.clone()
    }

    pub fn button(&mut self, label: impl AsRef<str>, index: usize) -> Self {
        self.core.set_button(&self.segments, label.as_ref(), index);
        self.clone()
    }

    pub fn multi_selection(&mut self, enabled: bool) -> Self {
        let current_flags = self.core.flags.get();
        if enabled {
            self.core.flags.set(current_flags | CORE_MULTI_SELECTION);
        } else {
            self.core.flags.set(current_flags & !CORE_MULTI_SELECTION);
        }
        self.clone()
    }

    pub fn max_selected(&mut self, limit: Option<usize>) -> Self {
        self.core.maximum_selected = limit.unwrap_or(0);
        self.clone()
    }

    pub fn selected(&mut self, index: usize) -> Self {
        self.core.set_selected(&self.segments, index);
        self.clone()
    }

    pub fn selected_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.selected_background = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn selected_text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.selected_text_color = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.unselected_text_color = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn outline_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.outline_color = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn font_size(&mut self, size: u16) -> Self {
        let clamped_size = size.clamp(1, u8::MAX as u16) as u8;
        if self.core.font_size != clamped_size {
            self.core.font_size = clamped_size;
            for cell in &self.segments {
                let mut item = cell.get();
                if (item.flags & ITEM_CONFIGURED) != 0 {
                    let _ = adapter_command(AdapterCommand::SetFontSize(
                        item.text_handle,
                        clamped_size as u16,
                    ));
                    let (measured_width, measured_height) =
                        match adapter_command(AdapterCommand::MeasureText(item.text_handle)) {
                            AdapterResult::Size(width, height) => (width as i32, height as i32),
                            _ => (40, 16),
                        };
                    item.text_size = (
                        measured_width.clamp(0, u16::MAX as i32) as u16,
                        measured_height.clamp(0, u16::MAX as i32) as u16,
                    );
                    cell.set(item);
                }
            }
            self.core.relayout(&self.segments, None);
        }
        self.clone()
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        let current_flags = self.core.flags.get();
        let was_visible = (current_flags & CORE_VISIBLE) != 0;
        if was_visible != visible {
            if visible {
                self.core.flags.set(current_flags | CORE_VISIBLE);
            } else {
                self.core.flags.set(current_flags & !CORE_VISIBLE);
            }
            self.core.sync_visibility(&self.segments);
        }
        self.clone()
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.set_z(z_index);
        self.clone()
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.core.hit_handle, group));
        self.clone()
    }

    pub fn last_clicked_index(&self) -> usize {
        self.core.last_clicked_index.get()
    }

    pub fn __id(&self) -> usize {
        self.core.hit_handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }
}

impl<const SEGMENT_COUNT: usize> Widget for MaterialSegment<SEGMENT_COUNT> {
    fn position(&mut self, position: (i32, i32)) {
        MaterialSegment::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialSegment::visible(self, state);
    }

    fn unmount(self) {
        self.core.unmount(&self.segments);
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        self.core.relayout(&self.segments, Some(constraints));
        Size {
            width: self.core.total_width as i32,
            height: self.core.segment_height as i32,
        }
    }

    fn get_z_size(&mut self) -> i16 {
        1 + (SEGMENT_COUNT as i16) * 2
    }

    fn set_z(&mut self, z_index: i16) {
        self.core.apply_z(&self.segments, z_index);
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        self.core.apply_vcanvas(&self.segments, vcanvas_handle);
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, position: (u32, u32), phase: AdapterClickPhase) {
        self.core.handle_touch(&self.segments, position, phase);
    }

    fn __tick(&mut self, _delta_ms: u32) -> bool {
        self.core.tick()
    }
}

/// Динамическая сегментная кнопка Material Design 3 (на векторе, не работает в no-alloc)
#[cfg(not(feature = "no-alloc"))]
#[derive(Debug, Clone)]
pub struct MaterialSegmentDynamic {
    core: SegmentCore,
    segments: Vec<Cell<SegmentItem>>,
}

#[cfg(not(feature = "no-alloc"))]
impl MaterialSegmentDynamic {
    pub fn new(layout: u16) -> Option<Self> {
        let core = SegmentCore::new(layout)?;
        Some(Self {
            core,
            segments: Vec::new(),
        })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        if self.core.position != position {
            self.core.position = position;
            self.core.update_positions(&self.segments);
        }
        self.clone()
    }

    pub fn width(&mut self, width: i32) -> Self {
        let next_width = width.clamp(0, u16::MAX as i32) as u16;
        if self.core.explicit_width != next_width {
            self.core.explicit_width = next_width;
            self.core.relayout(&self.segments, None);
        }
        self.clone()
    }

    pub fn button(&mut self, label: impl AsRef<str>, index: usize) -> Self {
        while self.segments.len() < index {
            self.segments.push(Cell::new(SegmentItem::empty()));
        }
        self.core.set_button(&self.segments, label.as_ref(), index);
        self.clone()
    }

    pub fn multi_selection(&mut self, enabled: bool) -> Self {
        let current_flags = self.core.flags.get();
        if enabled {
            self.core.flags.set(current_flags | CORE_MULTI_SELECTION);
        } else {
            self.core.flags.set(current_flags & !CORE_MULTI_SELECTION);
        }
        self.clone()
    }

    pub fn max_selected(&mut self, limit: Option<usize>) -> Self {
        self.core.maximum_selected = limit.unwrap_or(0);
        self.clone()
    }

    pub fn selected(&mut self, index: usize) -> Self {
        while self.segments.len() < index {
            self.segments.push(Cell::new(SegmentItem::empty()));
        }
        self.core.set_selected(&self.segments, index);
        self.clone()
    }

    pub fn selected_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.selected_background = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn selected_text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.selected_text_color = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.unselected_text_color = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn outline_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.core.outline_color = [color.0, color.1, color.2];
        self.core.sync_colors(&self.segments);
        self.clone()
    }

    pub fn font_size(&mut self, size: u16) -> Self {
        let clamped_size = size.clamp(1, u8::MAX as u16) as u8;
        if self.core.font_size != clamped_size {
            self.core.font_size = clamped_size;
            for cell in &self.segments {
                let mut item = cell.get();
                if (item.flags & ITEM_CONFIGURED) != 0 {
                    let _ = adapter_command(AdapterCommand::SetFontSize(
                        item.text_handle,
                        clamped_size as u16,
                    ));
                    let (measured_width, measured_height) =
                        match adapter_command(AdapterCommand::MeasureText(item.text_handle)) {
                            AdapterResult::Size(width, height) => (width as i32, height as i32),
                            _ => (40, 16),
                        };
                    item.text_size = (
                        measured_width.clamp(0, u16::MAX as i32) as u16,
                        measured_height.clamp(0, u16::MAX as i32) as u16,
                    );
                    cell.set(item);
                }
            }
            self.core.relayout(&self.segments, None);
        }
        self.clone()
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        let current_flags = self.core.flags.get();
        let was_visible = (current_flags & CORE_VISIBLE) != 0;
        if was_visible != visible {
            if visible {
                self.core.flags.set(current_flags | CORE_VISIBLE);
            } else {
                self.core.flags.set(current_flags & !CORE_VISIBLE);
            }
            self.core.sync_visibility(&self.segments);
        }
        self.clone()
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.set_z(z_index);
        self.clone()
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.core.hit_handle, group));
        self.clone()
    }

    pub fn last_clicked_index(&self) -> usize {
        self.core.last_clicked_index.get()
    }

    pub fn __id(&self) -> usize {
        self.core.hit_handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }
}

#[cfg(not(feature = "no-alloc"))]
impl Widget for MaterialSegmentDynamic {
    fn position(&mut self, position: (i32, i32)) {
        MaterialSegmentDynamic::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialSegmentDynamic::visible(self, state);
    }

    fn unmount(self) {
        self.core.unmount(&self.segments);
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        self.core.relayout(&self.segments, Some(constraints));
        Size {
            width: self.core.total_width as i32,
            height: self.core.segment_height as i32,
        }
    }

    fn get_z_size(&mut self) -> i16 {
        1 + (self.segments.len() as i16) * 2
    }

    fn set_z(&mut self, z_index: i16) {
        self.core.apply_z(&self.segments, z_index);
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        self.core.apply_vcanvas(&self.segments, vcanvas_handle);
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __on_touch(&self, position: (u32, u32), phase: AdapterClickPhase) {
        self.core.handle_touch(&self.segments, position, phase);
    }

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __tick(&mut self, _delta_ms: u32) -> bool {
        self.core.tick()
    }
}
