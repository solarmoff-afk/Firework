// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use firework_adapter::{AdapterCommand, AdapterResult};

use crate::AdapterClickPhase;
use crate::layout::{Constraints, IntoPadding, Size};
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, IntoCornerRadius, IntoSise, TOUCH_HIT_GROUP, adapter_command};

/// Базовый скин кнопки (`button!`)
#[derive(Debug, Clone, Copy)]
pub struct DefaultButtonSkin {
    rect: usize,
    text: usize,
    pos: (i32, i32),
    size: (u16, u16),
    min_size: (u16, u16),
    text_size: (u16, u16),
    wrap_w: u16,
    applied_wrap_w: u16,
    font_size: u16,
    padding: [u8; 4], // Верх, право, низ, лево
    text_align: i8,
    has_text: bool,
}

impl DefaultButtonSkin {
    pub fn new(layout: u16) -> Option<Self> {
        let rect = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(h) => h,
            _ => return None,
        };

        let text = match adapter_command(AdapterCommand::NewText { layout }) {
            AdapterResult::Handle(h) => h,
            _ => {
                let _ = adapter_command(AdapterCommand::Remove(rect));
                return None;
            }
        };

        let _ = adapter_command(AdapterCommand::SetHitGroup(rect, TOUCH_HIT_GROUP));
        let _ = adapter_command(AdapterCommand::SetColor(rect, (230, 230, 235, 255)));
        let _ = adapter_command(AdapterCommand::SetCornerRadius(rect, (8, 8, 8, 8)));

        let _ = adapter_command(AdapterCommand::SetColor(text, (20, 20, 20, 255)));
        let _ = adapter_command(AdapterCommand::SetFontSize(text, 16));
        let _ = adapter_command(AdapterCommand::SetTextAlign(text, 1));

        Some(Self {
            rect,
            text,
            pos: (0, 0),
            size: (0, 0),
            min_size: (0, 0),
            text_size: (0, 0),
            wrap_w: 0,
            applied_wrap_w: 0,
            font_size: 16,
            padding: [10, 16, 10, 16],
            text_align: 0,
            has_text: false,
        })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        if self.pos != position {
            self.pos = position;
            let _ = adapter_command(AdapterCommand::SetPosition(self.rect, position));
            if self.has_text {
                self.update_text_position();
            }
        }
        *self
    }

    pub fn width(&mut self, width: i32) -> Self {
        let new_w = width.clamp(0, u16::MAX as i32) as u16;
        if self.min_size.0 != new_w {
            self.min_size.0 = new_w;
            self.on_width_constraint_changed(None);
        }
        *self
    }

    pub fn height(&mut self, height: i32) -> Self {
        let new_h = height.clamp(0, u16::MAX as i32) as u16;
        if self.min_size.1 != new_h {
            self.min_size.1 = new_h;
            self.update_box_size(None);
        }
        *self
    }

    pub fn size<S: IntoSise>(&mut self, size: S) -> Self {
        let s = size.into_size();
        let new_w = s.0.clamp(0, u16::MAX as i32) as u16;
        let new_h = s.1.clamp(0, u16::MAX as i32) as u16;
        let w_changed = self.min_size.0 != new_w;
        let h_changed = self.min_size.1 != new_h;
        self.min_size = (new_w, new_h);
        if w_changed {
            self.on_width_constraint_changed(None);
        } else if h_changed {
            self.update_box_size(None);
        }
        *self
    }

    pub fn padding<P: IntoPadding>(&mut self, padding: P) -> Self {
        let p = padding.into_padding();
        let next = [
            p.0.clamp(0, u8::MAX as i32) as u8,
            p.1.clamp(0, u8::MAX as i32) as u8,
            p.2.clamp(0, u8::MAX as i32) as u8,
            p.3.clamp(0, u8::MAX as i32) as u8,
        ];
        if self.padding != next {
            self.padding = next;
            self.on_width_constraint_changed(None);
        }
        *self
    }

    pub fn color(&mut self, color: (u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(
            self.rect,
            (color.0, color.1, color.2, 255),
        ));
        *self
    }

    pub fn color_alpha(&mut self, color: (u8, u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(self.rect, color));
        *self
    }

    pub fn rounded<R: IntoCornerRadius>(&mut self, radius: R) -> Self {
        let _ = adapter_command(AdapterCommand::SetCornerRadius(
            self.rect,
            radius.into_corner_radius(),
        ));
        *self
    }

    pub fn text(&mut self, text: impl AsRef<str>) -> Self {
        let s = text.as_ref();
        let _ = adapter_command(AdapterCommand::ClearText(self.text));
        if s.is_empty() {
            self.has_text = false;
            self.text_size = (0, 0);
            self.update_box_size(None);
        } else {
            self.has_text = true;
            let _ = adapter_command(AdapterCommand::PushText {
                handle: self.text,
                text: s,
                mode: 0,
            });
            self.remeasure(None);
        }
        *self
    }

    pub fn text_color(&mut self, color: (u8, u8, u8)) -> Self {
        let _ = adapter_command(AdapterCommand::SetColor(
            self.text,
            (color.0, color.1, color.2, 255),
        ));
        *self
    }

    pub fn font_size(&mut self, size: u16) -> Self {
        if self.font_size != size {
            self.font_size = size;
            let _ = adapter_command(AdapterCommand::SetFontSize(self.text, size));
            if self.has_text {
                self.remeasure(None);
            }
        }
        *self
    }

    pub fn wrap_width(&mut self, width: u32) -> Self {
        let new_w = width.min(u16::MAX as u32) as u16;
        if self.wrap_w != new_w {
            self.wrap_w = new_w;
            self.on_width_constraint_changed(None);
        }
        *self
    }

    /// Выравнивание текста: -1 = влево, 0 = центр, 1 = вправо
    pub fn text_align(&mut self, align: i32) -> Self {
        let clamped = align.clamp(-1, 1) as i8;
        if self.text_align != clamped {
            self.text_align = clamped;
            let mode = match clamped {
                -1 => 0,
                1 => 2,
                _ => 1,
            };
            let _ = adapter_command(AdapterCommand::SetTextAlign(self.text, mode));
            if self.has_text {
                self.update_text_position();
            }
        }
        *self
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        let _ = adapter_command(AdapterCommand::SetVisible(self.rect, visible));
        let _ = adapter_command(AdapterCommand::SetVisible(self.text, visible));
        *self
    }

    pub fn z(&mut self, z: i16) -> Self {
        self.set_z(z);
        *self
    }

    pub fn hit_group(&mut self, group: u16) -> Self {
        let _ = adapter_command(AdapterCommand::SetHitGroup(self.rect, group));
        *self
    }

    pub fn rect_id(&self) -> usize {
        self.rect
    }

    pub fn __id(&self) -> usize {
        self.rect
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    pub fn computed_size(&self) -> (i32, i32) {
        (self.size.0 as i32, self.size.1 as i32)
    }

    fn compute_wrap_width(&self, constraints: Option<Constraints>) -> u16 {
        let pad_h = (self.padding[1] as i32) + (self.padding[3] as i32);

        let mut target: i32 = if self.wrap_w > 0 {
            self.wrap_w as i32
        } else if self.min_size.0 > 0 {
            (self.min_size.0 as i32 - pad_h).max(1)
        } else if let Some(c) = constraints {
            if c.max_width < i32::MAX {
                (c.max_width - pad_h).max(1)
            } else {
                0
            }
        } else {
            0
        };

        if target > 0 {
            if self.min_size.0 > 0 {
                target = target.min((self.min_size.0 as i32 - pad_h).max(1));
            }
            if let Some(c) = constraints
                && c.max_width < i32::MAX
            {
                target = target.min((c.max_width - pad_h).max(1));
            }
        }

        target.clamp(0, u16::MAX as i32) as u16
    }

    fn on_width_constraint_changed(&mut self, constraints: Option<Constraints>) {
        if !self.has_text {
            self.update_box_size(constraints);
            return;
        }

        let target_wrap = self.compute_wrap_width(constraints);
        let fits_single_line =
            self.applied_wrap_w == 0 && (target_wrap == 0 || self.text_size.0 <= target_wrap);

        if target_wrap == self.applied_wrap_w || fits_single_line {
            self.update_box_size(constraints);
        } else {
            self.remeasure_with_target(target_wrap, constraints);
        }
    }

    fn remeasure(&mut self, constraints: Option<Constraints>) {
        let target_wrap = self.compute_wrap_width(constraints);
        self.remeasure_with_target(target_wrap, constraints);
    }

    fn remeasure_with_target(&mut self, target_wrap: u16, constraints: Option<Constraints>) {
        if self.applied_wrap_w != target_wrap {
            self.applied_wrap_w = target_wrap;
            let _ = adapter_command(AdapterCommand::SetTextWrapWidth(
                self.text,
                target_wrap as u32,
            ));
        }

        let (tw, th) = match adapter_command(AdapterCommand::MeasureText(self.text)) {
            AdapterResult::Size(w, h) => (w as i32, h as i32),
            _ => (100, 20),
        };
        let _ = adapter_command(AdapterCommand::SetSize(self.text, (tw, th)));

        self.text_size = (
            tw.clamp(0, u16::MAX as i32) as u16,
            th.clamp(0, u16::MAX as i32) as u16,
        );
        self.update_box_size(constraints);
    }

    fn update_box_size(&mut self, constraints: Option<Constraints>) {
        let pad_h = (self.padding[1] as i32) + (self.padding[3] as i32);
        let pad_v = (self.padding[0] as i32) + (self.padding[2] as i32);

        let (content_w, content_h) = if self.has_text {
            (
                self.text_size.0 as i32 + pad_h,
                self.text_size.1 as i32 + pad_v,
            )
        } else {
            (0, 0)
        };

        let mut btn_w = (self.min_size.0 as i32).max(content_w);
        let mut btn_h = (self.min_size.1 as i32).max(content_h);

        if let Some(c) = constraints {
            btn_w = btn_w.clamp(c.min_width, c.max_width);
            btn_h = btn_h.clamp(c.min_height, c.max_height);
        }

        let next_size = (
            btn_w.clamp(0, u16::MAX as i32) as u16,
            btn_h.clamp(0, u16::MAX as i32) as u16,
        );

        if next_size != self.size {
            self.size = next_size;
            let _ = adapter_command(AdapterCommand::SetSize(
                self.rect,
                (self.size.0 as i32, self.size.1 as i32),
            ));
        }

        if self.has_text {
            self.update_text_position();
        }
    }

    fn update_text_position(&self) {
        let pad_top = self.padding[0] as i32;
        let pad_right = self.padding[1] as i32;
        let pad_bottom = self.padding[2] as i32;
        let pad_left = self.padding[3] as i32;

        let btn_w = self.size.0 as i32;
        let btn_h = self.size.1 as i32;
        let inner_w = (btn_w - pad_left - pad_right).max(0);
        let inner_h = (btn_h - pad_top - pad_bottom).max(0);

        let text_x = if self.text_align < 0 {
            self.pos.0 + pad_left
        } else if self.text_align > 0 {
            self.pos.0 + btn_w - pad_right
        } else {
            self.pos.0 + pad_left + inner_w / 2
        };

        let text_y = self.pos.1 + pad_top + (inner_h - self.text_size.1 as i32).max(0) / 2;

        let _ = adapter_command(AdapterCommand::SetPosition(self.text, (text_x, text_y)));
    }

    pub fn __get_position(&self) -> (i32, i32) {
        self.pos
    }

    pub fn __get_text_id(&self) -> usize {
        self.text
    }
}

impl Widget for DefaultButtonSkin {
    fn position(&mut self, position: (i32, i32)) {
        DefaultButtonSkin::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        DefaultButtonSkin::visible(self, state);
    }

    fn unmount(self) {
        let _ = adapter_command(AdapterCommand::SetVisible(self.text, false));
        let _ = adapter_command(AdapterCommand::Remove(self.text));
        let _ = adapter_command(AdapterCommand::SetVisible(self.rect, false));
        let _ = adapter_command(AdapterCommand::Remove(self.rect));
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        self.on_width_constraint_changed(Some(constraints));

        Size {
            width: self.size.0 as i32,
            height: self.size.1 as i32,
        }
    }

    fn get_z_size(&mut self) -> i16 {
        2
    }

    fn set_z(&mut self, z: i16) {
        let _ = adapter_command(AdapterCommand::SetZ(self.rect, z));
        let _ = adapter_command(AdapterCommand::SetZ(self.text, z.saturating_add(1)));
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        let _ = adapter_command(AdapterCommand::SharedVCanvas(self.rect, vcanvas_handle));
        let _ = adapter_command(AdapterCommand::SharedVCanvas(self.text, vcanvas_handle));
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __tick(&mut self, _delta: u32) -> bool {
        false
    }

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}
