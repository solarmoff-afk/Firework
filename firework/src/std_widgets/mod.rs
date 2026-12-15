// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

pub mod button;
pub mod cupertino;
pub mod material;
pub mod surface;
pub mod text;
pub mod timer;
pub mod widget;

use firework_adapter::{AdapterCommand, AdapterResult};
use widget::Widget;

use crate::AdapterClickPhase;
use crate::BuildContext;
use crate::layout::{Constraints, Size};
use crate::{IntoCornerRadius, IntoSise, adapter_command};

#[derive(Debug, Clone, Copy)]
pub struct DefaultRectSkin {
    handle: usize,
    size: (i32, i32),
    _layout: u16,
}

impl DefaultRectSkin {
    pub fn new(layout: u16) -> Option<Self> {
        match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(handle) => {
                adapter_command(AdapterCommand::SetHitGroup(handle, crate::TOUCH_HIT_GROUP));

                Some(Self {
                    handle,
                    size: (0, 0),
                    _layout: layout,
                })
            }

            _ => None,
        }
    }

    /// Устанавливает позицию прямоугольника (левый верхний угол)
    pub fn position(self, position: (i32, i32)) -> Self {
        let _ = adapter_command(AdapterCommand::SetPosition(self.handle, position));
        self
    }

    pub fn width(&mut self, width: i32) -> Self {
        self.size.0 = width;
        let _ = adapter_command(AdapterCommand::SetSize(self.handle, self.size));
        *self
    }

    pub fn height(&mut self, height: i32) -> Self {
        self.size.1 = height;
        let _ = adapter_command(AdapterCommand::SetSize(self.handle, self.size));
        *self
    }

    pub fn size<S: IntoSise>(mut self, size: S) -> Self {
        self.size = size.into_size();
        let _ = adapter_command(AdapterCommand::SetSize(self.handle, self.size));
        self
    }

    /// Устанавливает цвет прямоугольника
    pub fn color(self, color: (u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(
            self.handle,
            (color.0, color.1, color.2, 255),
        ));
        self
    }

    /// Устаналивает скругление углов. Либо i32, либо (i32, i32, i32, i32), либо u16, либо
    /// (u16, u16, u16, u16)
    pub fn rounded<R: IntoCornerRadius>(self, radius: R) -> Self {
        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            self.handle,
            radius.into_corner_radius(),
        ));
        self
    }

    /// Устанавливает цвет прямоугольника с альфа-каналом
    pub fn color_alpha(self, color: (u8, u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(self.handle, color));
        self
    }

    /// Устанавливает Z-индекс
    pub fn z(self, z: i16) -> Self {
        let _ = adapter_command(AdapterCommand::SetZ(self.handle, z));
        self
    }

    /// Устанавливает видимость прямоугольника
    pub fn visible(self, visible: bool) -> Self {
        let _ = adapter_command(AdapterCommand::SetVisible(self.handle, visible));
        self
    }

    /// Устанавливает хит-группу для обработки кликов
    pub fn hit_group(self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.handle, group));
        self
    }

    pub fn __id(&self) -> usize {
        self.handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    /// Смещение тени (x, y)
    pub fn shadow_offset(self, offset: (i16, i16)) -> Self {
        let _ = adapter_command(AdapterCommand::SetShadowOffset(self.handle, offset));
        self
    }

    /// Радиус размытия тени
    pub fn shadow_blur(self, blur: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetShadowBlur(self.handle, blur));
        self
    }

    /// Цвет тени с альфа каналом
    pub fn shadow_color(self, color: (u8, u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetShadowColor(self.handle, color));
        self
    }
}

impl Widget for DefaultRectSkin {
    fn position(&mut self, position: (i32, i32)) {
        DefaultRectSkin::position(*self, position);
    }

    fn visible(&mut self, state: bool) {
        DefaultRectSkin::visible(*self, state);
    }

    fn unmount(self) {
        self.visible(false);
        crate::adapter_command(crate::AdapterCommand::Remove(self.__id()));
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        let width = self
            .size
            .0
            .clamp(constraints.min_width, constraints.max_width);

        let height = self
            .size
            .1
            .clamp(constraints.min_height, constraints.max_height);

        if width != self.size.0 || height != self.size.1 {
            let _ = adapter_command(AdapterCommand::SetSize(self.handle, (width, height)));
            self.size = (width, height);
        }

        Size {
            width: self.size.0,
            height: self.size.1,
        }
    }

    fn get_z_size(&mut self) -> i16 {
        1
    }

    fn set_z(&mut self, z: i16) {
        self.z(z);
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        adapter_command(AdapterCommand::SharedVCanvas(self.handle, vcanvas_handle));
    }

    fn __event(&mut self, _context: BuildContext) {}
    fn __tick(&mut self, _delta: u32) -> bool {
        false
    }

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}
