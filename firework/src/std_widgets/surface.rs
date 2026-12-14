// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::std_widgets::widget::Widget;
use firework_adapter::AdapterCommand;

use crate::AdapterClickPhase;
use crate::adapter_command;
use crate::layout::{Constraints, Size};

#[derive(Debug, Clone, Copy)]
pub struct DefaultSkinSurface;

impl DefaultSkinSurface {
    pub fn new(_layout: u16) -> Option<Self> {
        Some(Self)
    }

    pub fn color(self, color: (u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetBackgroundColor((
            color.0, color.1, color.2, 255,
        )));

        self
    }

    pub fn color_alpha(self, color: (u8, u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetBackgroundColor(color));
        self
    }
}

impl Widget for DefaultSkinSurface {
    fn position(&mut self, _position: (i32, i32)) {}
    fn visible(&mut self, _state: bool) {}
    fn unmount(self) {}

    fn layout(&mut self, _constraints: Constraints) -> Size {
        Size {
            width: 0,
            height: 0,
        }
    }

    fn get_z_size(&mut self) -> i16 {
        0
    }
    fn set_z(&mut self, _z: i16) {}
    fn set_vcanvas(&self, _vcanvas_handle: usize) {}

    fn __event(&mut self, _context: crate::BuildContext) {}
    fn __tick(&mut self, _delta: u32) -> bool {
        false
    }

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}
