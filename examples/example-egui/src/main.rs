mod adapter;

use adapter::egui_adapter;
use firework_ui::{BuildContext, Prop, TouchEvent, component, raw, ui};

component! {
    pub struct Button<T> {
        pub color: Prop<(u8, u8, u8)>,
        pub hello: T,
    }

    impl<T: Default> Button<T> {
        pub fn new() -> Self {
            Self {
                color: None,
                hello: T::default(),
            }
        }

        pub fn flash(&mut self, context: BuildContext) {
            rect! {
                position: (0, 0),
                size: 100,
                color: self.color.unwrap_or((255, 255, 255)),
                rounded: 16,
                on_click: || { println!("Hello") },
            }
        }
    }
}

#[ui]
fn test_screen() {
    let mut x = spark!(10);
    let mut red = spark!(0u8);

    let mut button_position = spark!((10, 10));
    let mut button2_position = spark!((150, 10));

    surface! {
        color: (255, 255, 255),
    }

    rect! {
        position: button_position,
        size: 100,
        color: (0, 255, 0),
        rounded: 16,

        on_touch: |e: TouchEvent| {
            if e.is_began() {
                firework_ui::adapter_command(firework_ui::AdapterCommand::Ripple(
                    0,
                    firework_ui::RippleParams {
                        center: Some((e.x as i32, e.y as i32)),
                        color: (255, 255, 255, 130),
                        ..Default::default()
                    },
                ));
            }

            if e.is_moved() {
                button_position.0 = (e.x as i32) - 50;
                button_position.1 = (e.y as i32) - 50;
            }
        },

        on_click: || {
            x += 25;
        },
    }

    rect! {
        position: button2_position,
        size: 100,
        color: (255, 0, 0),
        rounded: 16,

        on_touch: |e: TouchEvent| {
            if e.is_moved() {
                button2_position.0 = (e.x as i32) - 50;
                button2_position.1 = (e.y as i32) - 50;
            }
        },

        on_click: || {
            x -= 25;
        },
    }

    component! {
        target: Button,
        T: i32,
        position: (290, 10),
        size: 100,
        color: (red, 0, 255),
        on_click: || {
            timer! {
                target: red,
                output: raw!(red + 25),
                delay: 3000,
            }

            println!("Component click");
        }
    }

    mcard! {
        position: (100, 330),
        size: (220, 120),
        rounded: 16,
        elevation: 8,
    }

    let mut button_step = spark!(0i32);
    let mut button_long = spark!(false);
    button_long = (button_step % 2) == 1;

    button! {
        position: (100, 480),
        width: 220,
        padding: (16, 12),
        color: (66, 133, 244),
        text_color: (255, 255, 255),
        rounded: 12,
        text_align: 0,

        text: if button_long {
            "Длинный текст кнопки, который переносится на несколько строк"
        } else {
            "Нажми меня"
        },

        on_click: || {
            button_step += 1;
        },
    }

    text! {
        text: "Firework",
        position: (x, 200),
        wrap_width: 200,
        color: (255, 165, 0),
        font_size: 72,
        on_click: || {
            println!("Hello world");
        }
    }
}

fn main() {
    firework_ui::run_with_adapter(egui_adapter, test_screen);
}

/*
// use firework_devtools::visual_dt::{init_visual_devtool, visual_devtool_adapter};

// Включение визуального инспектора
fn main() {
    init_visual_devtool(egui_adapter);
    firework_ui::run_with_adapter(visual_devtool_adapter, test_screen);
}
*/
