// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

#[cfg(any(not(feature = "wgpu"), feature = "glow"))]
mod glsl;
#[cfg(feature = "wgpu")]
mod wgpu;

use eframe::egui;
use firework_ui::{RippleParams, ShaderLanguage};

#[derive(Clone)]
pub(crate) struct ActiveRipple {
    pub params: RippleParams,
    pub elapsed_secs: f32,
    pub duration_secs: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct RippleUniforms {
    pub rect_ndc: [f32; 4],
    pub rect_size: [f32; 2],
    pub rounding: [f32; 4],
    pub color: [f32; 4],
    pub composite_1: [f32; 4],
    pub center: [f32; 2],
    pub max_radius: f32,
    pub resolution_scale: [f32; 2],
    pub noise_scale: [f32; 2],
    pub noise_phase: f32,
    pub circle1: [f32; 2],
    pub circle2: [f32; 2],
    pub circle3: [f32; 2],
    pub rotation1: [f32; 2],
    pub rotation2: [f32; 2],
    pub rotation3: [f32; 2],
}

pub(crate) fn compute_ripple_uniforms(
    rounding: egui::Rounding,
    rect: egui::Rect,
    _screen_rect: egui::Rect,
    ripple: &ActiveRipple,
) -> RippleUniforms {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);

    let t = (ripple.elapsed_secs / ripple.duration_secs.max(0.001)).clamp(0.0, 1.0);

    let r_t = (t / 0.65).min(1.0);
    let radius_scale = 1.0 - (1.0 - r_t).powi(3);

    let fade_in = (t / 0.15).min(1.0);
    let fade_out = if t > 0.55 {
        1.0 - ((t - 0.55) / 0.45)
    } else {
        1.0
    };
    let u_alpha = (fade_in * fade_out).clamp(0.0, 1.0);

    let base_a = ripple.params.color.3 as f32 / 255.0;
    let sparkle_alpha = if ripple.params.sparkle {
        let sp_in = (t / 0.18).min(1.0);
        let sp_out = if t > 0.35 {
            (1.0 - (t - 0.35) / 0.50).max(0.0)
        } else {
            1.0
        };
        sp_in * sp_out * base_a * 0.45
    } else {
        0.0
    };

    let u_blur = 0.28 + 0.45 * (1.0 - radius_scale);

    let center_local = match ripple.params.center {
        Some((cx, cy)) => [(cx as f32) - rect.min.x, (cy as f32) - rect.min.y],
        None => [w * 0.5, h * 0.5],
    };

    let max_radius = if ripple.params.max_radius > 0 {
        ripple.params.max_radius as f32
    } else {
        let dx = center_local[0].max(w - center_local[0]);
        let dy = center_local[1].max(h - center_local[1]);
        (dx * dx + dy * dy).sqrt().max(1.0)
    };

    let a1 = t * 0.6;
    let a2 = -t * 0.45;
    let a3 = t * 0.3;

    RippleUniforms {
        rect_ndc: [-1.0, 1.0, 1.0, -1.0],
        rect_size: [w, h],
        rounding: [rounding.nw, rounding.ne, rounding.se, rounding.sw],
        color: [
            ripple.params.color.0 as f32 / 255.0,
            ripple.params.color.1 as f32 / 255.0,
            ripple.params.color.2 as f32 / 255.0,
            base_a,
        ],
        composite_1: [u_alpha, sparkle_alpha, u_blur, radius_scale],
        center: center_local,
        max_radius,
        resolution_scale: [1.0 / w, 1.0 / h],
        noise_scale: [4.0, 4.0],
        noise_phase: t,
        circle1: [0.2 + 0.15 * t, 0.3 - 0.1 * t],
        circle2: [0.7 - 0.1 * t, 0.6 + 0.15 * t],
        circle3: [0.5 + 0.1 * t, 0.2 + 0.2 * t],
        rotation1: [a1.cos(), a1.sin()],
        rotation2: [a2.cos(), a2.sin()],
        rotation3: [a3.cos(), a3.sin()],
    }
}

fn draw_ripple_software(
    painter: &egui::Painter,
    rect: egui::Rect,
    ripple: &ActiveRipple,
    u: &RippleUniforms,
) {
    let alpha = (u.composite_1[0] * u.color[3] * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    if alpha > 0 {
        let clipped = painter.with_clip_rect(rect.intersect(painter.clip_rect()));
        let center_pos = egui::pos2(rect.min.x + u.center[0], rect.min.y + u.center[1]);
        let radius = u.max_radius * u.composite_1[3];
        let fill = egui::Color32::from_rgba_unmultiplied(
            ripple.params.color.0,
            ripple.params.color.1,
            ripple.params.color.2,
            alpha,
        );
        clipped.circle_filled(center_pos, radius, fill);
    }
}

#[allow(unused_variables)]
pub(crate) fn draw_ripple(
    painter: &egui::Painter,
    rounding: egui::Rounding,
    rect: egui::Rect,
    screen_rect: egui::Rect,
    ripple: &ActiveRipple,
    shader_lang: ShaderLanguage,
    wgpu_slot_counter: &mut usize,
) {
    let u = compute_ripple_uniforms(rounding, rect, screen_rect, ripple);

    match shader_lang {
        #[cfg(any(not(feature = "wgpu"), feature = "glow"))]
        ShaderLanguage::Glsl => glsl::add_callback(painter, rect, u),
        #[cfg(feature = "wgpu")]
        ShaderLanguage::Wgsl => wgpu::add_callback(painter, rect, &u, wgpu_slot_counter),
        _ => draw_ripple_software(painter, rect, ripple, &u),
    }
}

pub(crate) fn init_renderer(cc: &eframe::CreationContext<'_>) -> ShaderLanguage {
    #[cfg(any(not(feature = "wgpu"), feature = "glow"))]
    if let Some(gl) = &cc.gl {
        if glsl::try_init_gl(gl) {
            return ShaderLanguage::Glsl;
        }
        return ShaderLanguage::Software;
    }

    #[cfg(feature = "wgpu")]
    if let Some(wgpu_render_state) = &cc.wgpu_render_state {
        wgpu::init_resources(wgpu_render_state);
        return ShaderLanguage::Wgsl;
    }

    let _ = cc;
    ShaderLanguage::Software
}
