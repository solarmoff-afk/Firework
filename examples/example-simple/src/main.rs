use firework_ui::ui;

#[ui]
fn test_screen() {
    msegment! {
        button: "Hello",
        button: "Hello 2",
        button: "Hello 3",
    }
}

fn main() {
    firework_ui::run_with_adapter(firework_ui::null_adapter, test_screen);
}
