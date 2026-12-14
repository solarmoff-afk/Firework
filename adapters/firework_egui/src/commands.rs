// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::app::FireworkEguiApp;
use crate::hit_test::{captured_target, hit_test};
use crate::render::ripple::{ActiveRipple, init_renderer};
use crate::render::text::measure_or_cache_text;
use crate::state::ADAPTER_STATE;
use eframe::egui;
use firework_ui::{AdapterCommand, AdapterResult};

pub fn egui_adapter(cmd: AdapterCommand<'_>) -> AdapterResult {
    let mut state = ADAPTER_STATE.lock().unwrap();

    match cmd {
        AdapterCommand::RunLoop {
            title,
            width,
            height,
            listener,
        } => {
            state.listener = Some(listener);
            #[cfg(target_os = "android")]
            let android_app = state.android_app.take();
            drop(state);

            #[allow(unused_mut)]
            let mut options = eframe::NativeOptions {
                viewport: egui::ViewportBuilder::default()
                    .with_inner_size([width as f32, height as f32]),
                ..Default::default()
            };

            #[cfg(target_os = "android")]
            if let Some(app) = android_app {
                use winit::platform::android::EventLoopBuilderExtAndroid;
                options.event_loop_builder = Some(Box::new(move |builder| {
                    builder.with_android_app(app);
                }));
            }

            let _ = eframe::run_native(
                title,
                options,
                Box::new(|cc| {
                    let shader_lang = init_renderer(cc);
                    {
                        let mut state = ADAPTER_STATE.lock().unwrap();
                        state.shader_lang = shader_lang;
                    }
                    Ok(Box::new(FireworkEguiApp::default()))
                }),
            );

            AdapterResult::Void
        }

        AdapterCommand::RemoveAll => {
            state.remove_all();
            AdapterResult::Void
        }

        AdapterCommand::NewRect { layout: _ } => {
            let index = state.alloc_object(false);
            AdapterResult::Handle(index)
        }

        AdapterCommand::NewText { layout: _ } => {
            let index = state.alloc_object(true);
            AdapterResult::Handle(index)
        }

        AdapterCommand::PushText { handle, text, mode } => {
            if let Some(obj) = state.objects.get_mut(handle) {
                obj.text_segments.push((text.to_string(), mode));
                obj.invalidate_text_cache();
            }
            AdapterResult::Void
        }

        AdapterCommand::ClearText(id) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.text_segments.clear();
                obj.invalidate_text_cache();
            }
            AdapterResult::Void
        }

        AdapterCommand::MeasureText(id) => {
            let ctx = state.ctx.clone();
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.alive && obj.is_text {
                    let (w, h) = measure_or_cache_text(obj, ctx.as_ref());
                    return AdapterResult::Size(w, h);
                }
            }
            AdapterResult::Size(0, 0)
        }

        AdapterCommand::SetTextAlign(id, align) => {
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.text_align != align {
                    obj.text_align = align;
                    obj.invalidate_text_cache();
                }
            }
            AdapterResult::Void
        }

        AdapterCommand::SetTextWrapWidth(id, width) => {
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.text_wrap_width != width {
                    obj.text_wrap_width = width;
                    obj.invalidate_text_cache();
                }
            }
            AdapterResult::Void
        }

        AdapterCommand::SetPosition(id, pos) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.pos = pos;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetSize(id, size) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.size = size;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetColor(id, color) => {
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.color != color {
                    obj.color = color;
                    if obj.is_text {
                        obj.invalidate_text_cache();
                    }
                }
            }
            AdapterResult::Void
        }

        AdapterCommand::SetZ(id, z) => {
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.z_index != z {
                    obj.z_index = z;
                    state.order_dirty = true;
                }
            }
            AdapterResult::Void
        }

        AdapterCommand::SetVisible(id, visible) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.visible = visible;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetCornerRadius(id, radius) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.corner_radius = radius;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetBorder(id, width, color) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.border_width = width;
                obj.border_color = color;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetFontSize(id, size) => {
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.font_size != size {
                    obj.font_size = size;
                    obj.invalidate_text_cache();
                }
            }
            AdapterResult::Void
        }

        AdapterCommand::SetClipTo(id, clip_id) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.clip_to = Some(clip_id);
            }
            AdapterResult::Void
        }

        AdapterCommand::SetVCanvas(id, rect) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.vcanvas = rect;
            }
            AdapterResult::Void
        }

        AdapterCommand::SharedVCanvas(id, rect_id) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.vcanvas_ref = Some(rect_id);
            }
            AdapterResult::Void
        }

        AdapterCommand::SetShadowOffset(id, offset) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.shadow_offset = offset;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetShadowBlur(id, blur) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.shadow_blur = blur;
            }
            AdapterResult::Void
        }

        AdapterCommand::SetShadowColor(id, color) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.shadow_color = color;
            }
            AdapterResult::Void
        }

        AdapterCommand::Ripple(id, params) => {
            if let Some(obj) = state.objects.get_mut(id) {
                if obj.alive && !obj.is_text {
                    obj.ripples.push(ActiveRipple {
                        params,
                        elapsed_secs: 0.0,
                        duration_secs: (params.duration_ms.max(1) as f32) / 1000.0,
                    });
                }
            }
            AdapterResult::Void
        }

        AdapterCommand::Remove(id) => {
            state.free_object(id);
            AdapterResult::Void
        }

        AdapterCommand::SetHitGroup(id, group) => {
            if let Some(obj) = state.objects.get_mut(id) {
                obj.hit_group = group;
            }
            AdapterResult::Void
        }

        AdapterCommand::ResolveHit(group, (ax, ay, aw, ah)) => {
            if state.pointer_down && !state.capture_armed {
                if let Some(id) = captured_target(&state, group) {
                    return AdapterResult::Handle(id);
                }
            }

            state.ensure_draw_order();
            let found = hit_test(&state.objects, &state.draw_order, group, ax, ay, aw, ah);

            if state.capture_armed {
                if let Some(id) = found {
                    if !state.captures.iter().any(|c| c.0 == group) {
                        state.captures.push((group, id));
                    }
                }
            }

            match found {
                Some(id) => AdapterResult::Handle(id),
                None => AdapterResult::Fail,
            }
        }

        AdapterCommand::GetShaderLanguage => AdapterResult::ShaderLang(state.shader_lang),

        AdapterCommand::GetViewport => {
            let size = if let Some(ctx) = &state.ctx {
                let rect = ctx.input(|i| i.screen_rect());
                let w = rect.width().max(0.0) as u32;
                let h = rect.height().max(0.0) as u32;
                state.viewport = (w, h);
                (w, h)
            } else {
                state.viewport
            };

            AdapterResult::Size(size.0, size.1)
        }

        AdapterCommand::SetBackgroundColor(color) => {
            state.background_color = color;
            AdapterResult::Void
        }

        AdapterCommand::Render => AdapterResult::Void,
    }
}
