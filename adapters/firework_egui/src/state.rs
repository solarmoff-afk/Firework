// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use crate::render::ripple::ActiveRipple;
use eframe::egui;
use firework_ui::{AdapterEvent, ShaderLanguage};
use std::sync::{Arc, Mutex};

const INITIAL_CAPACITY: usize = 256;

#[derive(Clone)]
pub(crate) struct RenderObject {
    pub alive: bool,
    pub pos: (i32, i32),
    pub size: (i32, i32),
    pub color: (u8, u8, u8, u8),
    pub z_index: i16,
    pub visible: bool,
    pub hit_group: u16,
    pub is_text: bool,
    pub text_segments: Vec<(String, u8)>,
    pub text_align: u8,
    pub text_wrap_width: u32,
    pub corner_radius: (u16, u16, u16, u16),
    pub border_width: u16,
    pub border_color: (u8, u8, u8, u8),
    pub font_size: u16,
    pub clip_to: Option<usize>,
    pub vcanvas: (i32, i32, i32, i32),
    pub vcanvas_ref: Option<usize>,
    pub shadow_offset: (i16, i16),
    pub shadow_blur: u16,
    pub shadow_color: (u8, u8, u8, u8),
    pub ripples: Vec<ActiveRipple>,
    pub galley_dirty: bool,
    pub cached_galley: Option<Arc<egui::Galley>>,
}

impl RenderObject {
    pub fn new_alive(is_text: bool) -> Self {
        Self {
            alive: true,
            pos: (0, 0),
            size: (0, 0),
            color: (255, 255, 255, 255),
            z_index: 0,
            visible: true,
            hit_group: 0,
            is_text,
            text_segments: Vec::new(),
            text_align: 0,
            text_wrap_width: 0,
            corner_radius: (0, 0, 0, 0),
            border_width: 0,
            border_color: (0, 0, 0, 0),
            font_size: 14,
            clip_to: None,
            vcanvas: (0, 0, 0, 0),
            vcanvas_ref: None,
            shadow_offset: (0, 0),
            shadow_blur: 0,
            shadow_color: (0, 0, 0, 0),
            ripples: Vec::new(),
            galley_dirty: is_text,
            cached_galley: None,
        }
    }

    pub fn reset_alive(&mut self, is_text: bool) {
        self.alive = true;
        self.pos = (0, 0);
        self.size = (0, 0);
        self.color = (255, 255, 255, 255);
        self.z_index = 0;
        self.visible = true;
        self.hit_group = 0;
        self.is_text = is_text;
        self.text_segments.clear();
        self.text_align = 0;
        self.text_wrap_width = 0;
        self.corner_radius = (0, 0, 0, 0);
        self.border_width = 0;
        self.border_color = (0, 0, 0, 0);
        self.font_size = 14;
        self.clip_to = None;
        self.vcanvas = (0, 0, 0, 0);
        self.vcanvas_ref = None;
        self.shadow_offset = (0, 0);
        self.shadow_blur = 0;
        self.shadow_color = (0, 0, 0, 0);
        self.ripples.clear();
        self.galley_dirty = is_text;
        self.cached_galley = None;
    }

    pub fn release(&mut self) {
        self.alive = false;
        self.text_segments.clear();
        self.clip_to = None;
        self.vcanvas_ref = None;
        self.ripples.clear();
        self.cached_galley = None;
        self.galley_dirty = false;
    }

    #[inline]
    pub fn invalidate_text_cache(&mut self) {
        self.galley_dirty = true;
        self.cached_galley = None;
    }
}

pub(crate) struct AdapterState {
    pub objects: Vec<RenderObject>,
    pub free_list: Vec<usize>,
    pub listener: Option<fn(AdapterEvent)>,
    pub order_dirty: bool,

    /// Индексы живых объектов, отсортированные стабильно по возрастанию z_index
    pub draw_order: Vec<usize>,
    pub ctx: Option<egui::Context>,
    pub shader_lang: ShaderLanguage,
    pub viewport: (u32, u32),

    // Pointer capture
    pub pointer_down: bool,
    pub capture_armed: bool,
    pub captures: Vec<(u16, usize)>,

    pub background_color: (u8, u8, u8, u8),

    #[cfg(target_os = "android")]
    pub android_app: Option<android_activity::AndroidApp>,
}

impl AdapterState {
    const fn new() -> Self {
        Self {
            objects: Vec::new(),
            free_list: Vec::new(),
            listener: None,
            order_dirty: false,
            draw_order: Vec::new(),
            ctx: None,
            shader_lang: ShaderLanguage::Software,
            viewport: (0, 0),
            pointer_down: false,
            capture_armed: false,
            captures: Vec::new(),
            background_color: (0, 0, 0, 0),

            #[cfg(target_os = "android")]
            android_app: None,
        }
    }

    pub fn alloc_object(&mut self, is_text: bool) -> usize {
        let index = if let Some(idx) = self.free_list.pop() {
            self.objects[idx].reset_alive(is_text);
            idx
        } else {
            if self.objects.capacity() == 0 {
                self.objects.reserve(INITIAL_CAPACITY);
                self.draw_order.reserve(INITIAL_CAPACITY);
            }
            let idx = self.objects.len();
            self.objects.push(RenderObject::new_alive(is_text));
            idx
        };

        self.order_dirty = true;
        index
    }

    pub fn free_object(&mut self, id: usize) {
        if let Some(obj) = self.objects.get_mut(id) {
            if obj.alive {
                obj.release();
                self.free_list.push(id);
                self.order_dirty = true;
            }
        }
        self.captures.retain(|c| c.1 != id);
    }

    pub fn remove_all(&mut self) {
        // Очищает элементы, сохраняя выделенную capacity у Vec
        self.objects.clear();
        self.free_list.clear();
        self.draw_order.clear();
        self.captures.clear();
        self.order_dirty = false;
    }

    pub fn ensure_draw_order(&mut self) {
        if !self.order_dirty {
            return;
        }
        self.draw_order.clear();
        for (i, obj) in self.objects.iter().enumerate() {
            if obj.alive {
                self.draw_order.push(i);
            }
        }

        // Стабильная сортировка: при равном z порядок возрастания индекса сохраняется
        let objects = &self.objects;
        self.draw_order.sort_by_key(|&i| objects[i].z_index);
        self.order_dirty = false;
    }
}

pub(crate) static ADAPTER_STATE: Mutex<AdapterState> = Mutex::new(AdapterState::new());

#[cfg(target_os = "android")]
pub fn set_android_app(app: android_activity::AndroidApp) {
    ADAPTER_STATE.lock().unwrap().android_app = Some(app);
}
