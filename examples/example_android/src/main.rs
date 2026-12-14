fn main() {
    #[cfg(not(target_os = "android"))]
    app::run_desktop();
}
