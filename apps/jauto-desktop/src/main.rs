#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    dioxus::LaunchBuilder::desktop()
        .with_cfg(
            dioxus::desktop::Config::new()
                .with_window(
                    dioxus::desktop::WindowBuilder::new()
                        .with_title("Jauto — Automata Studio")
                        .with_inner_size(dioxus::desktop::LogicalSize::new(1280.0, 900.0)),
                )
                .with_menu(jauto_ui::desktop::menu().expect("Could not create Jauto menus")),
        )
        .launch(jauto_ui::App);
}
#[cfg(target_arch = "wasm32")]
fn main() {}
