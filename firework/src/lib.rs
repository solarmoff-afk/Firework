// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

pub mod easing;
pub mod hot_reload;
pub mod layout;
pub mod null_adapter;
pub mod runtime;
pub mod std_widgets;

mod runtime_errors;

#[cfg(feature = "safety")]
use std::cell::RefCell;

pub use firework_adapter::{
    AdapterClickPhase, AdapterCommand, AdapterEvent, AdapterResult, RippleParams, ShaderLanguage,
};
pub use firework_macro::{component, effect, master, shared, ui};

pub use null_adapter::{null_adapter, test_null_adapter};
pub use runtime::dyn_list::{DynList, ListEntry};
pub use runtime_errors::RENDER_ADAPTER_MISSING_ERROR;

pub use std_widgets::DefaultRectSkin;
pub use std_widgets::button::DefaultButtonSkin;
pub use std_widgets::material::badge::MaterialBadge;
pub use std_widgets::material::button::MaterialButton;
pub use std_widgets::material::card::MaterialCard;
pub use std_widgets::material::fab::MaterialFab;
pub use std_widgets::material::shadow::MaterialShadow;
pub use std_widgets::material::slider::MaterialSlider;
pub use std_widgets::material::switch::MaterialSwitch;

pub use std_widgets::material::segment::MaterialSegment;
#[cfg(not(feature = "no-alloc"))]
pub use std_widgets::material::segment::MaterialSegmentDynamic;

// Cupertino
pub use std_widgets::cupertino::button::CupertinoButton;
pub use std_widgets::cupertino::slider::CupertinoSlider;
pub use std_widgets::cupertino::switch::CupertinoSwitch;

pub use std_widgets::surface::DefaultSkinSurface;
pub use std_widgets::text::DefaultTextSkin;
pub use std_widgets::timer::Timer;

use core::cell::Cell;

#[macro_export]
macro_rules! raw {
    ($($tt:tt)*) => {
        $($tt)*
    };
}

#[macro_export]
macro_rules! _fwrt_terminator {
    () => {};
}

pub const TOUCH_HIT_GROUP: u16 = u16::MAX;

/// Type for component props
pub type Prop<T> = Option<T>;

#[derive(Debug, Clone)]
pub struct ComponentData {
    // Трейт Widget требует &self вместо &mut self для метода position
    pub position: Cell<(i32, i32)>,

    // Заполяется методом __set_size компонента
    pub size: (i32, i32),

    pub substrate: usize,
}

impl ComponentData {
    pub fn new() -> Self {
        // Подложка (substrate) это специальный прямоугольник по размерам компонента который
        // нужен чтобы ловить клики и подгонять VCanvas компонента
        let substrate = match adapter_command(AdapterCommand::NewRect { layout: 1 }) {
            AdapterResult::Handle(handle) => Some(handle),
            _ => None,
        };

        if let Some(sub) = substrate {
            adapter_command(AdapterCommand::SetColor(sub, (255, 255, 255, 0)));
        }

        Self {
            position: Cell::new((0, 0)),
            size: (0, 0),
            substrate: substrate.unwrap_or(0),
        }
    }

    pub fn position(&self) -> (i32, i32) {
        self.position.get()
    }

    pub fn set_position(&self, position: (i32, i32)) {
        self.position.set(position);
        adapter_command(AdapterCommand::SetPosition(self.substrate, position));
    }

    pub fn set_size(&self, size: (i32, i32)) {
        adapter_command(AdapterCommand::SetSize(self.substrate, size));
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BuildContext {
    pub depth: u16,
    pub cycle: LifeCycle,
}

impl Default for BuildContext {
    fn default() -> Self {
        Self::new()
    }
}

impl BuildContext {
    pub fn new() -> Self {
        Self {
            depth: 0,
            cycle: LifeCycle::Zero,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MasterContext {
    pub layer: MasterLayer,
    pub z: i16,
    pub event: LifeCycle,
    pub build: bool,
}

impl Default for MasterContext {
    fn default() -> Self {
        Self::new()
    }
}

impl MasterContext {
    pub fn new() -> Self {
        Self {
            layer: MasterLayer::Zero,
            z: 0,
            event: LifeCycle::Zero,
            build: false,
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MasterLayer {
    Background,
    Foreground,
    Zero,
}

/// A simpler implementation of the matches macro separate from STD for use in
/// generated code
#[macro_export]
macro_rules! tiny_matches {
    ($expression:expr, $($pattern:pat_param)|+ $(if $guard:expr)?) => {
        match $expression {
            $($pattern)|+ $(if $guard)? => true,
            _ => false
        }
    };
}

#[derive(Debug, Clone, Copy)]
pub enum CurrentEvent {
    None,
    Touch {
        x: u32,
        y: u32,
        hit_object_id: Option<usize>,
        phase: AdapterClickPhase,
    },

    Timeout {
        timer_id: usize,
        depth: u16,
    },

    Viewport {
        width: u32,
        height: u32,
    },

    Slide {
        slider_id: usize,
        value: i32,
    },

    GroupClick {
        group_id: usize,
        index: usize,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct TouchEvent {
    pub x: u32,
    pub y: u32,
    pub phase: AdapterClickPhase,
}

impl TouchEvent {
    pub fn is_began(&self) -> bool {
        matches!(self.phase, AdapterClickPhase::Began)
    }

    pub fn is_ended(&self) -> bool {
        matches!(self.phase, AdapterClickPhase::Ended)
    }

    pub fn is_moved(&self) -> bool {
        matches!(self.phase, AdapterClickPhase::Moved)
    }

    pub fn is_cancelled(&self) -> bool {
        matches!(self.phase, AdapterClickPhase::Cancelled)
    }
}

#[cfg(not(feature = "safety"))]
static mut CURRENT_EVENT: CurrentEvent = CurrentEvent::None;

#[cfg(feature = "safety")]
std::thread_local! {
    static CURRENT_EVENT: RefCell<CurrentEvent> = const { RefCell::new(CurrentEvent::None) };
}

/// Установить текущее событие
#[cfg(not(feature = "safety"))]
pub fn set_current_event(event: CurrentEvent) {
    unsafe {
        CURRENT_EVENT = event;
    }
}

#[cfg(feature = "safety")]
pub fn set_current_event(event: CurrentEvent) {
    CURRENT_EVENT.with(|e| *e.borrow_mut() = event);
}

/// Получить текущее событие (заменить на None)
#[cfg(not(feature = "safety"))]
pub fn take_current_event() -> CurrentEvent {
    unsafe { CURRENT_EVENT }
}

#[cfg(feature = "safety")]
pub fn take_current_event() -> CurrentEvent {
    CURRENT_EVENT.with(|e| *e.borrow())
}

/// Current Flash pass context of the screen or component
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LifeCycle {
    Zero,
    Event,
    Build,
    Navigate,
    Reactive,
}

// Текущий тик (вызывается каждый кадр)
#[cfg(not(feature = "safety"))]
static mut CURRENT_TICK: Option<fn(u32)> = None;

#[cfg(feature = "safety")]
std::thread_local! {
    static CURRENT_TICK: RefCell<Option<fn(u32)>> = const { RefCell::new(None) };
}

#[cfg(not(feature = "safety"))]
pub fn get_tick_fn() -> fn(u32) {
    unsafe { CURRENT_TICK.unwrap_or(|_| {}) }
}

#[cfg(feature = "safety")]
pub fn get_tick_fn() -> fn(u32) {
    CURRENT_TICK.with(|t| t.borrow().unwrap_or(|_| {}))
}

#[cfg(not(feature = "safety"))]
pub fn set_tick_fn(f: fn(u32)) {
    unsafe {
        CURRENT_TICK = Some(f);
    }
}

#[cfg(feature = "safety")]
pub fn set_tick_fn(f: fn(u32)) {
    CURRENT_TICK.with(|t| *t.borrow_mut() = Some(f));
}

#[cfg(not(feature = "safety"))]
// Хранилище текущего фокуса (активного слайда) для ивентов
static mut CURRENT_FOCUS: Option<fn()> = None;

#[cfg(not(feature = "safety"))]
static mut CURRENT_ADAPTER: Option<fn(AdapterCommand) -> AdapterResult> = None;

#[cfg(not(feature = "safety"))]
// Айди текущего фокуса для сравнения
static mut CURRENT_FOCUS_ID: Option<u128> = None;

#[cfg(feature = "safety")]
std::thread_local! {
    static CURRENT_FOCUS: RefCell<Option<fn()>> = const { RefCell::new(None) };
    static CURRENT_ADAPTER: RefCell<Option<fn(AdapterCommand) -> AdapterResult>> = const { RefCell::new(None) };
    static CURRENT_FOCUS_ID: RefCell<Option<u128>> = const { RefCell::new(None) };
}

/// Возвращает указатель на текущий активный слайд. Используется макросом для
/// определения явлется ли лайфцикл Build
#[cfg(not(feature = "safety"))]
pub fn get_focus() -> fn() {
    unsafe { CURRENT_FOCUS.unwrap_or(|| {}) }
}

#[cfg(feature = "safety")]
pub fn get_focus() -> fn() {
    CURRENT_FOCUS.with(|f| f.borrow().unwrap_or(|| {}))
}

/// Устанавливает текущий слайд в глобальный фокус
#[cfg(not(feature = "safety"))]
pub fn set_focus(f: fn()) {
    unsafe {
        CURRENT_FOCUS = Some(f);
    }
}

#[cfg(not(feature = "safety"))]
pub fn set_adapter(f: fn(AdapterCommand) -> AdapterResult) {
    unsafe {
        CURRENT_ADAPTER = Some(f);
    }
}

#[cfg(feature = "safety")]
pub fn set_adapter(f: fn(AdapterCommand) -> AdapterResult) {
    CURRENT_ADAPTER.with(|a| *a.borrow_mut() = Some(f));
}

#[cfg(feature = "safety")]
pub fn get_adapter() -> fn(AdapterCommand) -> AdapterResult {
    CURRENT_ADAPTER.with(|a| a.borrow().expect(RENDER_ADAPTER_MISSING_ERROR))
}

#[cfg(not(feature = "safety"))]
pub fn get_adapter() -> fn(AdapterCommand) -> AdapterResult {
    unsafe { CURRENT_ADAPTER.expect(RENDER_ADAPTER_MISSING_ERROR) }
}

#[cfg(feature = "safety")]
pub fn set_focus(f: fn()) {
    CURRENT_FOCUS.with(|cell| *cell.borrow_mut() = Some(f));
}

#[cfg(not(feature = "safety"))]
pub fn get_focus_id() -> u128 {
    unsafe { CURRENT_FOCUS_ID.unwrap_or(0) }
}

#[cfg(feature = "safety")]
pub fn get_focus_id() -> u128 {
    CURRENT_FOCUS_ID.with(|id| id.borrow().unwrap_or(0))
}

#[cfg(not(feature = "safety"))]
pub fn set_focus_id(id: u128) {
    unsafe {
        CURRENT_FOCUS_ID = Some(id);
    }
}

#[cfg(feature = "safety")]
pub fn set_focus_id(id: u128) {
    CURRENT_FOCUS_ID.with(|i| *i.borrow_mut() = Some(id));
}

pub fn adapter_command(command: AdapterCommand) -> AdapterResult {
    get_adapter()(command)
}

fn default_adapter(_command: AdapterCommand) -> AdapterResult {
    {}

    AdapterResult::Void
}

pub fn run(root_slide: fn()) {
    set_adapter(default_adapter);
    root_slide();

    after_first_flash();
}

pub fn run_with_adapter(adapter: fn(AdapterCommand) -> AdapterResult, root_slide: fn()) {
    set_adapter(adapter);
    root_slide();

    after_first_flash();
}

pub fn after_first_flash() {
    adapter_command(AdapterCommand::RunLoop {
        title: "Test",
        width: 720,
        height: 1280,
        listener: |event| match event {
            AdapterEvent::Touch(x, y, phase) => {
                handle_touch_event(x, y, phase, TOUCH_HIT_GROUP);
            }

            AdapterEvent::Tick(delta) => {
                adapter_command(AdapterCommand::Render);
                get_tick_fn()(delta);
            }

            AdapterEvent::Viewport(width, height) => {
                dispatch_event(CurrentEvent::Viewport { width, height });
            }

            _ => {}
        },
    });
}

pub fn handle_touch_event(x: u32, y: u32, phase: AdapterClickPhase, hit_group: u16) {
    let hit_result = adapter_command(AdapterCommand::ResolveHit(
        hit_group,
        (x as i32, y as i32, 1, 1),
    ));

    let hit_object_id = match hit_result {
        AdapterResult::Handle(id) => Some(id),
        _ => None,
    };

    dispatch_event(CurrentEvent::Touch {
        x,
        y,
        hit_object_id,
        phase,
    });
}

pub fn dispatch_event(event: CurrentEvent) {
    set_current_event(event);
    get_focus()();
    set_current_event(CurrentEvent::None);
}

pub trait IntoSise {
    fn into_size(self) -> (i32, i32);
}

impl IntoSise for i32 {
    fn into_size(self) -> (i32, i32) {
        (self, self)
    }
}

impl IntoSise for (i32, i32) {
    fn into_size(self) -> (i32, i32) {
        self
    }
}

/// Позволяет передавать радиус скругления либо одним числом (одинаковый для всех углов),
/// либо кортежем из четырёх значений
pub trait IntoCornerRadius {
    fn into_corner_radius(self) -> (u16, u16, u16, u16);
}

impl IntoCornerRadius for i32 {
    fn into_corner_radius(self) -> (u16, u16, u16, u16) {
        let r = self.max(0) as u16;
        (r, r, r, r)
    }
}

impl IntoCornerRadius for u16 {
    fn into_corner_radius(self) -> (u16, u16, u16, u16) {
        (self, self, self, self)
    }
}

impl IntoCornerRadius for (i32, i32, i32, i32) {
    fn into_corner_radius(self) -> (u16, u16, u16, u16) {
        (
            self.0.max(0) as u16,
            self.1.max(0) as u16,
            self.2.max(0) as u16,
            self.3.max(0) as u16,
        )
    }
}

impl IntoCornerRadius for (u16, u16, u16, u16) {
    fn into_corner_radius(self) -> (u16, u16, u16, u16) {
        self
    }
}

/// Для хот релоада, так как для хот патчинга через subsecond нельзя случайно генерировать его
pub const fn const_screen_id(module: &str, fn_name: &str) -> u128 {
    const OFFSET_BASIS: u128 = 0x6c62272e07bb0142_62b821756295c58d;
    const PRIME: u128 = 0x0000000001000000_000000000000013b;

    const fn mix(mut hash: u128, bytes: &[u8], prime: u128) -> u128 {
        let mut i = 0;
        while i < bytes.len() {
            hash ^= bytes[i] as u128;
            hash = hash.wrapping_mul(prime);
            i += 1;
        }
        hash
    }

    let hash = mix(OFFSET_BASIS, module.as_bytes(), PRIME);
    let hash = mix(hash, b"::", PRIME);
    let hash = mix(hash, fn_name.as_bytes(), PRIME);

    if hash == 0 { 1 } else { hash }
}
