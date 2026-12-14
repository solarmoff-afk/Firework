// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use super::shadow::MaterialShadow;
use crate::AdapterClickPhase;
use crate::layout::{Constraints, Size};
use crate::std_widgets::DefaultRectSkin;
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, IntoCornerRadius, IntoSise};

#[derive(Debug, Clone, Copy)]
pub struct MaterialCard {
    shadow: MaterialShadow,
    rect: DefaultRectSkin,
}

impl MaterialCard {
    pub fn new(layout: u16) -> Option<Self> {
        let mut shadow = MaterialShadow::new(layout)?;
        let Some(mut rect) = DefaultRectSkin::new(layout) else {
            shadow.unmount();
            return None;
        };

        shadow.rounded(12);
        shadow.elevation(1);
        rect = rect.rounded(12).color((255, 255, 255));

        Some(Self { shadow, rect })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        self.shadow.position(position);
        self.rect = self.rect.position(position);
        *self
    }

    pub fn width(&mut self, width: i32) -> Self {
        self.shadow.width(width);
        self.rect = self.rect.width(width);
        *self
    }

    pub fn height(&mut self, height: i32) -> Self {
        self.shadow.height(height);
        self.rect = self.rect.height(height);
        *self
    }

    pub fn size<S: IntoSise>(&mut self, size: S) -> Self {
        let size = size.into_size();
        self.shadow.size(size);
        self.rect = self.rect.size(size);
        *self
    }

    pub fn color(&mut self, color: (u8, u8, u8)) -> Self {
        self.rect = self.rect.color(color);
        *self
    }

    pub fn color_alpha(&mut self, color: (u8, u8, u8, u8)) -> Self {
        self.rect = self.rect.color_alpha(color);
        *self
    }

    pub fn rounded<R: IntoCornerRadius>(&mut self, radius: R) -> Self {
        let radius = radius.into_corner_radius();
        self.shadow.rounded(radius);
        self.rect = self.rect.rounded(radius);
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

    pub fn visible(&mut self, visible: bool) -> Self {
        self.shadow.visible(visible);
        self.rect = self.rect.visible(visible);
        *self
    }

    pub fn z(&mut self, z: i16) -> Self {
        self.set_z(z);
        *self
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        self.rect = self.rect.hit_group(group);
        *self
    }

    pub fn __id(&self) -> usize {
        self.rect.__id()
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }
}

impl Widget for MaterialCard {
    fn position(&mut self, position: (i32, i32)) {
        MaterialCard::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialCard::visible(self, state);
    }

    fn unmount(self) {
        self.shadow.unmount();
        self.rect.unmount();
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        self.shadow.layout(constraints);
        self.rect.layout(constraints)
    }

    fn get_z_size(&mut self) -> i16 {
        self.shadow.get_z_size() + self.rect.get_z_size()
    }

    fn set_z(&mut self, z: i16) {
        self.shadow.set_z(z);
        self.rect.set_z(z.saturating_add(self.shadow.get_z_size()));
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        self.shadow.set_vcanvas(vcanvas_handle);
        self.rect.set_vcanvas(vcanvas_handle);
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __tick(&mut self, _delta: u32) -> bool {
        false
    }

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}
