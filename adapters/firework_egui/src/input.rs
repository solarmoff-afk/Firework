// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::state::ADAPTER_STATE;
use eframe::egui;
use firework_ui::{AdapterClickPhase, AdapterEvent};

pub(crate) enum PointerInput {
    Press(u32, u32),
    Move(u32, u32),
    Release(u32, u32),
    Key(u32),
}

#[inline]
fn to_px(pos: egui::Pos2) -> (u32, u32) {
    (pos.x.max(0.0) as u32, pos.y.max(0.0) as u32)
}

#[derive(Default)]
pub(crate) struct InputTracker {
    pointer_down: bool,
    last_pos: egui::Pos2,
}

impl InputTracker {
    pub fn collect(&mut self, ctx: &egui::Context, out: &mut Vec<PointerInput>) {
        out.clear();

        ctx.input(|i| {
            let mut pending_move: Option<egui::Pos2> = None;

            for event in &i.events {
                match event {
                    egui::Event::PointerMoved(pos) => {
                        self.last_pos = *pos;
                        if self.pointer_down {
                            pending_move = Some(*pos);
                        }
                    }

                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        ..
                    } => {
                        if let Some(p) = pending_move.take() {
                            let (x, y) = to_px(p);
                            out.push(PointerInput::Move(x, y));
                        }

                        self.last_pos = *pos;
                        let (x, y) = to_px(*pos);

                        if *pressed {
                            if !self.pointer_down {
                                self.pointer_down = true;
                                out.push(PointerInput::Press(x, y));
                            }
                        } else if self.pointer_down {
                            self.pointer_down = false;
                            out.push(PointerInput::Release(x, y));
                        }
                    }

                    egui::Event::Text(text) => {
                        for c in text.chars() {
                            out.push(PointerInput::Key(c as u32));
                        }
                    }

                    egui::Event::Key {
                        key: egui::Key::Backspace,
                        pressed: true,
                        ..
                    } => {
                        out.push(PointerInput::Key(8));
                    }

                    egui::Event::Key {
                        key: egui::Key::Enter,
                        pressed: true,
                        ..
                    } => {
                        out.push(PointerInput::Key(13));
                    }

                    _ => {}
                }
            }

            if let Some(p) = pending_move.take() {
                if self.pointer_down {
                    let (x, y) = to_px(p);
                    out.push(PointerInput::Move(x, y));
                }
            }

            if self.pointer_down && !i.pointer.primary_down() {
                self.pointer_down = false;
                let (x, y) = to_px(self.last_pos);
                out.push(PointerInput::Release(x, y));
            }
        });
    }
}

pub(crate) fn dispatch_input(listener: fn(AdapterEvent), input: PointerInput) {
    match input {
        PointerInput::Press(x, y) => {
            {
                let mut state = ADAPTER_STATE.lock().unwrap();
                state.pointer_down = true;
                state.capture_armed = true;
                state.captures.clear();
            }

            listener(AdapterEvent::Touch(x, y, AdapterClickPhase::Began));
            ADAPTER_STATE.lock().unwrap().capture_armed = false;
        }

        PointerInput::Move(x, y) => {
            listener(AdapterEvent::Touch(x, y, AdapterClickPhase::Moved));
        }

        PointerInput::Release(x, y) => {
            listener(AdapterEvent::Touch(x, y, AdapterClickPhase::Ended));

            let mut state = ADAPTER_STATE.lock().unwrap();
            state.pointer_down = false;
            state.capture_armed = false;
            state.captures.clear();
        }

        PointerInput::Key(code) => {
            listener(AdapterEvent::Key(code));
        }
    }
}
