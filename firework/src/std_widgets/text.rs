// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::AdapterClickPhase;
use crate::BuildContext;
use crate::adapter_command;
use crate::layout::{Constraints, Size};
use crate::std_widgets::widget::Widget;
use firework_adapter::{AdapterCommand, AdapterResult};

#[derive(Debug, Clone, Copy)]
pub struct DefaultTextSkin {
    handle: usize,
    size: (i32, i32),
    _layout: u16,
}

impl DefaultTextSkin {
    pub fn new(layout: u16) -> Option<Self> {
        match adapter_command(AdapterCommand::NewText { layout }) {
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

    pub fn position(self, position: (i32, i32)) -> Self {
        let _ = adapter_command(AdapterCommand::SetPosition(self.handle, position));
        self
    }

    pub fn text(self, text: impl AsRef<str>) -> Self {
        let _ = adapter_command(AdapterCommand::ClearText(self.handle));
        let _ = adapter_command(AdapterCommand::PushText {
            handle: self.handle,
            text: text.as_ref(),

            // TODO: Сделать выбор шрифта. Сейчас стандартный
            mode: 0,
        });

        self.update_size();
        self
    }

    pub fn font_size(self, size: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetFontSize(self.handle, size));

        self.update_size();
        self
    }

    pub fn color(self, color: (u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(
            self.handle,
            (color.0, color.1, color.2, 255),
        ));
        self
    }

    pub fn visible(self, visible: bool) -> Self {
        let _ = adapter_command(AdapterCommand::SetVisible(self.handle, visible));
        self
    }

    pub fn z(self, z: i16) -> Self {
        let _ = adapter_command(AdapterCommand::SetZ(self.handle, z));
        self
    }

    pub fn wrap_width(self, width: u32) -> Self {
        let _ = adapter_command(AdapterCommand::SetTextWrapWidth(self.handle, width));
        self.update_size();
        self
    }

    pub fn __id(&self) -> usize {
        self.handle
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    /// Внутренний метод хелпер, он нужен чтобы обновить размеры текста под размер шрифта чтобы
    /// фиксировать клики на него
    fn update_size(&self) {
        if let AdapterResult::Size(w, h) = adapter_command(AdapterCommand::MeasureText(self.handle))
        {
            let _ = adapter_command(AdapterCommand::SetSize(self.handle, (w as i32, h as i32)));
        }
    }

    pub fn align(self, align: i32) -> Self {
        // Конвертация формата фреймворка в формат адаптера
        let mode = if align < 0 {
            0 // -1 и меньше (-2, -3, -4) это вправо
        } else if align > 0 {
            2 // 1 и больше (2, 3, 4) это вправо
        } else {
            1 // 0 это центр
        };

        let _ = adapter_command(AdapterCommand::SetTextAlign(self.handle, mode));
        self.update_size();
        self
    }
}

impl Widget for DefaultTextSkin {
    fn position(&mut self, position: (i32, i32)) {
        DefaultTextSkin::position(*self, position);
    }

    fn visible(&mut self, state: bool) {
        DefaultTextSkin::visible(*self, state);
    }

    fn unmount(self) {
        self.visible(false);
        crate::adapter_command(crate::AdapterCommand::Remove(self.__id()));
    }

    fn layout(&mut self, _constraints: Constraints) -> Size {
        match adapter_command(AdapterCommand::MeasureText(self.handle)) {
            AdapterResult::Size(w, h) => {
                self.size = (w as i32, h as i32);
            }
            _ => {
                self.size = (100, 20);
            }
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
