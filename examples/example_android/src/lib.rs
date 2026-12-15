use firework_egui::egui_adapter;
use firework_ui::ui;

#[cfg(target_os = "android")]
use android_activity::AndroidApp;

const COL_X: i32 = 40;
const COL_W: i32 = 220;

#[ui]
fn test_screen() {
    surface! {
        color: (255, 255, 255),
    }

    // 4 Material-кнопки в ровную колонку
    mbutton! {
        position: (COL_X, 48),
        width: COL_W,
        text: "Filled",
    }

    mbutton! {
        position: (COL_X, 104),
        width: COL_W,
        elevated: true,
        text: "Elevated",
    }

    mbutton! {
        position: (COL_X, 160),
        width: COL_W,
        outline: true,
        text: "Outlined",
    }

    mbutton! {
        position: (COL_X, 216),
        width: COL_W,
        background: false,
        text: "Text",
    }

    // Свитч
    let mut switch_enabled = spark!(false);

    mswitch! {
        position: (COL_X, 280),
        value: switch_enabled,
        on_click: || {
            switch_enabled = !switch_enabled;
        },
    }

    // Слайдер + текст значения
    let mut slider_value = spark!(40i32);

    mslider! {
        position: (COL_X, 336),
        width: COL_W,
        minimum: 0,
        maximum: 100,
        value: slider_value,
        steps: None,
        on_slide: |progress| {
            slider_value = progress;
        },
    }

    text! {
        text: format!("Slider: {}", slider_value),
        position: (COL_X, 388),
        color: (40, 40, 40),
        font_size: 18,
    }

    // Выбор валюты
    let mut currency_index = spark!(0usize);
    let mut currency_label = spark!(String::new());

    msegment! {
        position: (COL_X, 428),
        width: COL_W,
        button: "$",
        button: "€",
        button: "£",
        button: "¥",
        selected: currency_index,
        on_group_click: |index| {
            currency_index = index;
        },
    }

    currency_label = match currency_index {
        1 => "USD ($)".to_string(),
        2 => "EUR (€)".to_string(),
        3 => "GBP (£)".to_string(),
        4 => "JPY (¥)".to_string(),
        _ => "Unknown".to_string(),
    };

    text! {
        text: format!("Currency: {}", currency_label),
        position: (COL_X, 480),
        color: (40, 40, 40),
        font_size: 18,
    }

    // FAB
    mfab! {
        position: (COL_X, 528),
        text: "+",
    }
}

pub fn run_desktop() {
    firework_ui::run_with_adapter(egui_adapter, test_screen);
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: AndroidApp) {
    firework_egui::set_android_app(app);
    firework_ui::run_with_adapter(egui_adapter, test_screen);
}
