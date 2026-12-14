// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::layout::{Constraints, Size};
use crate::{AdapterClickPhase, BuildContext};

/// Трейт который должны реализовать все скины для поддержки видимости в списках. Он
/// гарантирует наличие метода visible
pub trait Widget {
    fn position(&mut self, position: (i32, i32));
    fn visible(&mut self, state: bool);
    fn unmount(self);
    fn layout(&mut self, constraints: Constraints) -> Size;

    /// Сколько z занимает этот виджет (для компоновки)
    fn get_z_size(&mut self) -> i16;

    fn set_z(&mut self, z: i16);

    /// Устаналивает VCanvas для проекции компонента
    fn set_vcanvas(&self, vcanvas_handle: usize);

    /// Для стандартных виджетов заглушка, для компонентов передача
    fn __event(&mut self, context: BuildContext);

    /// Для стандартных виджетов заглушка, для компонентов передача
    fn __tick(&mut self, delta: u32) -> bool;

    /// Так как мы не находимся внутри лайаута (Находится только LayoutState), мы возвращает
    /// true
    fn is_layout_visible(&self) -> bool {
        true
    }

    fn __on_click(&self, context: (u32, u32));

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase);
}

/// Реализация Widget для &mut T, так как он нужен в safety режиме на этапе расчёта Z. &mut
/// здесь нужен для того, чтобы не было ошибки из-за метода layout
impl<T: Widget + ?Sized> Widget for &mut T {
    fn position(&mut self, position: (i32, i32)) {
        (**self).position(position);
    }

    fn visible(&mut self, state: bool) {
        (**self).visible(state);
    }

    // Паники не будет, так как для расчёта z не нужен unmount
    fn unmount(self) {
        panic!("Cannot unmount a reference");
    }

    fn layout(&mut self, constraints: Constraints) -> Size {
        (**self).layout(constraints)
    }

    fn get_z_size(&mut self) -> i16 {
        (**self).get_z_size()
    }

    fn set_z(&mut self, z: i16) {
        (**self).set_z(z);
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        (**self).set_vcanvas(vcanvas_handle);
    }

    fn __event(&mut self, context: BuildContext) {
        (**self).__event(context);
    }

    fn __tick(&mut self, delta: u32) -> bool {
        (**self).__tick(delta)
    }

    fn is_layout_visible(&self) -> bool {
        (**self).is_layout_visible()
    }

    fn __on_click(&self, context: (u32, u32)) {
        (**self).__on_click(context);
    }

    fn __on_touch(&self, position: (u32, u32), phase: AdapterClickPhase) {
        (**self).__on_touch(position, phase);
    }
}
