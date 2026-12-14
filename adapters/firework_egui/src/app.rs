// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::input::{InputTracker, PointerInput, dispatch_input};
use crate::render::{FrameBuffers, paint_frame};
use crate::state::ADAPTER_STATE;
use eframe::egui;
use firework_ui::AdapterEvent;

#[derive(Default)]
pub(crate) struct FireworkEguiApp {
    input_tracker: InputTracker,
    inputs_buf: Vec<PointerInput>,
    frame_buffers: FrameBuffers,
}

impl eframe::App for FireworkEguiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (screen_rect, dt_seconds, close_requested) =
            ctx.input(|i| (i.screen_rect(), i.stable_dt, i.viewport().close_requested()));

        let (listener, viewport_event) = {
            let mut state = ADAPTER_STATE.lock().unwrap();
            if state.ctx.is_none() {
                state.ctx = Some(ctx.clone());
            }

            let w = screen_rect.width().max(0.0) as u32;
            let h = screen_rect.height().max(0.0) as u32;
            let old = state.viewport;
            state.viewport = (w, h);

            let changed = old != (0, 0) && old != (w, h);
            (state.listener, if changed { Some((w, h)) } else { None })
        };

        self.input_tracker.collect(ctx, &mut self.inputs_buf);

        if let Some(listener) = listener {
            if let Some((w, h)) = viewport_event {
                listener(AdapterEvent::Viewport(w, h));
            }

            let dt_ms = (dt_seconds * 1000.0).round() as u32;
            listener(AdapterEvent::Tick(dt_ms.min(250)));

            if close_requested {
                listener(AdapterEvent::CloseRequest);
            }

            for input in self.inputs_buf.drain(..) {
                dispatch_input(listener, input);
            }
        } else {
            self.inputs_buf.clear();
        }

        paint_frame(ctx, screen_rect, dt_seconds, &mut self.frame_buffers);

        ctx.request_repaint();
    }
}
