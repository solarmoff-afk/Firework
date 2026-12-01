// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

use core::any::Any;
use std::collections::HashMap;

#[cfg(feature = "safety")]
use std::cell::RefCell;

pub type HotReloadFields = HashMap<String, Box<dyn Any>>;
pub type HotReloadMap = HashMap<u128, HotReloadFields>;

#[cfg(not(feature = "safety"))]
static mut HOT_RELOAD_STORAGE: Option<HotReloadMap> = None;

#[cfg(feature = "safety")]
std::thread_local! {
    static HOT_RELOAD_STORAGE: RefCell<Option<HotReloadMap>> = const { RefCell::new(None) };
}

/// Выполняет замыкание с мутабельным доступом к глобальному хранилищу hot reload экранов
#[cfg(not(feature = "safety"))]
pub fn with_storage<R>(f: impl FnOnce(&mut HotReloadMap) -> R) -> R {
    unsafe {
        let map = (*core::ptr::addr_of_mut!(HOT_RELOAD_STORAGE)).get_or_insert_with(HashMap::new);
        f(map)
    }
}

/// Выполняет замыкание с мутабельным доступом к глобальному хранилищу экрагов hot reload
#[cfg(feature = "safety")]
pub fn with_storage<R>(f: impl FnOnce(&mut HotReloadMap) -> R) -> R {
    HOT_RELOAD_STORAGE.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let map = borrow.get_or_insert_with(HashMap::new);
        f(map)
    })
}

/// Сохраняет или перезаписывает значение поля экрана в хранилище
pub fn set_field<T: 'static>(screen_id: u128, field: &str, value: T) {
    with_storage(|screens| {
        let fields = screens.entry(screen_id).or_default();
        fields.insert(field.to_string(), Box::new(value));
    });
}

/// Забирает владение полем экрана. Если после патча тип поля изменился старое значение
/// безопасно отбрасывается и возвращается none
pub fn take_field<T: 'static>(screen_id: u128, field: &str) -> Option<T> {
    with_storage(|screens| {
        let fields = screens.get_mut(&screen_id)?;
        let boxed = fields.remove(field)?;
        match boxed.downcast::<T>() {
            Ok(val) => Some(*val),
            Err(_) => None,
        }
    })
}

/// Проверяет наличие поля в хранилище экрана
pub fn has_field(screen_id: u128, field: &str) -> bool {
    with_storage(|screens| {
        screens
            .get(&screen_id)
            .is_some_and(|fields| fields.contains_key(field))
    })
}

/// Удаляет все сохранённые поля конкретного экрана
pub fn clear_screen(screen_id: u128) {
    with_storage(|screens| {
        screens.remove(&screen_id);
    });
}

/// Полностью очищает хранилище hot reload экранов
pub fn clear_all() {
    with_storage(|screens| {
        screens.clear();
    });
}
