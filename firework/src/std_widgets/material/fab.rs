// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use firework_adapter::{AdapterCommand, RippleParams};

use super::shadow::MaterialShadow;
use crate::AdapterClickPhase;
use crate::layout::{Constraints, IntoPadding, Size};
use crate::std_widgets::button::DefaultButtonSkin;
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, IntoCornerRadius, IntoSise, adapter_command};

const DEFAULT_FLOATING_SIZE: i32 = 56;
const DEFAULT_CORNER_RADIUS: u16 = 16;
const DEFAULT_ELEVATION: i32 = 6;
const DEFAULT_FONT_SIZE: u16 = 22;

const DEFAULT_CONTAINER_COLOR: (u8, u8, u8) = (234, 221, 255); // #EADDFF
const DEFAULT_CONTENT_COLOR: (u8, u8, u8) = (33, 0, 93); // #21005D
const DEFAULT_RIPPLE_ALPHA: u8 = 48;

/// Плавающая кнопка действия в стиле Material Design 3
#[derive(Debug, Clone, Copy)]
pub struct MaterialFab {
    shadow: MaterialShadow,
    button: DefaultButtonSkin,
}

impl MaterialFab {
    pub fn new(layout: u16) -> Option<Self> {
        let mut shadow = MaterialShadow::new(layout)?;
        let Some(mut button) = DefaultButtonSkin::new(layout) else {
            shadow.unmount();
            return None;
        };

        shadow.rounded(DEFAULT_CORNER_RADIUS);
        shadow.elevation(DEFAULT_ELEVATION);
        shadow.size((DEFAULT_FLOATING_SIZE, DEFAULT_FLOATING_SIZE));

        button.size((DEFAULT_FLOATING_SIZE, DEFAULT_FLOATING_SIZE));
        button.padding((16, 16));
        button.rounded(DEFAULT_CORNER_RADIUS);
        button.font_size(DEFAULT_FONT_SIZE);
        button.text_align(0);
        button.color(DEFAULT_CONTAINER_COLOR);
        button.text_color(DEFAULT_CONTENT_COLOR);

        Some(Self { shadow, button })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        self.shadow.position(position);
        self.button.position(position);
        *self
    }

    pub fn width(&mut self, width: i32) -> Self {
        self.button.width(width);
        self.shadow.size(self.button.computed_size());
        *self
    }

    pub fn height(&mut self, height: i32) -> Self {
        self.button.height(height);
        self.shadow.size(self.button.computed_size());
        *self
    }

    pub fn size<SizeInput: IntoSise>(&mut self, size: SizeInput) -> Self {
        self.button.size(size);
        self.shadow.size(self.button.computed_size());
        *self
    }

    pub fn padding<PaddingInput: IntoPadding>(&mut self, padding: PaddingInput) -> Self {
        self.button.padding(padding);
        self.shadow.size(self.button.computed_size());
        *self
    }

    pub fn color(&mut self, color: (u8, u8, u8)) -> Self {
        self.button.color(color);
        *self
    }

    pub fn color_alpha(&mut self, color: (u8, u8, u8, u8)) -> Self {
        self.button.color_alpha(color);
        *self
    }

    pub fn rounded<RadiusInput: IntoCornerRadius>(&mut self, radius: RadiusInput) -> Self {
        let resolved_radius = radius.into_corner_radius();
        self.shadow.rounded(resolved_radius);
        self.button.rounded(resolved_radius);
        *self
    }

    pub fn elevation(&mut self, elevation: i32) -> Self {
        self.shadow.elevation(elevation);
        *self
    }

    pub fn shadow_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.shadow.color(color);
        *self
    }

    pub fn text(&mut self, text: impl AsRef<str>) -> Self {
        self.button.text(text);
        self.shadow.size(self.button.computed_size());
        *self
    }

    pub fn text_color(&mut self, color: (u8, u8, u8)) -> Self {
        self.button.text_color(color);
        *self
    }

    pub fn font_size(&mut self, size: u16) -> Self {
        self.button.font_size(size);
        self.shadow.size(self.button.computed_size());
        *self
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        self.shadow.visible(visible);
        self.button.visible(visible);
        *self
    }

    pub fn z(&mut self, z_index: i16) -> Self {
        self.set_z(z_index);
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
}

impl Widget for MaterialFab {
    fn position(&mut self, position: (i32, i32)) {
        MaterialFab::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialFab::visible(self, state);
    }

    fn unmount(self) {
        self.shadow.unmount();
        self.button.unmount();
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        let size = self.button.layout(constraints);
        self.shadow.size((size.width, size.height));
        size
    }

    fn get_z_size(&mut self) -> i16 {
        self.shadow.get_z_size() + self.button.get_z_size()
    }

    fn set_z(&mut self, z_index: i16) {
        self.shadow.set_z(z_index);
        self.button
            .set_z(z_index.saturating_add(self.shadow.get_z_size()));
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        self.shadow.set_vcanvas(vcanvas_handle);
        self.button.set_vcanvas(vcanvas_handle);
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __tick(&mut self, _delta_ms: u32) -> bool {
        false
    }

    fn __on_click(&self, context: (u32, u32)) {
        let _ = adapter_command(AdapterCommand::Ripple(
            self.button.rect_id(),
            RippleParams {
                center: Some((context.0 as i32, context.1 as i32)),
                color: (
                    DEFAULT_CONTENT_COLOR.0,
                    DEFAULT_CONTENT_COLOR.1,
                    DEFAULT_CONTENT_COLOR.2,
                    DEFAULT_RIPPLE_ALPHA,
                ),
                ..Default::default()
            },
        ));
    }

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}
