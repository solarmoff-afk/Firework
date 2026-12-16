use firework_ui::{MasterContext, master, ui};

#[master]
fn app(context: MasterContext) {
    println!("{:#?}", context);

    foreground! {
        rect! {
            position: (10, 10),
            size: 100,
        }
    }
}

#[ui]
fn test_screen() {
    master! {
        target: app,
    }

    let mut red = spark!(0u8);

    hstack! {
        hstack! {
            rect! {
                position: (100, 100),
                size: 100,
                color: (red, 0, 0),
            }
        }
    }
}

fn main() {
    firework_ui::run_with_adapter(firework_ui::null_adapter, test_screen);
}
