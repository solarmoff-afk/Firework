// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use firework_adapter::{AdapterCommand, AdapterResult, RippleParams};

use crate::AdapterClickPhase;
use crate::easing::{in_back, out_back, out_quad};
use crate::layout::{Constraints, Size};
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, TOUCH_HIT_GROUP, adapter_command};

const TRACK_WIDTH: i32 = 52;
const TRACK_HEIGHT: i32 = 32;
const TRACK_CORNER_RADIUS: u16 = 16;
const TRACK_OUTLINE_WIDTH: u16 = 2;

const INACTIVE_THUMB_DIAMETER: f32 = 16.0;
const ACTIVE_THUMB_DIAMETER: f32 = 24.0;
const TRANSITIONAL_THUMB_WIDTH: f32 = 34.0;
const TRANSITIONAL_THUMB_HEIGHT: f32 = 22.0;

const TOGGLE_DURATION_MS: f32 = 300.0;
const RIPPLE_RADIUS: u32 = 20;

const FLAG_TARGET_VALUE: u8 = 1 << 0;
const FLAG_FORWARD_DIRECTION: u8 = 1 << 1;
const FLAG_ANIMATING: u8 = 1 << 2;
const FLAG_INITIALIZED: u8 = 1 << 3;
const FLAG_VISIBLE: u8 = 1 << 4;

const DEFAULT_ACTIVE_TRACK_COLOR: [u8; 3] = [103, 80, 164];
const DEFAULT_INACTIVE_TRACK_COLOR: [u8; 3] = [230, 224, 233];
const DEFAULT_ACTIVE_THUMB_COLOR: [u8; 3] = [255, 255, 255];
const DEFAULT_INACTIVE_THUMB_COLOR: [u8; 3] = [121, 116, 126];
const DEFAULT_OUTLINE_COLOR: [u8; 3] = [121, 116, 126];

/// Переключатель в стиле Material Design 3
#[derive(Debug, Clone, Copy)]
pub struct MaterialSwitch {
    track_handle: usize,
    thumb_handle: usize,
    position: (i32, i32),
    progress: f32,
    active_track_color: [u8; 3],
    inactive_track_color: [u8; 3],
    active_thumb_color: [u8; 3],
    inactive_thumb_color: [u8; 3],
    outline_color: [u8; 3],
    flags: u8,
}

impl MaterialSwitch {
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
            (
                TRACK_CORNER_RADIUS,
                TRACK_CORNER_RADIUS,
                TRACK_CORNER_RADIUS,
                TRACK_CORNER_RADIUS,
            ),
        ));

        let instance = Self {
            track_handle,
            thumb_handle,
            position: (0, 0),
            progress: 0.0,
            active_track_color: DEFAULT_ACTIVE_TRACK_COLOR,
            inactive_track_color: DEFAULT_INACTIVE_TRACK_COLOR,
            active_thumb_color: DEFAULT_ACTIVE_THUMB_COLOR,
            inactive_thumb_color: DEFAULT_INACTIVE_THUMB_COLOR,
            outline_color: DEFAULT_OUTLINE_COLOR,
            flags: FLAG_VISIBLE,
        };
        instance.sync_visuals();

        Some(instance)
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        if self.position != position {
            self.position = position;
            self.sync_geometry();
        }
        *self
    }

    pub fn value(&mut self, enabled: bool) -> Self {
        let is_initialized = (self.flags & FLAG_INITIALIZED) != 0;
        let previous_target = (self.flags & FLAG_TARGET_VALUE) != 0;

        if !is_initialized {
            self.flags |= FLAG_INITIALIZED;
            if enabled {
                self.flags |= FLAG_TARGET_VALUE | FLAG_FORWARD_DIRECTION;
                self.progress = 1.0;
            } else {
                self.flags &= !(FLAG_TARGET_VALUE | FLAG_FORWARD_DIRECTION);
                self.progress = 0.0;
            }
            self.flags &= !FLAG_ANIMATING;
            self.sync_visuals();
        } else if previous_target != enabled {
            if enabled {
                self.flags |= FLAG_TARGET_VALUE | FLAG_FORWARD_DIRECTION | FLAG_ANIMATING;
            } else {
                self.flags &= !(FLAG_TARGET_VALUE | FLAG_FORWARD_DIRECTION);
                self.flags |= FLAG_ANIMATING;
            }
        }

        *self
    }

    pub fn checked(&mut self, enabled: bool) -> Self {
        self.value(enabled)
    }

    pub fn active_track_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.active_track_color = [color.0, color.1, color.2];
        self.sync_colors();
        *self
    }

    pub fn inactive_track_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.inactive_track_color = [color.0, color.1, color.2];
        self.sync_colors();
        *self
    }

    pub fn active_thumb_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.active_thumb_color = [color.0, color.1, color.2];
        self.sync_colors();
        *self
    }

    pub fn inactive_thumb_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.inactive_thumb_color = [color.0, color.1, color.2];
        self.sync_colors();
        *self
    }

    pub fn outline_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.outline_color = [color.0, color.1, color.2];
        self.sync_colors();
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
            let _ = adapter_command(AdapterCommand::SetVisible(self.track_handle, visible));
            let _ = adapter_command(AdapterCommand::SetVisible(self.thumb_handle, visible));
        }
        *self
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.set_z(z_index);
        *self
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.track_handle, group));
        *self
    }

    pub fn __id(&self) -> usize {
        self.track_handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    fn sync_visuals(&self) {
        self.sync_geometry();
        self.sync_colors();
    }

    fn sync_geometry(&self) {
        let _ = adapter_command(AdapterCommand::SetPosition(
            self.track_handle,
            self.position,
        ));

        let is_forward = (self.flags & FLAG_FORWARD_DIRECTION) != 0;
        let visual_progress = if is_forward {
            out_back(self.progress)
        } else {
            in_back(self.progress)
        };

        let (thumb_width, thumb_height) = evaluate_thumb_size(self.progress, is_forward);

        let track_radius = (TRACK_HEIGHT as f32) * 0.5;
        let track_inner_length = (TRACK_WIDTH as f32) - (track_radius * 2.0);
        let thumb_center_x =
            (self.position.0 as f32) + track_radius + visual_progress * track_inner_length;

        let thumb_left = (thumb_center_x - thumb_width * 0.5).round() as i32;
        let thumb_top =
            self.position.1 + (((TRACK_HEIGHT as f32) - thumb_height) * 0.5).round() as i32;

        let thumb_width_int = thumb_width.round().max(1.0) as i32;
        let thumb_height_int = thumb_height.round().max(1.0) as i32;
        let thumb_radius = ((thumb_height_int / 2).max(1)) as u16;

        let _ = adapter_command(AdapterCommand::SetPosition(
            self.thumb_handle,
            (thumb_left, thumb_top),
        ));
        let _ = adapter_command(AdapterCommand::SetSize(
            self.thumb_handle,
            (thumb_width_int, thumb_height_int),
        ));
        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            self.thumb_handle,
            (thumb_radius, thumb_radius, thumb_radius, thumb_radius),
        ));
    }

    fn sync_colors(&self) {
        let is_forward = (self.flags & FLAG_FORWARD_DIRECTION) != 0;
        let color_progress = if is_forward {
            out_quad(self.progress)
        } else {
            1.0 - out_quad(1.0 - self.progress)
        };

        let track_color = interpolate_rgb(
            self.inactive_track_color,
            self.active_track_color,
            color_progress,
        );
        let thumb_color = interpolate_rgb(
            self.inactive_thumb_color,
            self.active_thumb_color,
            color_progress,
        );

        let _ = adapter_command(AdapterCommand::SetColor(self.track_handle, track_color));
        let _ = adapter_command(AdapterCommand::SetColor(self.thumb_handle, thumb_color));

        let outline_alpha = ((1.0 - color_progress) * 255.0).round().clamp(0.0, 255.0) as u8;
        if outline_alpha == 0 {
            let _ = adapter_command(AdapterCommand::SetBorder(
                self.track_handle,
                0,
                (0, 0, 0, 0),
            ));
        } else {
            let _ = adapter_command(AdapterCommand::SetBorder(
                self.track_handle,
                TRACK_OUTLINE_WIDTH,
                (
                    self.outline_color[0],
                    self.outline_color[1],
                    self.outline_color[2],
                    outline_alpha,
                ),
            ));
        }
    }
}

impl Widget for MaterialSwitch {
    fn position(&mut self, position: (i32, i32)) {
        MaterialSwitch::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialSwitch::visible(self, state);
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

    fn __tick(&mut self, delta_ms: u32) -> bool {
        if (self.flags & FLAG_ANIMATING) == 0 {
            return false;
        }

        let step = (delta_ms as f32) / TOGGLE_DURATION_MS;
        let target_enabled = (self.flags & FLAG_TARGET_VALUE) != 0;

        if target_enabled {
            self.progress = (self.progress + step).min(1.0);
            if self.progress >= 1.0 {
                self.progress = 1.0;
                self.flags &= !FLAG_ANIMATING;
            }
        } else {
            self.progress = (self.progress - step).max(0.0);
            if self.progress <= 0.0 {
                self.progress = 0.0;
                self.flags &= !FLAG_ANIMATING;
            }
        }

        self.sync_visuals();
        false
    }

    fn __on_click(&self, _context: (u32, u32)) {
        let is_forward = (self.flags & FLAG_FORWARD_DIRECTION) != 0;
        let visual_progress = if is_forward {
            out_back(self.progress)
        } else {
            in_back(self.progress)
        };
        let track_radius = (TRACK_HEIGHT as f32) * 0.5;
        let track_inner_length = (TRACK_WIDTH as f32) - (track_radius * 2.0);
        let center_x =
            self.position.0 + (track_radius + visual_progress * track_inner_length).round() as i32;
        let center_y = self.position.1 + (TRACK_HEIGHT / 2);

        let target_enabled = (self.flags & FLAG_TARGET_VALUE) != 0;
        let ripple_color = if target_enabled {
            (
                self.active_track_color[0],
                self.active_track_color[1],
                self.active_track_color[2],
                48,
            )
        } else {
            (
                self.outline_color[0],
                self.outline_color[1],
                self.outline_color[2],
                48,
            )
        };

        let _ = adapter_command(AdapterCommand::Ripple(
            self.track_handle,
            RippleParams {
                center: Some((center_x, center_y)),
                color: ripple_color,
                max_radius: RIPPLE_RADIUS,
                ..Default::default()
            },
        ));
    }

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}

#[inline]
fn interpolate_f32(start_value: f32, end_value: f32, factor: f32) -> f32 {
    start_value + (end_value - start_value) * factor
}

#[inline]
fn interpolate_rgb(first_color: [u8; 3], second_color: [u8; 3], factor: f32) -> (u8, u8, u8, u8) {
    let clamped = factor.clamp(0.0, 1.0);
    let red = interpolate_f32(first_color[0] as f32, second_color[0] as f32, clamped).round() as u8;
    let green =
        interpolate_f32(first_color[1] as f32, second_color[1] as f32, clamped).round() as u8;
    let blue =
        interpolate_f32(first_color[2] as f32, second_color[2] as f32, clamped).round() as u8;
    (red, green, blue, 255)
}

#[inline]
fn evaluate_bezier(control_one: f32, control_two: f32, parameter: f32) -> f32 {
    let inverse = 1.0 - parameter;
    3.0 * inverse * inverse * parameter * control_one
        + 3.0 * inverse * parameter * parameter * control_two
        + parameter * parameter * parameter
}

fn evaluate_cubic_curve(
    control_x_one: f32,
    control_y_one: f32,
    control_x_two: f32,
    control_y_two: f32,
    target_x: f32,
) -> f32 {
    let clamped = target_x.clamp(0.0, 1.0);
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    let mut iteration = 0_u8;

    while iteration < 10 {
        let middle = (low + high) * 0.5;
        let estimated_x = evaluate_bezier(control_x_one, control_x_two, middle);
        if estimated_x < clamped {
            low = middle;
        } else {
            high = middle;
        }
        iteration += 1;
    }

    evaluate_bezier(control_y_one, control_y_two, (low + high) * 0.5)
}

fn evaluate_thumb_size(progress: f32, is_forward: bool) -> (f32, f32) {
    let clamped = progress.clamp(0.0, 1.0);

    if is_forward {
        if clamped < 0.11 {
            let local_progress = clamped / 0.11;
            let eased = evaluate_cubic_curve(0.31, 0.0, 0.56, 1.0, local_progress);
            (
                interpolate_f32(INACTIVE_THUMB_DIAMETER, TRANSITIONAL_THUMB_WIDTH, eased),
                interpolate_f32(INACTIVE_THUMB_DIAMETER, TRANSITIONAL_THUMB_HEIGHT, eased),
            )
        } else if clamped < 0.83 {
            let local_progress = (clamped - 0.11) / 0.72;
            let eased = evaluate_cubic_curve(0.20, 0.0, 0.0, 1.0, local_progress);
            (
                interpolate_f32(TRANSITIONAL_THUMB_WIDTH, ACTIVE_THUMB_DIAMETER, eased),
                interpolate_f32(TRANSITIONAL_THUMB_HEIGHT, ACTIVE_THUMB_DIAMETER, eased),
            )
        } else {
            (ACTIVE_THUMB_DIAMETER, ACTIVE_THUMB_DIAMETER)
        }
    } else if clamped < 0.17 {
        (INACTIVE_THUMB_DIAMETER, INACTIVE_THUMB_DIAMETER)
    } else if clamped < 0.89 {
        let local_progress = (clamped - 0.17) / 0.72;
        let flipped_eased = 1.0 - evaluate_cubic_curve(0.20, 0.0, 0.0, 1.0, 1.0 - local_progress);
        (
            interpolate_f32(
                INACTIVE_THUMB_DIAMETER,
                TRANSITIONAL_THUMB_WIDTH,
                flipped_eased,
            ),
            interpolate_f32(
                INACTIVE_THUMB_DIAMETER,
                TRANSITIONAL_THUMB_HEIGHT,
                flipped_eased,
            ),
        )
    } else {
        let local_progress = (clamped - 0.89) / 0.11;
        let flipped_eased = 1.0 - evaluate_cubic_curve(0.31, 0.0, 0.56, 1.0, 1.0 - local_progress);
        (
            interpolate_f32(
                TRANSITIONAL_THUMB_WIDTH,
                ACTIVE_THUMB_DIAMETER,
                flipped_eased,
            ),
            interpolate_f32(
                TRANSITIONAL_THUMB_HEIGHT,
                ACTIVE_THUMB_DIAMETER,
                flipped_eased,
            ),
        )
    }
}
