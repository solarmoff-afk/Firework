// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use core::cell::Cell;

use firework_adapter::{AdapterClickPhase, AdapterCommand, AdapterResult};

use crate::easing::{in_out_cubic, smooth_step};
use crate::layout::{Constraints, Size};
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, TOUCH_HIT_GROUP, adapter_command};

const TRACK_WIDTH: i32 = 51;
const TRACK_HEIGHT: i32 = 31;
const TRACK_RADIUS: u16 = 16;

const THUMB_DIAMETER: f32 = 28.0;
const THUMB_EXTENSION: f32 = 7.0;
const THUMB_RADIUS: u16 = 14;

const TOGGLE_DURATION_MS: f32 = 200.0;
const PRESS_DURATION_MS: f32 = 150.0;

const DEFAULT_ACTIVE_TRACK_COLOR: [u8; 3] = [52, 199, 89]; // #34C759
const DEFAULT_INACTIVE_TRACK_COLOR: [u8; 3] = [233, 233, 234]; // #E9E9EA
const DEFAULT_THUMB_COLOR: [u8; 3] = [255, 255, 255];

const FLAG_TARGET_VALUE: u8 = 1 << 0;
const FLAG_ANIMATING_POSITION: u8 = 1 << 1;
const FLAG_PRESSED: u8 = 1 << 2;
const FLAG_ANIMATING_PRESS: u8 = 1 << 3;
const FLAG_INITIALIZED: u8 = 1 << 4;
const FLAG_VISIBLE: u8 = 1 << 5;

/// Переключатель в стиле iOS/Cupertino
#[derive(Debug, Clone)]
pub struct CupertinoSwitch {
    track_handle: usize,
    thumb_handle: usize,
    position: (i32, i32),
    progress: f32,
    press_progress: f32,
    active_track_color: [u8; 3],
    inactive_track_color: [u8; 3],
    thumb_color: [u8; 3],
    flags: Cell<u8>,
}

impl CupertinoSwitch {
    pub fn new(layout: u16) -> Option<Self> {
        let track_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => return None,
        };

        let thumb_handle = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => handle,
            _ => {
                let _ = adapter_command(AdapterCommand::Remove(track_handle));
                return None;
            }
        };

        let _ = adapter_command(AdapterCommand::SetHitGroup(track_handle, TOUCH_HIT_GROUP));
        let _ = adapter_command(AdapterCommand::SetSize(
            track_handle,
            (TRACK_WIDTH, TRACK_HEIGHT),
        ));
        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            track_handle,
            (TRACK_RADIUS, TRACK_RADIUS, TRACK_RADIUS, TRACK_RADIUS),
        ));

        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            thumb_handle,
            (THUMB_RADIUS, THUMB_RADIUS, THUMB_RADIUS, THUMB_RADIUS),
        ));
        let _ = adapter_command(AdapterCommand::SetShadowOffset(thumb_handle, (0, 3)));
        let _ = adapter_command(AdapterCommand::SetShadowBlur(thumb_handle, 8));
        let _ = adapter_command(AdapterCommand::SetShadowColor(thumb_handle, (0, 0, 0, 38)));

        let instance = Self {
            track_handle,
            thumb_handle,
            position: (0, 0),
            progress: 0.0,
            press_progress: 0.0,
            active_track_color: DEFAULT_ACTIVE_TRACK_COLOR,
            inactive_track_color: DEFAULT_INACTIVE_TRACK_COLOR,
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

    pub fn value(&mut self, enabled: bool) -> Self {
        let current_flags = self.flags.get();
        let is_initialized = (current_flags & FLAG_INITIALIZED) != 0;
        let previous_target = (current_flags & FLAG_TARGET_VALUE) != 0;

        if !is_initialized {
            let mut next_flags = current_flags | FLAG_INITIALIZED;
            if enabled {
                next_flags |= FLAG_TARGET_VALUE;
                self.progress = 1.0;
            } else {
                next_flags &= !FLAG_TARGET_VALUE;
                self.progress = 0.0;
            }
            next_flags &= !FLAG_ANIMATING_POSITION;
            self.flags.set(next_flags);
            self.sync_colors();
            self.sync_geometry();
        } else if previous_target != enabled {
            let mut next_flags = current_flags | FLAG_ANIMATING_POSITION;
            if enabled {
                next_flags |= FLAG_TARGET_VALUE;
            } else {
                next_flags &= !FLAG_TARGET_VALUE;
            }
            self.flags.set(next_flags);
        }

        self.clone()
    }

    pub fn checked(&mut self, enabled: bool) -> Self {
        self.value(enabled)
    }

    pub fn active_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.active_track_color = [color.0, color.1, color.2];
        self.sync_colors();
        self.clone()
    }

    pub fn inactive_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.inactive_track_color = [color.0, color.1, color.2];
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
            let _ = adapter_command(AdapterCommand::SetVisible(self.track_handle, visible));
            let _ = adapter_command(AdapterCommand::SetVisible(self.thumb_handle, visible));
        }
        self.clone()
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.set_z(z_index);
        self.clone()
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.track_handle, group));
        self.clone()
    }

    pub fn __id(&self) -> usize {
        self.track_handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    fn sync_colors(&self) {
        let color_progress = in_out_cubic(self.progress);
        let track_color = interpolate_rgb(
            self.inactive_track_color,
            self.active_track_color,
            color_progress,
        );

        let _ = adapter_command(AdapterCommand::SetColor(self.track_handle, track_color));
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
        let _ = adapter_command(AdapterCommand::SetPosition(
            self.track_handle,
            self.position,
        ));

        let visual_progress = smooth_step(self.progress);
        let extension = smooth_step(self.press_progress) * THUMB_EXTENSION;
        let thumb_width = THUMB_DIAMETER + extension;

        let track_radius = (TRACK_HEIGHT as f32) * 0.5;
        let track_inner_length = (TRACK_WIDTH as f32) - (track_radius * 2.0);
        let horizontal_progress = visual_progress * (track_inner_length - extension);

        let thumb_left = (self.position.0 as f32) + track_radius + (extension * 0.5)
            - (thumb_width * 0.5)
            + horizontal_progress;
        let thumb_top = (self.position.1 as f32) + ((TRACK_HEIGHT as f32) - THUMB_DIAMETER) * 0.5;

        let _ = adapter_command(AdapterCommand::SetPosition(
            self.thumb_handle,
            (thumb_left.round() as i32, thumb_top.round() as i32),
        ));
        let _ = adapter_command(AdapterCommand::SetSize(
            self.thumb_handle,
            (thumb_width.round() as i32, THUMB_DIAMETER as i32),
        ));
    }
}

impl Widget for CupertinoSwitch {
    fn position(&mut self, position: (i32, i32)) {
        CupertinoSwitch::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        CupertinoSwitch::visible(self, state);
    }

    fn unmount(self) {
        let _ = adapter_command(AdapterCommand::SetVisible(self.thumb_handle, false));
        let _ = adapter_command(AdapterCommand::Remove(self.thumb_handle));
        let _ = adapter_command(AdapterCommand::SetVisible(self.track_handle, false));
        let _ = adapter_command(AdapterCommand::Remove(self.track_handle));
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        Size {
            width: TRACK_WIDTH.clamp(constraints.min_width, constraints.max_width),
            height: TRACK_HEIGHT.clamp(constraints.min_height, constraints.max_height),
        }
    }

    fn get_z_size(&mut self) -> i16 {
        2
    }

    fn set_z(&mut self, z_index: i16) {
        let _ = adapter_command(AdapterCommand::SetZ(self.track_handle, z_index));
        let _ = adapter_command(AdapterCommand::SetZ(
            self.thumb_handle,
            z_index.saturating_add(1),
        ));
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.track_handle,
            vcanvas_handle,
        ));
        let _ = adapter_command(AdapterCommand::SharedVCanvas(
            self.thumb_handle,
            vcanvas_handle,
        ));
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __on_touch(&self, _position: (u32, u32), phase: AdapterClickPhase) {
        let current_flags = self.flags.get();
        match phase {
            AdapterClickPhase::Began => {
                self.flags
                    .set(current_flags | FLAG_PRESSED | FLAG_ANIMATING_PRESS);
            }
            AdapterClickPhase::Ended | AdapterClickPhase::Cancelled => {
                self.flags
                    .set((current_flags & !FLAG_PRESSED) | FLAG_ANIMATING_PRESS);
            }
            AdapterClickPhase::Moved => {}
        }
    }

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __tick(&mut self, delta_ms: u32) -> bool {
        let mut current_flags = self.flags.get();
        let animating_position = (current_flags & FLAG_ANIMATING_POSITION) != 0;
        let animating_press = (current_flags & FLAG_ANIMATING_PRESS) != 0;

        if !animating_position && !animating_press {
            return false;
        }

        if animating_position {
            let step = (delta_ms as f32) / TOGGLE_DURATION_MS;
            if (current_flags & FLAG_TARGET_VALUE) != 0 {
                self.progress = (self.progress + step).min(1.0);
                if self.progress >= 1.0 {
                    self.progress = 1.0;
                    current_flags &= !FLAG_ANIMATING_POSITION;
                }
            } else {
                self.progress = (self.progress - step).max(0.0);
                if self.progress <= 0.0 {
                    self.progress = 0.0;
                    current_flags &= !FLAG_ANIMATING_POSITION;
                }
            }
            self.sync_colors();
        }

        if animating_press {
            let step = (delta_ms as f32) / PRESS_DURATION_MS;
            if (current_flags & FLAG_PRESSED) != 0 {
                self.press_progress = (self.press_progress + step).min(1.0);
                if self.press_progress >= 1.0 {
                    self.press_progress = 1.0;
                    current_flags &= !FLAG_ANIMATING_PRESS;
                }
            } else {
                self.press_progress = (self.press_progress - step).max(0.0);
                if self.press_progress <= 0.0 {
                    self.press_progress = 0.0;
                    current_flags &= !FLAG_ANIMATING_PRESS;
                }
            }
        }

        self.flags.set(current_flags);
        self.sync_geometry();
        false
    }
}

#[inline]
fn interpolate_rgb(first_color: [u8; 3], second_color: [u8; 3], factor: f32) -> (u8, u8, u8, u8) {
    let clamped = factor.clamp(0.0, 1.0);
    let red = ((first_color[0] as f32)
        + ((second_color[0] as f32) - (first_color[0] as f32)) * clamped)
        .round() as u8;
    let green = ((first_color[1] as f32)
        + ((second_color[1] as f32) - (first_color[1] as f32)) * clamped)
        .round() as u8;
    let blue = ((first_color[2] as f32)
        + ((second_color[2] as f32) - (first_color[2] as f32)) * clamped)
        .round() as u8;
    (red, green, blue, 255)
}
