#![forbid(unsafe_code)]
mod app;
mod conversion;
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub mod desktop;
mod editor;
pub mod geometry;
pub mod platform;
mod simulation;
pub mod state;
pub use app::{Action, App, request};
use dioxus::prelude::*;
#[derive(Clone, Copy)]
pub struct EditorSignals {
    pub document: Signal<state::DocumentState>,
    pub simulation: Signal<state::SimulationState>,
    pub light: Signal<bool>,
    pub message: Signal<Option<String>>,
    pub busy: Signal<bool>,
    pub held_modifier: Signal<String>,
}
pub fn use_editor_signals() -> EditorSignals {
    let document = use_signal(state::DocumentState::default);
    let simulation = use_signal(state::SimulationState::default);
    let light = use_signal(|| false);
    let message = use_signal(|| None);
    let busy = use_signal(|| false);
    let held_modifier = use_signal(String::new);
    use_context_provider(|| EditorSignals {
        document,
        simulation,
        light,
        message,
        busy,
        held_modifier,
    })
}
