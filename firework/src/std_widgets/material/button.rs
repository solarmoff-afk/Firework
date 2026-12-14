// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use firework_adapter::{AdapterCommand, RippleParams};

use super::shadow::MaterialShadow;
use crate::AdapterClickPhase;
use crate::layout::{Constraints, IntoPadding, Size};
use crate::std_widgets::button::DefaultButtonSkin;
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, IntoCornerRadius, IntoSise, adapter_command};

// Цвета material design 3
const M3_PRIMARY: (u8, u8, u8) = (103, 80, 164); // #6750A4
const M3_ELEVATED_BG: (u8, u8, u8) = (247, 242, 250); // #F7F2FA
const M3_OUTLINE: (u8, u8, u8, u8) = (121, 116, 126, 255); // #79747E

const FLAG_ELEVATED: u8 = 1 << 0;
const FLAG_OUTLINE: u8 = 1 << 1;
const FLAG_BACKGROUND: u8 = 1 << 2;
const FLAG_CUSTOM_COLOR: u8 = 1 << 3;
const FLAG_CUSTOM_TEXT_COLOR: u8 = 1 << 4;
const FLAG_CUSTOM_PADDING: u8 = 1 << 5;
const FLAG_VISIBLE: u8 = 1 << 6;

/// Кнопка в стиле Material Design 3 (FilledButton, ElevatedButton, TextButton, OutlinedButton,
/// это единый виджет)
#[derive(Debug, Clone, Copy)]
pub struct MaterialButton {
    button: DefaultButtonSkin,
    shadow: Option<MaterialShadow>,
    radius: (u16, u16, u16, u16),
    z_index: i16,
    layout: u16,
    flags: u8,
}

impl MaterialButton {
    pub fn new(layout: u16) -> Option<Self> {
        let mut button = DefaultButtonSkin::new(layout)?;

        let default_radius = (20, 20, 20, 20);
        button.height(40);
        button.padding((24, 10));
        button.rounded(default_radius);
        button.font_size(14);
        button.text_align(0);
        button.color(M3_PRIMARY);
        button.text_color((255, 255, 255));

        Some(Self {
            button,
            shadow: None,
            radius: default_radius,
            z_index: 0,
            layout,
            flags: FLAG_BACKGROUND | FLAG_VISIBLE,
        })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        self.button.position(position);
        if let Some(ref mut shadow) = self.shadow {
            shadow.position(position);
        }
        *self
    }

    pub fn width(&mut self, width: i32) -> Self {
        self.button.width(width);
        self.sync_shadow_size();
        *self
    }

    pub fn height(&mut self, height: i32) -> Self {
        self.button.height(height);
        self.sync_shadow_size();
        *self
    }

    pub fn size<S: IntoSise>(&mut self, size: S) -> Self {
        self.button.size(size);
        self.sync_shadow_size();
        *self
    }

    pub fn padding<P: IntoPadding>(&mut self, padding: P) -> Self {
        self.flags |= FLAG_CUSTOM_PADDING;
        self.button.padding(padding);
        self.sync_shadow_size();
        *self
    }

    pub fn color(&mut self, color: (u8, u8, u8)) -> Self {
        self.flags |= FLAG_CUSTOM_COLOR;
        if (self.flags & FLAG_BACKGROUND) != 0 {
            self.button.color(color);
        }
        *self
    }

    pub fn color_alpha(&mut self, color: (u8, u8, u8, u8)) -> Self {
        self.flags |= FLAG_CUSTOM_COLOR;
        if (self.flags & FLAG_BACKGROUND) != 0 {
            self.button.color_alpha(color);
        }
        *self
    }

    pub fn rounded<R: IntoCornerRadius>(&mut self, radius: R) -> Self {
        self.radius = radius.into_corner_radius();
        self.button.rounded(self.radius);
        if let Some(ref mut shadow) = self.shadow {
            shadow.rounded(self.radius);
        }
        *self
    }

    pub fn text(&mut self, text: impl AsRef<str>) -> Self {
        self.button.text(text);
        self.sync_shadow_size();
        *self
    }

    pub fn text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.flags |= FLAG_CUSTOM_TEXT_COLOR;
        self.button.text_color(color);
        *self
    }

    pub fn font_size(&mut self, size: u16) -> Self {
        self.button.font_size(size);
        self.sync_shadow_size();
        *self
    }

    pub fn wrap_width(&mut self, width: u32) -> Self {
        self.button.wrap_width(width);
        self.sync_shadow_size();
        *self
    }

    /// Выравнивание текста: -1 = влево, 0 = центр, 1 = вправо
    pub fn text_align(&mut self, align: i32) -> Self {
        self.button.text_align(align);
        *self
    }

    /// Превращает FilledButton в ElevatedButton
    pub fn elevated(&mut self, elevated: bool) -> Self {
        if self.set_flag(FLAG_ELEVATED, elevated) {
            self.sync_variant_style();
        }
        *self
    }

    /// Превращает кнопку в OutlinedButton
    pub fn outline(&mut self, outline: bool) -> Self {
        if self.set_flag(FLAG_OUTLINE, outline) {
            self.sync_variant_style();
        }
        *self
    }

    /// При false превращает кнопку в TextButton (убирает фон)
    pub fn background(&mut self, background: bool) -> Self {
        if self.set_flag(FLAG_BACKGROUND, background) {
            self.sync_variant_style();
        }
        *self
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        self.set_flag(FLAG_VISIBLE, visible);
        self.button.visible(visible);
        if let Some(ref mut shadow) = self.shadow {
            let show_shadow =
                visible && (self.flags & FLAG_ELEVATED) != 0 && (self.flags & FLAG_BACKGROUND) != 0;
            shadow.visible(show_shadow);
        }
        *self
    }

    pub fn z(&mut self, z: i16) -> Self {
        self.set_z(z);
        *self
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        self.button.hit_group(group);
        *self
    }

    pub fn __id(&self) -> usize {
        self.button.__id()
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    fn set_flag(&mut self, bit: u8, value: bool) -> bool {
        let was = (self.flags & bit) != 0;
        if was == value {
            return false;
        }
        if value {
            self.flags |= bit;
        } else {
            self.flags &= !bit;
        }
        true
    }

    fn sync_shadow_size(&mut self) {
        if let Some(ref mut shadow) = self.shadow {
            shadow.size(self.button.computed_size());
        }
    }

    fn sync_variant_style(&mut self) {
        let is_elevated = (self.flags & FLAG_ELEVATED) != 0;
        let is_outline = (self.flags & FLAG_OUTLINE) != 0;
        let has_bg = (self.flags & FLAG_BACKGROUND) != 0;
        let custom_color = (self.flags & FLAG_CUSTOM_COLOR) != 0;
        let custom_text = (self.flags & FLAG_CUSTOM_TEXT_COLOR) != 0;
        let custom_pad = (self.flags & FLAG_CUSTOM_PADDING) != 0;
        let is_visible = (self.flags & FLAG_VISIBLE) != 0;

        if is_outline {
            let _ = adapter_command(AdapterCommand::SetBorder(
                self.button.rect_id(),
                1,
                M3_OUTLINE,
            ));
        } else {
            let _ = adapter_command(AdapterCommand::SetBorder(
                self.button.rect_id(),
                0,
                (0, 0, 0, 0),
            ));
        }

        // Великая стена ужасного кода :(
        if !has_bg {
            self.button.color_alpha((0, 0, 0, 0));
            if !custom_text {
                self.button.text_color(M3_PRIMARY);
            }
        } else if is_outline {
            if !custom_color {
                self.button.color_alpha((0, 0, 0, 0));
            }
            if !custom_text {
                self.button.text_color(M3_PRIMARY);
            }
        } else if is_elevated {
            if !custom_color {
                self.button.color(M3_ELEVATED_BG);
            }
            if !custom_text {
                self.button.text_color(M3_PRIMARY);
            }
        } else {
            if !custom_color {
                self.button.color(M3_PRIMARY);
            }
            if !custom_text {
                self.button.text_color((255, 255, 255));
            }
        }

        if !custom_pad {
            if !has_bg && !is_outline {
                self.button.padding((12, 10));
            } else {
                self.button.padding((24, 10));
            }
        }

        let show_shadow = is_visible && is_elevated && has_bg;
        if show_shadow {
            if self.shadow.is_none()
                && let Some(mut s) = MaterialShadow::new(self.layout)
            {
                s.position(self.button.__get_position());
                s.size(self.button.computed_size());
                s.rounded(self.radius);
                s.elevation(2);
                s.z(self.z_index);
                s.visible(true);
                self.shadow = Some(s);
            } else if let Some(ref mut s) = self.shadow {
                s.position(self.button.__get_position());
                s.size(self.button.computed_size());
                s.rounded(self.radius);
                s.visible(true);
            }
        } else if let Some(ref mut s) = self.shadow {
            s.visible(false);
        }
    }

    fn effective_ripple_color(&self) -> (u8, u8, u8, u8) {
        let is_elevated = (self.flags & FLAG_ELEVATED) != 0;
        let is_outline = (self.flags & FLAG_OUTLINE) != 0;
        let has_bg = (self.flags & FLAG_BACKGROUND) != 0;

        if !has_bg || is_outline || is_elevated {
            (M3_PRIMARY.0, M3_PRIMARY.1, M3_PRIMARY.2, 48)
        } else {
            (255, 255, 255, 72)
        }
    }
}

impl Widget for MaterialButton {
    fn position(&mut self, position: (i32, i32)) {
        MaterialButton::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialButton::visible(self, state);
    }

    fn unmount(self) {
        if let Some(shadow) = self.shadow {
            shadow.unmount();
        }
        self.button.unmount();
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        let size = self.button.layout(constraints);
        self.sync_shadow_size();
        size
    }

    fn get_z_size(&mut self) -> i16 {
        5
    }

    fn set_z(&mut self, z: i16) {
        self.z_index = z;
        if let Some(ref mut shadow) = self.shadow {
            shadow.set_z(z);
        }
        self.button.set_z(z.saturating_add(3));
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        if let Some(ref shadow) = self.shadow {
            shadow.set_vcanvas(vcanvas_handle);
        }
        self.button.set_vcanvas(vcanvas_handle);
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __tick(&mut self, _delta: u32) -> bool {
        false
    }

    fn __on_click(&self, context: (u32, u32)) {
        let _ = adapter_command(AdapterCommand::Ripple(
            self.button.rect_id(),
            RippleParams {
                center: Some((context.0 as i32, context.1 as i32)),
                color: self.effective_ripple_color(),
                ..Default::default()
            },
        ));
    }

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}
