use firework_ui::{MasterContext, master, ui};

#[master]
fn app(context: MasterContext) {
    foreground! {
        rect! {
            position: (10, 10),
            size: 100,
        }
    }
}

#[ui]
fn test_screen() {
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

    // TODO: Сделать автоматически
    app(MasterContext {
        layer: firework_ui::MasterLayer::Foreground,
        z: _fwc_z,         // HACK: Использовние скрытой переменной
        event: _fwc_event, // HACK: Использование скрытой переменной
        build: _fwc_build, // HACK: Снова использование скрытой переменной
    });
}

fn main() {
    firework_ui::run_with_adapter(firework_ui::null_adapter, test_screen);
}
