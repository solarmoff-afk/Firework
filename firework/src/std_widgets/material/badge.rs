// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use firework_adapter::{AdapterCommand, AdapterResult};

use crate::AdapterClickPhase;
use crate::layout::{Constraints, Size};
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, TOUCH_HIT_GROUP, adapter_command};

const SMALL_BADGE_SIZE: i32 = 6;
const SMALL_BADGE_RADIUS: u16 = 3;

const LARGE_BADGE_HEIGHT: i32 = 16;
const LARGE_BADGE_HORIZONTAL_PADDING: i32 = 4;
const DEFAULT_FONT_SIZE: u8 = 11;

const DEFAULT_BADGE_COLOR: (u8, u8, u8, u8) = (179, 38, 30, 255); // #B3261E
const DEFAULT_TEXT_COLOR: [u8; 3] = [255, 255, 255];

const FLAG_VISIBLE: u8 = 1 << 0;
const FLAG_HAS_TEXT: u8 = 1 << 1;
const FLAG_HAS_TEXT_HANDLE: u8 = 1 << 2;

/// Бейдж уведомлений в стиле Material Design 3
#[derive(Debug, Clone, Copy)]
pub struct MaterialBadge {
    background_handle: usize,
    text_handle: usize,
    position: (i32, i32),
    size: (u16, u16),
    text_size: (u16, u16),
    text_color: [u8; 3],
    font_size: u8,
    z_index: i16,
    flags: u8,
}

impl MaterialBadge {
    pub fn new(layout: u16) -> Option<Self> {
        let background_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => return None,
        };

        let _ = adapter_command(AdapterCommand::SetHitGroup(
            background_handle,
            TOUCH_HIT_GROUP,
        ));

        let _ = adapter_command(AdapterCommand::SetColor(
            background_handle,
            DEFAULT_BADGE_COLOR,
        ));

        let _ = adapter_command(AdapterCommand::SetSize(
            background_handle,
            (SMALL_BADGE_SIZE, SMALL_BADGE_SIZE),
        ));

        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            background_handle,
            (
                SMALL_BADGE_RADIUS,
                SMALL_BADGE_RADIUS,
                SMALL_BADGE_RADIUS,
                SMALL_BADGE_RADIUS,
            ),
        ));

        Some(Self {
            background_handle,
            text_handle: 0,
            position: (0, 0),
            size: (SMALL_BADGE_SIZE as u16, SMALL_BADGE_SIZE as u16),
            text_size: (0, 0),
            text_color: DEFAULT_TEXT_COLOR,
            font_size: DEFAULT_FONT_SIZE,
            z_index: 0,
            flags: FLAG_VISIBLE,
        })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        if self.position != position {
            self.position = position;
            let _ = adapter_command(AdapterCommand::SetPosition(
                self.background_handle,
                position,
            ));
            if (self.flags & FLAG_HAS_TEXT) != 0 {
                self.update_text_position();
            }
        }
        *self
    }

    pub fn color(&mut self, color: (u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(
            self.background_handle,
            (color.0, color.1, color.2, 255),
        ));
        *self
    }

    pub fn color_alpha(&mut self, color: (u8, u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(self.background_handle, color));
        *self
    }

    pub fn text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.text_color = [color.0, color.1, color.2];
        if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
            let _ = adapter_command(AdapterCommand::SetColor(
                self.text_handle,
                (color.0, color.1, color.2, 255),
            ));
        }
        *self
    }

    pub fn font_size(&mut self, size: u16) -> Self {
        let clamped_size = size.clamp(1, u8::MAX as u16) as u8;
        if self.font_size != clamped_size {
            self.font_size = clamped_size;
            if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
                let _ = adapter_command(AdapterCommand::SetFontSize(
                    self.text_handle,
                    clamped_size as u16,
                ));

                if (self.flags & FLAG_HAS_TEXT) != 0 {
                    self.measure_and_update_layout();
                }
            }
        }
        *self
    }

    pub fn text(&mut self, text: impl AsRef<str>) -> Self {
        let content = text.as_ref();
        if content.is_empty() {
            self.flags &= !FLAG_HAS_TEXT;
            self.text_size = (0, 0);
            if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
                let _ = adapter_command(AdapterCommand::ClearText(self.text_handle));
                let _ = adapter_command(AdapterCommand::SetVisible(self.text_handle, false));
            }

            self.apply_badge_size(SMALL_BADGE_SIZE, SMALL_BADGE_SIZE, SMALL_BADGE_RADIUS);
            return *self;
        }

        if self.ensure_text_handle() {
            self.flags |= FLAG_HAS_TEXT;
            let _ = adapter_command(AdapterCommand::ClearText(self.text_handle));
            let _ = adapter_command(AdapterCommand::PushText {
                handle: self.text_handle,
                text: content,
                mode: 0,
            });

            let is_visible = (self.flags & FLAG_VISIBLE) != 0;
            let _ = adapter_command(AdapterCommand::SetVisible(self.text_handle, is_visible));
            self.measure_and_update_layout();
        }

        *self
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        let was_visible = (self.flags & FLAG_VISIBLE) != 0;
        if was_visible != visible {
            if visible {
                self.flags |= FLAG_VISIBLE;
            } else {
                self.flags &= !FLAG_VISIBLE;
            }
            let _ = adapter_command(AdapterCommand::SetVisible(self.background_handle, visible));
            if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
                let show_text = visible && (self.flags & FLAG_HAS_TEXT) != 0;
                let _ = adapter_command(AdapterCommand::SetVisible(self.text_handle, show_text));
            }
        }
        *self
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.set_z(z_index);
        *self
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.background_handle, group));
        *self
    }

    pub fn __id(&self) -> usize {
        self.background_handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    fn ensure_text_handle(&mut self) -> bool {
        if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
            return true;
        }

        let text_handle = match adapter_command(AdapterCommand::NewText { layout: 1 }) {
            AdapterResult::Handle(handle) => handle,
            _ => return false,
        };

        self.text_handle = text_handle;
        self.flags |= FLAG_HAS_TEXT_HANDLE;

        let _ = adapter_command(AdapterCommand::SetColor(
            text_handle,
            (
                self.text_color[0],
                self.text_color[1],
                self.text_color[2],
                255,
            ),
        ));

        let _ = adapter_command(AdapterCommand::SetFontSize(
            text_handle,
            self.font_size as u16,
        ));

        let _ = adapter_command(AdapterCommand::SetTextAlign(text_handle, 1));
        let _ = adapter_command(AdapterCommand::SetZ(
            text_handle,
            self.z_index.saturating_add(1),
        ));

        true
    }

    fn measure_and_update_layout(&mut self) {
        let (text_width, text_height) =
            match adapter_command(AdapterCommand::MeasureText(self.text_handle)) {
                AdapterResult::Size(width, height) => (width as i32, height as i32),
                _ => (12, 12),
            };
        let _ = adapter_command(AdapterCommand::SetSize(
            self.text_handle,
            (text_width, text_height),
        ));

        self.text_size = (
            text_width.clamp(0, u16::MAX as i32) as u16,
            text_height.clamp(0, u16::MAX as i32) as u16,
        );

        let badge_width = LARGE_BADGE_HEIGHT.max(text_width + LARGE_BADGE_HORIZONTAL_PADDING * 2);
        let badge_height = LARGE_BADGE_HEIGHT.max(text_height + 2);
        let radius = ((badge_height / 2).max(1)) as u16;

        self.apply_badge_size(badge_width, badge_height, radius);
        self.update_text_position();
    }

    fn apply_badge_size(&mut self, width: i32, height: i32, radius: u16) {
        let next_size = (
            width.clamp(0, u16::MAX as i32) as u16,
            height.clamp(0, u16::MAX as i32) as u16,
        );

        if self.size != next_size {
            self.size = next_size;
            let _ = adapter_command(AdapterCommand::SetSize(
                self.background_handle,
                (self.size.0 as i32, self.size.1 as i32),
            ));
            let _ = adapter_command(AdapterCommand::SetCornerRadius(
                self.background_handle,
                (radius, radius, radius, radius),
            ));
        }
    }

    fn update_text_position(&self) {
        if (self.flags & FLAG_HAS_TEXT_HANDLE) == 0 {
            return;
        }

        let text_x = self.position.0 + (self.size.0 as i32) / 2;
        let text_y =
            self.position.1 + ((self.size.1 as i32) - (self.text_size.1 as i32)).max(0) / 2;

        let _ = adapter_command(AdapterCommand::SetPosition(
            self.text_handle,
            (text_x, text_y),
        ));
    }
}

impl Widget for MaterialBadge {
    fn position(&mut self, position: (i32, i32)) {
        MaterialBadge::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialBadge::visible(self, state);
    }

    fn unmount(self) {
        if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
            let _ = adapter_command(AdapterCommand::SetVisible(self.text_handle, false));
            let _ = adapter_command(AdapterCommand::Remove(self.text_handle));
        }
        let _ = adapter_command(AdapterCommand::SetVisible(self.background_handle, false));
        let _ = adapter_command(AdapterCommand::Remove(self.background_handle));
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        Size {
            width: (self.size.0 as i32).clamp(constraints.min_width, constraints.max_width),
            height: (self.size.1 as i32).clamp(constraints.min_height, constraints.max_height),
        }
    }

    fn get_z_size(&mut self) -> i16 {
        2
    }

    fn set_z(&mut self, z_index: i16) {
        self.z_index = z_index;
        let _ = adapter_command(AdapterCommand::SetZ(self.background_handle, z_index));
        if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
            let _ = adapter_command(AdapterCommand::SetZ(
                self.text_handle,
                z_index.saturating_add(1),
            ));
        }
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.background_handle,
            vcanvas_handle,
        ));
        if (self.flags & FLAG_HAS_TEXT_HANDLE) != 0 {
            let _ = adapter_command(AdapterCommand::SharedVCanvas(
                self.text_handle,
                vcanvas_handle,
            ));
        }
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}

    fn __tick(&mut self, _delta_ms: u32) -> bool {
        false
    }
}
