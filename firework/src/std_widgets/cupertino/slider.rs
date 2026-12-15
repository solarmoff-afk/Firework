// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use core::cell::Cell;

use firework_adapter::{AdapterClickPhase, AdapterCommand, AdapterResult};

use crate::layout::{Constraints, Size};
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, TOUCH_HIT_GROUP, adapter_command};

const SLIDER_HEIGHT: i32 = 44;
const TRACK_HEIGHT: i32 = 4;
const TRACK_RADIUS: u16 = 2;
const THUMB_DIAMETER: i32 = 28;
const THUMB_RADIUS: u16 = 14;

const DEFAULT_SLIDER_WIDTH: u16 = 176;
const DEFAULT_MINIMUM_VALUE: i32 = 0;
const DEFAULT_MAXIMUM_VALUE: i32 = 100;

const DEFAULT_ACTIVE_COLOR: [u8; 3] = [0, 122, 255]; // #007AFF
const DEFAULT_INACTIVE_COLOR: [u8; 3] = [216, 216, 220]; // #D8D8DC
const DEFAULT_THUMB_COLOR: [u8; 3] = [255, 255, 255];

const FLAG_VISIBLE: u8 = 1 << 0;
const FLAG_SLIDE_PENDING: u8 = 1 << 1;

/// Слайдер в стиле iOS/Cupertino
#[derive(Debug, Clone)]
pub struct CupertinoSlider {
    hit_handle: usize,
    active_track_handle: usize,
    inactive_track_handle: usize,
    thumb_handle: usize,
    position: (i32, i32),
    minimum_value: i32,
    maximum_value: i32,
    current_value: Cell<i32>,
    steps: i32,
    slider_width: u16,
    active_color: [u8; 3],
    inactive_color: [u8; 3],
    thumb_color: [u8; 3],
    flags: Cell<u8>,
}

impl CupertinoSlider {
    pub fn new(layout: u16) -> Option<Self> {
        let hit_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => return None,
        };

        let active_track_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => {
                let _ = adapter_command(AdapterCommand::Remove(hit_handle));
                return None;
            }
        };

        let inactive_track_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => {
                let _ = adapter_command(AdapterCommand::Remove(active_track_handle));
                let _ = adapter_command(AdapterCommand::Remove(hit_handle));
                return None;
            }
        };

        let thumb_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => {
                let _ = adapter_command(AdapterCommand::Remove(inactive_track_handle));
                let _ = adapter_command(AdapterCommand::Remove(active_track_handle));
                let _ = adapter_command(AdapterCommand::Remove(hit_handle));
                return None;
            }
        };

        let _ = adapter_command(AdapterCommand::SetHitGroup(hit_handle, TOUCH_HIT_GROUP));
        let _ = adapter_command(AdapterCommand::SetColor(hit_handle, (0, 0, 0, 0)));
        let _ = adapter_command(AdapterCommand::SetSize(
            hit_handle,
            (DEFAULT_SLIDER_WIDTH as i32, SLIDER_HEIGHT),
        ));

        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            active_track_handle,
            (TRACK_RADIUS, TRACK_RADIUS, TRACK_RADIUS, TRACK_RADIUS),
        ));
        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            inactive_track_handle,
            (TRACK_RADIUS, TRACK_RADIUS, TRACK_RADIUS, TRACK_RADIUS),
        ));

        let _ = adapter_command(AdapterCommand::SetSize(
            thumb_handle,
            (THUMB_DIAMETER, THUMB_DIAMETER),
        ));
        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            thumb_handle,
            (THUMB_RADIUS, THUMB_RADIUS, THUMB_RADIUS, THUMB_RADIUS),
        ));
        let _ = adapter_command(AdapterCommand::SetBorder(thumb_handle, 1, (0, 0, 0, 16)));
        let _ = adapter_command(AdapterCommand::SetShadowOffset(thumb_handle, (0, 3)));
        let _ = adapter_command(AdapterCommand::SetShadowBlur(thumb_handle, 8));
        let _ = adapter_command(AdapterCommand::SetShadowColor(thumb_handle, (0, 0, 0, 38)));

        let instance = Self {
            hit_handle,
            active_track_handle,
            inactive_track_handle,
            thumb_handle,
            position: (0, 0),
            minimum_value: DEFAULT_MINIMUM_VALUE,
            maximum_value: DEFAULT_MAXIMUM_VALUE,
            current_value: Cell::new(DEFAULT_MINIMUM_VALUE),
            steps: 0,
            slider_width: DEFAULT_SLIDER_WIDTH,
            active_color: DEFAULT_ACTIVE_COLOR,
            inactive_color: DEFAULT_INACTIVE_COLOR,
            thumb_color: DEFAULT_THUMB_COLOR,
            flags: Cell::new(FLAG_VISIBLE),
        };
        instance.sync_colors();
        instance.sync_geometry();

        Some(instance)
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        if self.position != position {
            self.position = position;
            self.sync_geometry();
        }
        self.clone()
    }

    pub fn width(&mut self, width: i32) -> Self {
        let clamped_width = width.clamp(THUMB_DIAMETER, u16::MAX as i32) as u16;
        if self.slider_width != clamped_width {
            self.slider_width = clamped_width;
            let _ = adapter_command(AdapterCommand::SetSize(
                self.hit_handle,
                (self.slider_width as i32, SLIDER_HEIGHT),
            ));
            self.sync_geometry();
        }
        self.clone()
    }

    pub fn minimum(&mut self, minimum: i32) -> Self {
        if self.minimum_value != minimum {
            self.minimum_value = minimum;
            if self.maximum_value < self.minimum_value {
                self.maximum_value = self.minimum_value;
            }
            let snapped = self.snap_value(self.current_value.get());
            self.current_value.set(snapped);
            self.sync_geometry();
        }
        self.clone()
    }

    pub fn maximum(&mut self, maximum: i32) -> Self {
        if self.maximum_value != maximum {
            self.maximum_value = maximum.max(self.minimum_value);
            let snapped = self.snap_value(self.current_value.get());
            self.current_value.set(snapped);
            self.sync_geometry();
        }
        self.clone()
    }

    pub fn value(&mut self, value: i32) -> Self {
        let snapped = self.snap_value(value);
        if self.current_value.get() != snapped {
            self.current_value.set(snapped);
            self.sync_geometry();
        }
        self.clone()
    }

    pub fn steps(&mut self, steps: Option<i32>) -> Self {
        let next_steps = match steps {
            Some(count) if count > 0 => count,
            _ => 0,
        };
        if self.steps != next_steps {
            self.steps = next_steps;
            let snapped = self.snap_value(self.current_value.get());
            self.current_value.set(snapped);
            self.sync_geometry();
        }
        self.clone()
    }

    pub fn active_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.active_color = [color.0, color.1, color.2];
        self.sync_colors();
        self.clone()
    }

    pub fn inactive_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.inactive_color = [color.0, color.1, color.2];
        self.sync_colors();
        self.clone()
    }

    pub fn thumb_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.thumb_color = [color.0, color.1, color.2];
        self.sync_colors();
        self.clone()
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        let current_flags = self.flags.get();
        let was_visible = (current_flags & FLAG_VISIBLE) != 0;
        if was_visible != visible {
            if visible {
                self.flags.set(current_flags | FLAG_VISIBLE);
            } else {
                self.flags.set(current_flags & !FLAG_VISIBLE);
            }
            let _ = adapter_command(AdapterCommand::SetVisible(self.hit_handle, visible));
            self.sync_geometry();
        }
        self.clone()
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.set_z(z_index);
        self.clone()
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.hit_handle, group));
        self.clone()
    }

    pub fn current_value(&self) -> i32 {
        self.current_value.get()
    }

    pub fn __id(&self) -> usize {
        self.hit_handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    fn snap_value(&self, raw_value: i32) -> i32 {
        let clamped = raw_value.clamp(self.minimum_value, self.maximum_value);
        if self.steps <= 0 || self.maximum_value <= self.minimum_value {
            return clamped;
        }

        let range = (self.maximum_value as i64) - (self.minimum_value as i64);
        let divisions = self.steps as i64;
        let offset = (clamped as i64) - (self.minimum_value as i64);
        let step_index = (offset * divisions + range / 2) / range;
        let snapped_offset = (step_index * range + divisions / 2) / divisions;
        ((self.minimum_value as i64) + snapped_offset) as i32
    }

    fn value_from_pointer_x(&self, pointer_x: u32) -> i32 {
        if self.maximum_value <= self.minimum_value {
            return self.minimum_value;
        }

        let half_thumb = THUMB_DIAMETER / 2;
        let travel_width = ((self.slider_width as i64) - (THUMB_DIAMETER as i64)).max(1);
        let local_x = ((pointer_x as i64) - (self.position.0 as i64) - (half_thumb as i64))
            .clamp(0, travel_width);

        let range = (self.maximum_value as i64) - (self.minimum_value as i64);
        if self.steps > 0 {
            let divisions = self.steps as i64;
            let step_index = (local_x * divisions + travel_width / 2) / travel_width;
            let snapped_offset = (step_index * range + divisions / 2) / divisions;
            ((self.minimum_value as i64) + snapped_offset) as i32
        } else {
            let mapped_offset = (local_x * range + travel_width / 2) / travel_width;
            ((self.minimum_value as i64) + mapped_offset) as i32
        }
    }

    fn sync_colors(&self) {
        let _ = adapter_command(AdapterCommand::SetColor(
            self.active_track_handle,
            (
                self.active_color[0],
                self.active_color[1],
                self.active_color[2],
                255,
            ),
        ));
        let _ = adapter_command(AdapterCommand::SetColor(
            self.inactive_track_handle,
            (
                self.inactive_color[0],
                self.inactive_color[1],
                self.inactive_color[2],
                255,
            ),
        ));
        let _ = adapter_command(AdapterCommand::SetColor(
            self.thumb_handle,
            (
                self.thumb_color[0],
                self.thumb_color[1],
                self.thumb_color[2],
                255,
            ),
        ));
    }

    fn sync_geometry(&self) {
        let is_visible = (self.flags.get() & FLAG_VISIBLE) != 0;
        let _ = adapter_command(AdapterCommand::SetPosition(self.hit_handle, self.position));

        let total_width = self.slider_width as i32;
        let travel_width = ((total_width as i64) - (THUMB_DIAMETER as i64)).max(1);
        let half_thumb = THUMB_DIAMETER / 2;

        let thumb_offset_x = if self.maximum_value > self.minimum_value {
            let range = (self.maximum_value as i64) - (self.minimum_value as i64);
            let clamped = (self.current_value.get() as i64)
                .clamp(self.minimum_value as i64, self.maximum_value as i64);
            let value_offset = clamped - (self.minimum_value as i64);
            ((value_offset * travel_width + range / 2) / range) as i32
        } else {
            0
        };

        let track_top = self.position.1 + (SLIDER_HEIGHT - TRACK_HEIGHT) / 2;
        let thumb_left = self.position.0 + thumb_offset_x;
        let thumb_top = self.position.1 + (SLIDER_HEIGHT - THUMB_DIAMETER) / 2;
        let thumb_center_x = thumb_left + half_thumb;

        let active_width = (thumb_center_x - self.position.0).max(0);
        let inactive_width = (self.position.0 + total_width - thumb_center_x).max(0);

        let _ = adapter_command(AdapterCommand::SetVisible(self.thumb_handle, is_visible));
        let _ = adapter_command(AdapterCommand::SetPosition(
            self.thumb_handle,
            (thumb_left, thumb_top),
        ));

        if is_visible && active_width > 0 {
            let _ = adapter_command(AdapterCommand::SetVisible(self.active_track_handle, true));
            let _ = adapter_command(AdapterCommand::SetPosition(
                self.active_track_handle,
                (self.position.0, track_top),
            ));
            let _ = adapter_command(AdapterCommand::SetSize(
                self.active_track_handle,
                (active_width, TRACK_HEIGHT),
            ));
        } else {
            let _ = adapter_command(AdapterCommand::SetVisible(self.active_track_handle, false));
        }

        if is_visible && inactive_width > 0 {
            let _ = adapter_command(AdapterCommand::SetVisible(self.inactive_track_handle, true));
            let _ = adapter_command(AdapterCommand::SetPosition(
                self.inactive_track_handle,
                (thumb_center_x, track_top),
            ));
            let _ = adapter_command(AdapterCommand::SetSize(
                self.inactive_track_handle,
                (inactive_width, TRACK_HEIGHT),
            ));
        } else {
            let _ = adapter_command(AdapterCommand::SetVisible(
                self.inactive_track_handle,
                false,
            ));
        }
    }
}

impl Widget for CupertinoSlider {
    fn position(&mut self, position: (i32, i32)) {
        CupertinoSlider::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        CupertinoSlider::visible(self, state);
    }

    fn unmount(self) {
        let _ = adapter_command(AdapterCommand::SetVisible(self.hit_handle, false));
        let _ = adapter_command(AdapterCommand::Remove(self.hit_handle));
        let _ = adapter_command(AdapterCommand::SetVisible(self.thumb_handle, false));
        let _ = adapter_command(AdapterCommand::Remove(self.thumb_handle));
        let _ = adapter_command(AdapterCommand::SetVisible(
            self.inactive_track_handle,
            false,
        ));
        let _ = adapter_command(AdapterCommand::Remove(self.inactive_track_handle));
        let _ = adapter_command(AdapterCommand::SetVisible(self.active_track_handle, false));
        let _ = adapter_command(AdapterCommand::Remove(self.active_track_handle));
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        let clamped_width = (self.slider_width as i32)
            .clamp(constraints.min_width, constraints.max_width)
            .clamp(THUMB_DIAMETER, u16::MAX as i32) as u16;
        if self.slider_width != clamped_width {
            self.slider_width = clamped_width;
            let _ = adapter_command(AdapterCommand::SetSize(
                self.hit_handle,
                (self.slider_width as i32, SLIDER_HEIGHT),
            ));
            self.sync_geometry();
        }

        Size {
            width: self.slider_width as i32,
            height: SLIDER_HEIGHT.clamp(constraints.min_height, constraints.max_height),
        }
    }

    fn get_z_size(&mut self) -> i16 {
        4
    }

    fn set_z(&mut self, z_index: i16) {
        let _ = adapter_command(AdapterCommand::SetZ(self.inactive_track_handle, z_index));
        let _ = adapter_command(AdapterCommand::SetZ(
            self.active_track_handle,
            z_index.saturating_add(1),
        ));
        let _ = adapter_command(AdapterCommand::SetZ(
            self.thumb_handle,
            z_index.saturating_add(2),
        ));
        let _ = adapter_command(AdapterCommand::SetZ(
            self.hit_handle,
            z_index.saturating_add(3),
        ));
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.active_track_handle,
            vcanvas_handle,
        ));
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.inactive_track_handle,
            vcanvas_handle,
        ));
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.thumb_handle,
            vcanvas_handle,
        ));
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.hit_handle,
            vcanvas_handle,
        ));
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, position: (u32, u32), phase: AdapterClickPhase) {
        if matches!(phase, AdapterClickPhase::Began | AdapterClickPhase::Moved) {
            let next_value = self.value_from_pointer_x(position.0);
            if next_value != self.current_value.get() {
                self.current_value.set(next_value);
                self.flags.set(self.flags.get() | FLAG_SLIDE_PENDING);
                self.sync_geometry();
            }
        }
    }

    fn __tick(&mut self, _delta: u32) -> bool {
        let current_flags = self.flags.get();
        if (current_flags & FLAG_SLIDE_PENDING) != 0 {
            self.flags.set(current_flags & !FLAG_SLIDE_PENDING);
            return true;
        }
        false
    }
}
