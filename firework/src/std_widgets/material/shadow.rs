// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use firework_adapter::{AdapterCommand, AdapterResult};

use crate::AdapterClickPhase;
use crate::layout::{Constraints, Size};
use crate::std_widgets::widget::Widget;
use crate::{BuildContext, IntoCornerRadius, IntoSise, adapter_command};

const KEY_UMBRA_ALPHA: u8 = 0x33; // 0.20
const KEY_PENUMBRA_ALPHA: u8 = 0x24; // 0.14
const AMBIENT_ALPHA: u8 = 0x1F; // 0.12

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ShadowLayer {
    offset: (i16, i16),
    blur: u16,
    spread: i16,
    alpha: u8,
}

impl ShadowLayer {
    const ZERO: Self = Self {
        offset: (0, 0),
        blur: 0,
        spread: 0,
        alpha: 0,
    };

    const fn new(offset_x: i16, offset_y: i16, blur: u16, spread: i16, alpha: u8) -> Self {
        Self {
            offset: (offset_x, offset_y),
            blur,
            spread,
            alpha,
        }
    }
}

const ELEVATION_TABLE: &[(i32, [ShadowLayer; 3])] = &[
    (0, [ShadowLayer::ZERO, ShadowLayer::ZERO, ShadowLayer::ZERO]),
    (
        1,
        [
            ShadowLayer::new(0, 2, 1, -1, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 1, 1, 0, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 1, 3, 0, AMBIENT_ALPHA),
        ],
    ),
    (
        2,
        [
            ShadowLayer::new(0, 3, 1, -2, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 2, 2, 0, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 1, 5, 0, AMBIENT_ALPHA),
        ],
    ),
    (
        3,
        [
            ShadowLayer::new(0, 3, 3, -2, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 3, 4, 0, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 1, 8, 0, AMBIENT_ALPHA),
        ],
    ),
    (
        4,
        [
            ShadowLayer::new(0, 2, 4, -1, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 4, 5, 0, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 1, 10, 0, AMBIENT_ALPHA),
        ],
    ),
    (
        6,
        [
            ShadowLayer::new(0, 3, 5, -1, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 6, 10, 0, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 1, 18, 0, AMBIENT_ALPHA),
        ],
    ),
    (
        8,
        [
            ShadowLayer::new(0, 5, 5, -3, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 8, 10, 1, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 3, 14, 2, AMBIENT_ALPHA),
        ],
    ),
    (
        9,
        [
            ShadowLayer::new(0, 5, 6, -3, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 9, 12, 1, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 3, 16, 2, AMBIENT_ALPHA),
        ],
    ),
    (
        12,
        [
            ShadowLayer::new(0, 7, 8, -4, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 12, 17, 2, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 5, 22, 4, AMBIENT_ALPHA),
        ],
    ),
    (
        16,
        [
            ShadowLayer::new(0, 8, 10, -5, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 16, 24, 2, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 6, 30, 5, AMBIENT_ALPHA),
        ],
    ),
    (
        24,
        [
            ShadowLayer::new(0, 11, 15, -7, KEY_UMBRA_ALPHA),
            ShadowLayer::new(0, 24, 38, 3, KEY_PENUMBRA_ALPHA),
            ShadowLayer::new(0, 9, 46, 8, AMBIENT_ALPHA),
        ],
    ),
];

fn lerp_i32(a: i32, b: i32, num: i32, den: i32) -> i32 {
    a + ((b - a) * num + (if b >= a { den / 2 } else { -(den / 2) })) / den
}

fn lerp_layer(a: ShadowLayer, b: ShadowLayer, num: i32, den: i32) -> ShadowLayer {
    ShadowLayer {
        offset: (
            lerp_i32(a.offset.0 as i32, b.offset.0 as i32, num, den) as i16,
            lerp_i32(a.offset.1 as i32, b.offset.1 as i32, num, den) as i16,
        ),
        blur: lerp_i32(a.blur as i32, b.blur as i32, num, den).max(0) as u16,
        spread: lerp_i32(a.spread as i32, b.spread as i32, num, den) as i16,
        alpha: lerp_i32(a.alpha as i32, b.alpha as i32, num, den).clamp(0, 255) as u8,
    }
}

fn resolve_elevation(elevation: i32) -> [ShadowLayer; 3] {
    if elevation <= 0 {
        return ELEVATION_TABLE[0].1;
    }

    let last = ELEVATION_TABLE.last().unwrap();
    if elevation >= last.0 {
        return last.1;
    }

    for window in ELEVATION_TABLE.windows(2) {
        let (e0, l0) = window[0];
        let (e1, l1) = window[1];

        if elevation == e0 {
            return l0;
        }
        if elevation == e1 {
            return l1;
        }
        if elevation > e0 && elevation < e1 {
            let num = elevation - e0;
            let den = e1 - e0;
            return [
                lerp_layer(l0[0], l1[0], num, den),
                lerp_layer(l0[1], l1[1], num, den),
                lerp_layer(l0[2], l1[2], num, den),
            ];
        }
    }

    last.1
}

#[inline]
fn adjust_radius(radius: u16, spread: i16) -> u16 {
    if radius == 0 && spread > 0 {
        0
    } else {
        (radius as i32 + spread as i32).max(0) as u16
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MaterialShadow {
    handles: [usize; 3],
    pos: (i32, i32),
    size: (i32, i32),
    corner_radius: (u16, u16, u16, u16),
    color: (u8, u8, u8),
    elevation: i32,
    visible: bool,
    z_index: i16,
    _layout: u16,
}

impl MaterialShadow {
    pub fn new(layout: u16) -> Option<Self> {
        let h0 = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(h) => h,
            _ => return None,
        };

        let h1 = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(h) => h,
            _ => {
                let _ = adapter_command(AdapterCommand::Remove(h0));
                return None;
            }
        };

        let h2 = match adapter_command(AdapterCommand::NewRect { layout }) {
            AdapterResult::Handle(h) => h,
            _ => {
                let _ = adapter_command(AdapterCommand::Remove(h0));
                let _ = adapter_command(AdapterCommand::Remove(h1));
                return None;
            }
        };

        let handles = [h0, h1, h2];
        for h in handles {
            let _ = adapter_command(AdapterCommand::SetColor(h, (0, 0, 0, 0)));
            let _ = adapter_command(AdapterCommand::SetVisible(h, false));
        }

        Some(Self {
            handles,
            pos: (0, 0),
            size: (0, 0),
            corner_radius: (0, 0, 0, 0),
            color: (0, 0, 0),
            elevation: 0,
            visible: true,
            z_index: 0,
            _layout: layout,
        })
    }

    pub fn position(&mut self, position: (i32, i32)) -> Self {
        self.pos = position;
        self.sync_geometry();
        *self
    }

    pub fn width(&mut self, width: i32) -> Self {
        self.size.0 = width;
        self.sync_geometry();
        *self
    }

    pub fn height(&mut self, height: i32) -> Self {
        self.size.1 = height;
        self.sync_geometry();
        *self
    }

    pub fn size<S: IntoSise>(&mut self, size: S) -> Self {
        self.size = size.into_size();
        self.sync_geometry();
        *self
    }

    pub fn rounded<R: IntoCornerRadius>(&mut self, radius: R) -> Self {
        self.corner_radius = radius.into_corner_radius();
        self.sync_geometry();
        *self
    }

    pub fn elevation(&mut self, elevation: i32) -> Self {
        self.elevation = elevation;
        self.sync_all();
        *self
    }

    /// Опциональный оттенок тени (по умолчанию чёрный, как в материал)
    pub fn color(&mut self, color: (u8, u8, u8)) -> Self {
        self.color = color;
        self.sync_shadow_style();
        *self
    }

    pub fn z(&mut self, z: i16) -> Self {
        self.apply_z(z);
        *self
    }

    pub fn visible(&mut self, visible: bool) -> Self {
        self.visible = visible;
        self.sync_visibility();
        *self
    }

    pub fn __id(&self) -> usize {
        self.handles[0]
    }

    pub fn __set_vcanvas(self, handle: usize) -> Self {
        self.set_vcanvas(handle);
        self
    }

    fn apply_z(&mut self, z: i16) {
        self.z_index = z;
        for (idx, &handle) in self.handles.iter().enumerate() {
            let _ = adapter_command(AdapterCommand::SetZ(handle, z.saturating_add(idx as i16)));
        }
    }

    fn sync_all(&self) {
        self.sync_geometry();
        self.sync_shadow_style();
        self.sync_visibility();
    }

    fn sync_geometry(&self) {
        let layers = resolve_elevation(self.elevation);

        for (handle, layer) in self.handles.iter().zip(layers.iter()) {
            let s = layer.spread as i32;
            let layer_pos = (self.pos.0 - s, self.pos.1 - s);
            let layer_size = ((self.size.0 + s * 2).max(0), (self.size.1 + s * 2).max(0));
            let layer_radius = (
                adjust_radius(self.corner_radius.0, layer.spread),
                adjust_radius(self.corner_radius.1, layer.spread),
                adjust_radius(self.corner_radius.2, layer.spread),
                adjust_radius(self.corner_radius.3, layer.spread),
            );

            let _ = adapter_command(AdapterCommand::SetPosition(*handle, layer_pos));
            let _ = adapter_command(AdapterCommand::SetSize(*handle, layer_size));
            let _ = adapter_command(AdapterCommand::SetCornerRadius(*handle, layer_radius));
        }
    }

    fn sync_shadow_style(&self) {
        let layers = resolve_elevation(self.elevation);

        for (handle, layer) in self.handles.iter().zip(layers.iter()) {
            let _ = adapter_command(AdapterCommand::SetShadowOffset(*handle, layer.offset));
            let _ = adapter_command(AdapterCommand::SetShadowBlur(*handle, layer.blur));
            let _ = adapter_command(AdapterCommand::SetShadowColor(
                *handle,
                (self.color.0, self.color.1, self.color.2, layer.alpha),
            ));
        }
    }

    fn sync_visibility(&self) {
        let layers = resolve_elevation(self.elevation);

        for (handle, layer) in self.handles.iter().zip(layers.iter()) {
            let is_layer_visible = self.visible && self.elevation > 0 && layer.alpha > 0;
            let _ = adapter_command(AdapterCommand::SetVisible(*handle, is_layer_visible));
        }
    }
}

impl Widget for MaterialShadow {
    fn position(&mut self, position: (i32, i32)) {
        MaterialShadow::position(self, position);
    }

    fn visible(&mut self, state: bool) {
        MaterialShadow::visible(self, state);
    }

    fn unmount(self) {
        for handle in self.handles {
            let _ = adapter_command(AdapterCommand::SetVisible(handle, false));
            let _ = adapter_command(AdapterCommand::Remove(handle));
        }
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
            self.size = (width, height);
            self.sync_geometry();
        }

        Size {
            width: self.size.0,
            height: self.size.1,
        }
    }

    fn get_z_size(&mut self) -> i16 {
        3
    }

    fn set_z(&mut self, z: i16) {
        self.apply_z(z);
    }

    fn set_vcanvas(&self, vcanvas_handle: usize) {
        for &handle in &self.handles {
            let _ = adapter_command(AdapterCommand::SharedVCanvas(handle, vcanvas_handle));
        }
    }

    fn __event(&mut self, _context: BuildContext) {}

    fn __tick(&mut self, _delta: u32) -> bool {
        false
    }

    fn __on_click(&self, _context: (u32, u32)) {}

    fn __on_touch(&self, _position: (u32, u32), _phase: AdapterClickPhase) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flutter_elevation_exact_values() {
        let e0 = resolve_elevation(0);
        assert_eq!(e0, [ShadowLayer::ZERO; 3]);

        let e8 = resolve_elevation(8);
        assert_eq!(e8[0], ShadowLayer::new(0, 5, 5, -3, KEY_UMBRA_ALPHA));
        assert_eq!(e8[1], ShadowLayer::new(0, 8, 10, 1, KEY_PENUMBRA_ALPHA));
        assert_eq!(e8[2], ShadowLayer::new(0, 3, 14, 2, AMBIENT_ALPHA));

        let e24 = resolve_elevation(24);
        assert_eq!(e24[0], ShadowLayer::new(0, 11, 15, -7, KEY_UMBRA_ALPHA));
        assert_eq!(e24[1], ShadowLayer::new(0, 24, 38, 3, KEY_PENUMBRA_ALPHA));
        assert_eq!(e24[2], ShadowLayer::new(0, 9, 46, 8, AMBIENT_ALPHA));
    }

    #[test]
    fn test_elevation_interpolation() {
        let e5 = resolve_elevation(5);
        assert_eq!(e5[0].blur, 5);
        assert_eq!(e5[1].offset, (0, 5));
        assert_eq!(e5[2].blur, 14);
    }
}
