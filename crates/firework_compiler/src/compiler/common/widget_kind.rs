// Часть проекта Firework с открытым исходным кодом.
// Лицензия EPL 2.0, подробнее в файле LICENSE. Copyright (c) 2026 Firework

/// Эта функция нужна чтобы определить явлется ли имя макроса декларативным виджетом
/// firework. Виджеты это строительные блоки пользовательского интерфейса которые
/// разворачиваются в примитивы. Синтаксис виджета это widget_name!(field1: 10);
pub fn is_widget(name: &str) -> bool {
    name == "rect"      ||
    name == "text"      ||
    name == "button"    ||
    name == "app_bar"   ||
    name == "mcard"     ||
    name == "mshadow"   ||
    name == "mbutton"   ||
    name == "mswitch"   ||
    name == "mslider"   ||
    name == "mfab"      ||
    name == "mbadge"    ||
    name == "msegment"  ||
    name == "cbutton"   ||
    name == "cswitch"   ||
    name == "cslider"   ||

    // Функциональные виджеты, они не имеют набора рендер примитивов (скина) и
    // нужны для выполнения логики с синтаксисом DSL виджет
    name == "component" ||
    name == "layout"    ||
    name == "timer"     ||
    name == "surface"
}

/// Эта функция нужна чтобы проверить, имеет ли виджет отображение
pub fn is_ui_widget(name: &str) -> bool {
    name == "rect"
        || name == "text"
        || name == "button"
        || name == "app_bar"
        || name == "component"

        // Material Design
        || name == "mshadow"
        || name == "mcard"
        || name == "mbutton"
        || name == "mswitch"
        || name == "mslider"
        || name == "mfab"
        || name == "mbadge"
        || name == "msegment"

        // Cupertino
        || name == "cbutton"
        || name == "cswitch"
        || name == "cslider"
}

/// Эта функция определяет явлется ли макрос лайаутом, лайаут это контейнер который
/// хранит виджеты и настраивается через функциональный виджет layout!, тело
/// лайаута задаётся в фигурных скобках
///
/// Пример:
/// vstack! {
///    // Код
/// };
pub fn is_layout(name: &str) -> bool {
    name == "vstack"
        || name == "hstack"
        || name == "zstack"
        || name == "helper"
        || name == "foreground"
        || name == "background"
}

/// Является ли это функциональным виджетом
pub fn is_functional_widget(name: &str) -> bool {
    name == "layout" || name == "component"
}

/// Эта структура нужна чтобы упаковать доступные ивенты в трейте Widget для виджета. Это нужно
/// для того, чтобы уменшить количества кода на выхлопе компилятора, что ускоряет компиляцию
/// и улучшает читаемость expand
pub struct SupportWidgetEvents {
    pub on_click: bool,
    pub on_touch: bool,
}

pub fn check_support_widget(name: &str) -> SupportWidgetEvents {
    match name {
        "mbutton" => SupportWidgetEvents {
            on_click: true,
            on_touch: false,
        },

        "mswitch" => SupportWidgetEvents {
            on_click: true,
            on_touch: false,
        },

        "mfab" => SupportWidgetEvents {
            on_click: true,
            on_touch: false,
        },

        "mslider" => SupportWidgetEvents {
            on_click: false,
            on_touch: true,
        },

        "msegment" => SupportWidgetEvents {
            on_click: false,
            on_touch: true,
        },

        // Cupertino
        "cbutton" => SupportWidgetEvents {
            on_click: false,
            on_touch: true,
        },

        "cswitch" => SupportWidgetEvents {
            on_click: false,
            on_touch: true,
        },

        "cslider" => SupportWidgetEvents {
            on_click: false,
            on_touch: true,
        },

        &_ => SupportWidgetEvents {
            on_click: false,
            on_touch: false,
        },
    }
}

pub struct WidgetInfo {
    pub static_prop: String,
    pub dynamic_prop: String,
}

pub fn check_widget_info(name: &str) -> Option<WidgetInfo> {
    match name {
        "msegment" => Some(WidgetInfo {
            static_prop: "button".to_string(),
            dynamic_prop: "buttons".to_string(),
        }),

        &_ => None,
    }
}
