// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::state::{AdapterState, RenderObject};

#[inline]
pub(crate) fn resolve_vcanvas(
    objects: &[RenderObject],
    obj: &RenderObject,
) -> (i32, i32, i32, i32) {
    if let Some(rect_id) = obj.vcanvas_ref {
        if let Some(target) = objects.get(rect_id) {
            if target.alive {
                return (target.pos.0, target.pos.1, target.size.0, target.size.1);
            }
        }
    }
    obj.vcanvas
}

/// Попадает самый верхний (по z, при равенстве больший id) видимый объект группы, пересекающий прямоугольник области. Draw_order отсортирован по возрастанию (z, id), поэтому обратный проход
/// даёт первый же валидный результат
pub(crate) fn hit_test(
    objects: &[RenderObject],
    draw_order: &[usize],
    group: u16,
    ax: i32,
    ay: i32,
    aw: i32,
    ah: i32,
) -> Option<usize> {
    let a_left = ax;
    let a_right = ax + aw;
    let a_top = ay;
    let a_bottom = ay + ah;

    for &id in draw_order.iter().rev() {
        let obj = &objects[id];
        if obj.alive && obj.visible && obj.hit_group == group {
            let v = resolve_vcanvas(objects, obj);

            let b_left = obj.pos.0 + v.0;
            let b_right = b_left + obj.size.0;
            let b_top = obj.pos.1 + v.1;
            let b_bottom = b_top + obj.size.1;

            if a_left < b_right && a_right > b_left && a_top < b_bottom && a_bottom > b_top {
                return Some(id);
            }
        }
    }

    None
}

/// Элемент захвативший указатель для группы (если он ещё жив и всё ещё в этой группе)
pub(crate) fn captured_target(state: &AdapterState, group: u16) -> Option<usize> {
    let (_, id) = *state.captures.iter().find(|c| c.0 == group)?;
    let obj = state.objects.get(id)?;
    (obj.alive && obj.hit_group == group).then_some(id)
}
