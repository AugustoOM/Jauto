#![forbid(unsafe_code)]
mod app;
mod conversion;
#[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
pub mod desktop;
mod editor;
pub mod geometry;
mod gestures;
pub mod i18n;
pub mod icons;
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
    pub language: Signal<i18n::Language>,
    pub message: Signal<Option<String>>,
    pub busy: Signal<bool>,
    pub held_modifier: Signal<String>,
}
pub fn use_editor_signals() -> EditorSignals {
    let document = use_signal(state::DocumentState::default);
    let simulation = use_signal(state::SimulationState::default);
    let preferences = use_hook(platform::preferences);
    let light = use_signal(|| preferences.light);
    let mut language = use_signal(|| preferences.language.unwrap_or_default());
    use_future(move || async move {
        if preferences.language.is_none()
            && let Ok(tag) = document::eval("return navigator.language").await
            && let Some(tag) = tag.as_str()
            && platform::preferences().language.is_none()
        {
            language.set(i18n::Language::from_tag(tag));
        }
    });
    use_effect(move || {
        let code = language.read().code();
        spawn(async move {
            let _ = document::eval(&format!("document.documentElement.lang='{code}'")).await;
        });
    });
    let message = use_signal(|| None);
    let busy = use_signal(|| false);
    let held_modifier = use_signal(String::new);
    use_context_provider(|| EditorSignals {
        document,
        simulation,
        light,
        language,
        message,
        busy,
        held_modifier,
    })
}

impl EditorSignals {
    pub fn set_preferences(mut self, language: i18n::Language, light: bool) {
        self.language.set(language);
        self.light.set(light);
        platform::remember(platform::Preferences {
            language: Some(language),
            light,
        });
    }
    pub fn toggle_theme(self) {
        let light = !*self.light.read();
        let language = *self.language.read();
        self.set_preferences(language, light);
    }
}
