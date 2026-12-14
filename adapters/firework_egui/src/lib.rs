// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

#![allow(unexpected_cfgs)]

mod app;
mod commands;
mod hit_test;
mod input;
mod render;
mod state;

pub use commands::egui_adapter;

#[cfg(target_os = "android")]
pub use state::set_android_app;
