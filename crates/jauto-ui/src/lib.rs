#![forbid(unsafe_code)]
mod app;
pub mod geometry;
pub mod platform;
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
}
pub fn use_editor_signals() -> EditorSignals {
    let document = use_signal(state::DocumentState::default);
    let simulation = use_signal(state::SimulationState::default);
    let light = use_signal(|| false);
    let message = use_signal(|| None);
    let busy = use_signal(|| false);
    use_context_provider(|| EditorSignals {
        document,
        simulation,
        light,
        message,
        busy,
    })
}
