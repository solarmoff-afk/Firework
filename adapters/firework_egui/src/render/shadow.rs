// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use eframe::egui;
use egui::epaint::Shadow;

pub(crate) fn draw_gaussian_shadow(
    painter: &egui::Painter,
    rect: egui::Rect,
    rounding: egui::Rounding,
    offset: (i16, i16),
    blur: u16,
    color: (u8, u8, u8, u8),
) {
    let offset_vec = egui::vec2(offset.0 as f32, offset.1 as f32);

    if blur == 0 {
        let shadow_color =
            egui::Color32::from_rgba_unmultiplied(color.0, color.1, color.2, color.3);
        let shadow = Shadow {
            offset: offset_vec,
            blur: 0.0,
            spread: 0.0,
            color: shadow_color,
        };
        painter.add(shadow.as_shape(rect, rounding));
        return;
    }

    let sigma = blur as f32 * 0.57735 + 0.5;
    let total_alpha = color.3 as f32 / 255.0;

    const STEPS: [(f32, f32); 5] = [
        (1.5, 0.28),
        (2.5, 0.28),
        (3.7, 0.22),
        (5.2, 0.14),
        (7.0, 0.08),
    ];

    for (width_mul, weight) in STEPS {
        let layer_alpha = (1.0 - (1.0 - total_alpha).powf(weight)) * 255.0;
        let alpha_u8 = layer_alpha.round().clamp(0.0, 255.0) as u8;
        if alpha_u8 == 0 {
            continue;
        }

        let layer_color =
            egui::Color32::from_rgba_unmultiplied(color.0, color.1, color.2, alpha_u8);

        let shadow = Shadow {
            offset: offset_vec,
            blur: sigma * width_mul,
            spread: 0.0,
            color: layer_color,
        };

        painter.add(shadow.as_shape(rect, rounding));
    }
}
