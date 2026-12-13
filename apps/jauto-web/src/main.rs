#[cfg(target_arch = "wasm32")]
fn main() {
    dioxus::launch(jauto_ui::App);
}
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("Build this application with dx build --web --package jauto-web");
}
