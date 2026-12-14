// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

pub mod ripple;
pub mod shadow;
pub mod text;

use crate::hit_test::resolve_vcanvas;
use crate::render::ripple::{ActiveRipple, draw_ripple};
use crate::render::shadow::draw_gaussian_shadow;
use crate::render::text::create_layout_job;
use crate::state::ADAPTER_STATE;
use eframe::egui;
use std::sync::Arc;

enum DrawKind {
    Rect {
        rounding: egui::Rounding,
        border_width: u16,
        border_color: (u8, u8, u8, u8),
        ripples: Vec<ActiveRipple>,
    },
    Text {
        galley: Option<Arc<egui::Galley>>,
        pending_layout_idx: Option<usize>,
    },
}

struct DrawItem {
    pos: (i32, i32),
    size: (i32, i32),
    vcanvas: (i32, i32, i32, i32),
    color: (u8, u8, u8, u8),
    clip_to: Option<usize>,
    shadow_offset: (i16, i16),
    shadow_blur: u16,
    shadow_color: (u8, u8, u8, u8),
    kind: DrawKind,
}

#[derive(Default)]
pub(crate) struct FrameBuffers {
    items: Vec<DrawItem>,
    clip_rects: Vec<Option<egui::Rect>>,
    pending_jobs: Vec<(usize, egui::text::LayoutJob)>,
    built_galleys: Vec<(usize, Arc<egui::Galley>)>,
}

pub(crate) fn paint_frame(
    ctx: &egui::Context,
    screen_rect: egui::Rect,
    dt_seconds: f32,
    bufs: &mut FrameBuffers,
) {
    bufs.items.clear();
    bufs.pending_jobs.clear();
    bufs.built_galleys.clear();

    let (bg, shader_lang) = {
        let mut state = ADAPTER_STATE.lock().unwrap();
        let st = &mut *state;
        st.ensure_draw_order();

        bufs.clip_rects.clear();
        bufs.clip_rects.resize(st.objects.len(), None);

        let ripple_dt = dt_seconds.min(0.25);

        for idx_pos in 0..st.draw_order.len() {
            let i = st.draw_order[idx_pos];

            if !st.objects[i].alive {
                continue;
            }

            if !st.objects[i].ripples.is_empty() {
                for r in &mut st.objects[i].ripples {
                    r.elapsed_secs += ripple_dt;
                }
                st.objects[i]
                    .ripples
                    .retain(|r| r.elapsed_secs < r.duration_secs);
            }

            let v = resolve_vcanvas(&st.objects, &st.objects[i]);
            let obj = &st.objects[i];

            bufs.clip_rects[i] = Some(egui::Rect::from_min_size(
                egui::pos2((obj.pos.0 + v.0) as f32, (obj.pos.1 + v.1) as f32),
                egui::vec2(obj.size.0 as f32, obj.size.1 as f32),
            ));

            if !obj.visible {
                continue;
            }

            let kind = if obj.is_text {
                if let Some(galley) = obj.cached_galley.as_ref().filter(|_| !obj.galley_dirty) {
                    DrawKind::Text {
                        galley: Some(Arc::clone(galley)),
                        pending_layout_idx: None,
                    }
                } else {
                    let slot = bufs.pending_jobs.len();
                    bufs.pending_jobs.push((i, create_layout_job(obj)));
                    DrawKind::Text {
                        galley: None,
                        pending_layout_idx: Some(slot),
                    }
                }
            } else {
                DrawKind::Rect {
                    rounding: egui::Rounding {
                        nw: obj.corner_radius.0 as f32,
                        ne: obj.corner_radius.1 as f32,
                        se: obj.corner_radius.2 as f32,
                        sw: obj.corner_radius.3 as f32,
                    },
                    border_width: obj.border_width,
                    border_color: obj.border_color,

                    // Для объектов без активных ripple Vec::new() не выделяет память
                    ripples: if obj.ripples.is_empty() {
                        Vec::new()
                    } else {
                        obj.ripples.clone()
                    },
                }
            };

            bufs.items.push(DrawItem {
                pos: obj.pos,
                size: obj.size,
                vcanvas: v,
                color: obj.color,
                clip_to: obj.clip_to,
                shadow_offset: obj.shadow_offset,
                shadow_blur: obj.shadow_blur,
                shadow_color: obj.shadow_color,
                kind,
            });
        }

        (st.background_color, st.shader_lang)
    };

    // Layout изменённых текстов выполняем без блокировки ADAPTER_STATE
    if !bufs.pending_jobs.is_empty() {
        ctx.fonts(|f| {
            for (obj_id, job) in bufs.pending_jobs.drain(..) {
                bufs.built_galleys.push((obj_id, f.layout_job(job)));
            }
        });

        for item in &mut bufs.items {
            if let DrawKind::Text {
                galley,
                pending_layout_idx: Some(slot),
            } = &mut item.kind
            {
                *galley = Some(Arc::clone(&bufs.built_galleys[*slot].1));
            }
        }

        let mut state = ADAPTER_STATE.lock().unwrap();
        for (obj_id, galley) in bufs.built_galleys.drain(..) {
            if let Some(obj) = state.objects.get_mut(obj_id) {
                if obj.alive && obj.is_text {
                    obj.cached_galley = Some(galley);
                    obj.galley_dirty = false;
                }
            }
        }
    }

    let frame = if bg.3 > 0 {
        egui::Frame::none().fill(egui::Color32::from_rgba_unmultiplied(
            bg.0, bg.1, bg.2, bg.3,
        ))
    } else {
        egui::Frame::none()
    };

    let mut wgpu_slot_counter = 0usize;

    egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
        let base_painter = ui.painter();

        for item in &bufs.items {
            let rect = egui::Rect::from_min_size(
                egui::pos2(
                    (item.pos.0 + item.vcanvas.0) as f32,
                    (item.pos.1 + item.vcanvas.1) as f32,
                ),
                egui::vec2(item.size.0 as f32, item.size.1 as f32),
            );

            let color = egui::Color32::from_rgba_unmultiplied(
                item.color.0,
                item.color.1,
                item.color.2,
                item.color.3,
            );

            let clip_to_rect = item
                .clip_to
                .and_then(|cid| bufs.clip_rects.get(cid).copied().flatten());

            let has_vcanvas = item.vcanvas.2 > 0 && item.vcanvas.3 > 0;
            let current_painter = match (clip_to_rect, has_vcanvas) {
                (Some(cr), true) => {
                    let vc = egui::Rect::from_min_size(
                        egui::pos2(item.vcanvas.0 as f32, item.vcanvas.1 as f32),
                        egui::vec2(item.vcanvas.2 as f32, item.vcanvas.3 as f32),
                    );
                    base_painter.with_clip_rect(cr.intersect(vc))
                }
                (Some(cr), false) => base_painter.with_clip_rect(cr),
                (None, true) => {
                    let vc = egui::Rect::from_min_size(
                        egui::pos2(item.vcanvas.0 as f32, item.vcanvas.1 as f32),
                        egui::vec2(item.vcanvas.2 as f32, item.vcanvas.3 as f32),
                    );
                    base_painter.with_clip_rect(vc)
                }
                (None, false) => base_painter.clone(),
            };

            match &item.kind {
                DrawKind::Text { galley, .. } => {
                    if let Some(galley) = galley {
                        if item.shadow_color.3 > 0 {
                            let shadow_pos = egui::pos2(
                                rect.min.x + item.shadow_offset.0 as f32,
                                rect.min.y + item.shadow_offset.1 as f32,
                            );
                            let shadow_color = egui::Color32::from_rgba_unmultiplied(
                                item.shadow_color.0,
                                item.shadow_color.1,
                                item.shadow_color.2,
                                item.shadow_color.3,
                            );
                            current_painter.galley(shadow_pos, Arc::clone(galley), shadow_color);
                        }
                        current_painter.galley(rect.min, Arc::clone(galley), color);
                    }
                }
                DrawKind::Rect {
                    rounding,
                    border_width,
                    border_color,
                    ripples,
                } => {
                    if item.shadow_color.3 > 0 {
                        draw_gaussian_shadow(
                            &current_painter,
                            rect,
                            *rounding,
                            item.shadow_offset,
                            item.shadow_blur,
                            item.shadow_color,
                        );
                    }

                    let stroke_color = egui::Color32::from_rgba_unmultiplied(
                        border_color.0,
                        border_color.1,
                        border_color.2,
                        border_color.3,
                    );
                    let stroke = egui::Stroke::new(*border_width as f32, stroke_color);

                    current_painter.rect(rect, *rounding, color, stroke);

                    for ripple in ripples {
                        draw_ripple(
                            &current_painter,
                            *rounding,
                            rect,
                            screen_rect,
                            ripple,
                            shader_lang,
                            &mut wgpu_slot_counter,
                        );
                    }
                }
            }
        }
    });
}
