// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use core::cell::Cell;

use firework_adapter::{AdapterClickPhase, AdapterCommand};

use crate::easing::out_cubic;
use crate::layout::{Constraints, IntoPadding, Size};
use crate::std_widgets::button::DefaultButtonSkin;
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, IntoCornerRadius, IntoSise, adapter_command};

const SYSTEM_BLUE: [u8; 3] = [0, 122, 255]; // #007AFF
const TINTED_ALPHA: u8 = 38;
const PRESSED_OPACITY_SCALE: f32 = 0.4;
const FADE_OUT_DURATION_MS: f32 = 120.0;
const FADE_IN_DURATION_MS: f32 = 180.0;

const FLAG_FILLED: u8 = 1 << 0;
const FLAG_TINTED: u8 = 1 << 1;
const FLAG_CUSTOM_COLOR: u8 = 1 << 2;
const FLAG_CUSTOM_TEXT_COLOR: u8 = 1 << 3;
const FLAG_CUSTOM_PADDING: u8 = 1 << 4;
const FLAG_CUSTOM_RADIUS: u8 = 1 << 5;
const FLAG_CUSTOM_FONT_SIZE: u8 = 1 << 6;
const FLAG_VISIBLE: u8 = 1 << 7;

const ANIMATION_PRESSED: u8 = 1 << 0;
const ANIMATION_RUNNING: u8 = 1 << 1;

/// Кнопка в стиле iOS/Cupertino
#[derive(Debug, Clone)]
pub struct CupertinoButton {
    button: DefaultButtonSkin,
    background_rgba: [u8; 4],
    foreground_rgb: [u8; 3],
    opacity_progress: Cell<f32>,
    style_flags: u8,
    animation_flags: Cell<u8>,
    size_style: u8,
}

impl CupertinoButton {
    pub fn new(layout: u16) -> Option<Self> {
        let button = DefaultButtonSkin::new(layout)?;

        let mut instance = Self {
            button,
            background_rgba: [0, 0, 0, 0],
            foreground_rgb: SYSTEM_BLUE,
            opacity_progress: Cell::new(0.0),
            style_flags: FLAG_VISIBLE,
            animation_flags: Cell::new(0),
            size_style: 2,
        };
        instance.apply_size_style();
        instance.sync_colors();

        Some(instance)
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        self.button.position(position);
        self.clone()
    }

    pub fn width(&mut self, width: i32) -> Self {
        self.button.width(width);
        self.clone()
    }

    pub fn height(&mut self, height: i32) -> Self {
        self.button.height(height);
        self.clone()
    }

    pub fn size<SizeInput: IntoSise>(&mut self, size: SizeInput) -> Self {
        self.button.size(size);
        self.clone()
    }

    pub fn padding<PaddingInput: IntoPadding>(&mut self, padding: PaddingInput) -> Self {
        self.style_flags |= FLAG_CUSTOM_PADDING;
        self.button.padding(padding);
        self.clone()
    }

    /// Размерная пресет линия iOS это:
    ///  - 0 small (28px)
    ///  - 1 medium (34px)
    ///  - 2 = large (44px)
    ///  (Из гайдлайна)
    pub fn size_style(&mut self, style: i32) -> Self {
        let clamped = style.clamp(0, 2) as u8;
        if self.size_style != clamped {
            self.size_style = clamped;
            self.apply_size_style();
        }
        self.clone()
    }

    pub fn filled(&mut self, enabled: bool) -> Self {
        if self.set_style_flag(FLAG_FILLED, enabled) {
            if enabled {
                self.style_flags &= !FLAG_TINTED;
            }
            self.sync_colors();
        }
        self.clone()
    }

    pub fn tinted(&mut self, enabled: bool) -> Self {
        if self.set_style_flag(FLAG_TINTED, enabled) {
            if enabled {
                self.style_flags &= !FLAG_FILLED;
            }
            self.sync_colors();
        }
        self.clone()
    }

    pub fn color(&mut self, color: (u8, u8, u8)) -> Self {
        self.style_flags |= FLAG_CUSTOM_COLOR;
        self.background_rgba = [color.0, color.1, color.2, 255];
        self.apply_animated_colors();
        self.clone()
    }

    pub fn color_alpha(&mut self, color: (u8, u8, u8, u8)) -> Self {
        self.style_flags |= FLAG_CUSTOM_COLOR;
        self.background_rgba = [color.0, color.1, color.2, color.3];
        self.apply_animated_colors();
        self.clone()
    }

    pub fn rounded<RadiusInput: IntoCornerRadius>(&mut self, radius: RadiusInput) -> Self {
        self.style_flags |= FLAG_CUSTOM_RADIUS;
        self.button.rounded(radius);
        self.clone()
    }

    pub fn text(&mut self, text: impl AsRef<str>) -> Self {
        self.button.text(text);
        self.clone()
    }

    pub fn text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.style_flags |= FLAG_CUSTOM_TEXT_COLOR;
        self.foreground_rgb = [color.0, color.1, color.2];
        self.apply_animated_colors();
        self.clone()
    }

    pub fn font_size(&mut self, size: u16) -> Self {
        self.style_flags |= FLAG_CUSTOM_FONT_SIZE;
        self.button.font_size(size);
        self.clone()
    }

    pub fn wrap_width(&mut self, width: u32) -> Self {
        self.button.wrap_width(width);
        self.clone()
    }

    /// Выравнивание текста: -1 = влево, 0 = центр, 1 = вправо
    pub fn text_align(&mut self, align: i32) -> Self {
        self.button.text_align(align);
        self.clone()
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        self.set_style_flag(FLAG_VISIBLE, visible);
        self.button.visible(visible);
        self.clone()
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.button.z(z_index);
        self.clone()
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        self.button.hit_group(group);
        self.clone()
    }

    pub fn __id(&self) -> usize {
        self.button.__id()
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    fn set_style_flag(&mut self, bit: u8, value: bool) -> bool {
        let previous = (self.style_flags & bit) != 0;
        if previous == value {
            return false;
        }
        if value {
            self.style_flags |= bit;
        } else {
            self.style_flags &= !bit;
        }
        true
    }

    fn apply_size_style(&mut self) {
        let (target_height, target_padding, target_radius, target_font_size) = match self.size_style
        {
            0 => (28, (12, 6), 14, 15),
            1 => (34, (14, 7), 10, 16),
            _ => (44, (16, 12), 12, 17),
        };

        self.button.height(target_height);
        self.button.text_align(0);

        if (self.style_flags & FLAG_CUSTOM_PADDING) == 0 {
            self.button.padding(target_padding);
        }
        if (self.style_flags & FLAG_CUSTOM_RADIUS) == 0 {
            self.button.rounded(target_radius);
        }
        if (self.style_flags & FLAG_CUSTOM_FONT_SIZE) == 0 {
            self.button.font_size(target_font_size);
        }
    }

    fn sync_colors(&mut self) {
        let is_filled = (self.style_flags & FLAG_FILLED) != 0;
        let is_tinted = (self.style_flags & FLAG_TINTED) != 0;

        if (self.style_flags & FLAG_CUSTOM_COLOR) == 0 {
            self.background_rgba = if is_filled {
                [SYSTEM_BLUE[0], SYSTEM_BLUE[1], SYSTEM_BLUE[2], 255]
            } else if is_tinted {
                [SYSTEM_BLUE[0], SYSTEM_BLUE[1], SYSTEM_BLUE[2], TINTED_ALPHA]
            } else {
                [0, 0, 0, 0]
            };
        }

        if (self.style_flags & FLAG_CUSTOM_TEXT_COLOR) == 0 {
            self.foreground_rgb = if is_filled {
                [255, 255, 255]
            } else {
                SYSTEM_BLUE
            };
        }

        self.apply_animated_colors();
    }

    fn apply_animated_colors(&self) {
        let eased_progress = out_cubic(self.opacity_progress.get());
        let opacity_multiplier = 1.0 - (1.0 - PRESSED_OPACITY_SCALE) * eased_progress;

        let rect_alpha = ((self.background_rgba[3] as f32) * opacity_multiplier)
            .round()
            .clamp(0.0, 255.0) as u8;
        let text_alpha = (255.0 * opacity_multiplier).round().clamp(0.0, 255.0) as u8;

        let _ = adapter_command(AdapterCommand::SetColor(
            self.button.rect_id(),
            (
                self.background_rgba[0],
                self.background_rgba[1],
                self.background_rgba[2],
                rect_alpha,
            ),
        ));

        let _ = adapter_command(AdapterCommand::SetColor(
            self.button.__get_text_id(),
            (
                self.foreground_rgb[0],
                self.foreground_rgb[1],
                self.foreground_rgb[2],
                text_alpha,
            ),
        ));
    }
}

impl Widget for CupertinoButton {
    fn position(&mut self, position: (i32, i32)) {
        CupertinoButton::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        CupertinoButton::visible(self, state);
    }

    fn unmount(self) {
        self.button.unmount();
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        self.button.layout(constraints)
    }

    fn get_z_size(&mut self) -> i16 {
        self.button.get_z_size()
    }

    fn set_z(&mut self, z_index: i16) {
        self.button.set_z(z_index);
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        self.button.set_vcanvas(vcanvas_handle);
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, _position: (u32, u32), phase: AdapterClickPhase) {
        let current_flags = self.animation_flags.get();
        match phase {
            AdapterClickPhase::Began => {
                self.animation_flags
                    .set(current_flags | ANIMATION_PRESSED | ANIMATION_RUNNING);
            }

            AdapterClickPhase::Ended | AdapterClickPhase::Cancelled => {
                self.animation_flags
                    .set((current_flags & !ANIMATION_PRESSED) | ANIMATION_RUNNING);
            }

            AdapterClickPhase::Moved => {}
        }
    }

    fn __tick(&mut self, delta_ms: u32) -> bool {
        let current_flags = self.animation_flags.get();
        if (current_flags & ANIMATION_RUNNING) == 0 {
            return false;
        }

        let is_pressed = (current_flags & ANIMATION_PRESSED) != 0;
        let mut progress = self.opacity_progress.get();

        if is_pressed {
            progress = (progress + (delta_ms as f32) / FADE_OUT_DURATION_MS).min(1.0);
            if progress >= 1.0 {
                self.animation_flags.set(current_flags & !ANIMATION_RUNNING);
            }
        } else {
            progress = (progress - (delta_ms as f32) / FADE_IN_DURATION_MS).max(0.0);
            if progress <= 0.0 {
                self.animation_flags.set(current_flags & !ANIMATION_RUNNING);
            }
        }

        self.opacity_progress.set(progress);
        self.apply_animated_colors();
        false
    }
}
