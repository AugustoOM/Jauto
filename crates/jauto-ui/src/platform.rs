use jauto_platform::{OpenedAutomaton, PlatformServices, RecoveryDraft, Result, SavedFile};
#[cfg(target_arch = "wasm32")]
fn service() -> Result<jauto_platform::web::WebPlatform> {
    Ok(jauto_platform::web::WebPlatform)
}
#[cfg(not(target_arch = "wasm32"))]
fn service() -> Result<jauto_platform::desktop::DesktopPlatform> {
    if let Some(directory) = std::env::var_os("JAUTO_DATA_DIR") {
        Ok(
            jauto_platform::desktop::DesktopPlatform::with_recovery_directory(
                std::path::PathBuf::from(directory),
            ),
        )
    } else {
        jauto_platform::desktop::DesktopPlatform::new()
    }
}
pub fn load_recovery() -> Result<Option<RecoveryDraft>> {
    service()?.load_recovery_draft()
}
pub fn save_recovery(draft: &RecoveryDraft) -> Result<()> {
    service()?.save_recovery_draft(draft)
}
pub fn clear_recovery() -> Result<()> {
    service()?.clear_recovery_draft()
}
pub async fn open() -> Result<Option<OpenedAutomaton>> {
    jauto_platform::open_automaton(&service()?).await
}
pub async fn save(
    machine: &jauto_core::Automaton,
    name: &str,
    path: Option<&str>,
) -> Result<Option<SavedFile>> {
    jauto_platform::save_automaton(&service()?, machine, name, path).await
}
pub async fn export(bytes: &[u8], name: &str) -> Result<bool> {
    service()?.export_png(bytes, name).await
}

#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Preferences {
    pub language: Option<crate::i18n::Language>,
    pub light: bool,
}

#[cfg(target_arch = "wasm32")]
const PREFERENCES_KEY: &str = "jauto.preferences.v1";

#[cfg(not(target_arch = "wasm32"))]
fn preferences_path() -> Option<std::path::PathBuf> {
    Some(
        service()
            .ok()?
            .recovery_path()
            .with_file_name("preferences-v1.json"),
    )
}

pub fn preferences() -> Preferences {
    #[cfg(target_arch = "wasm32")]
    let stored = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(PREFERENCES_KEY).ok().flatten());
    #[cfg(not(target_arch = "wasm32"))]
    let stored = preferences_path().and_then(|p| std::fs::read_to_string(p).ok());
    stored
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn remember(preferences: Preferences) {
    let Ok(json) = serde_json::to_string(&preferences) else {
        return;
    };
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(PREFERENCES_KEY, &json);
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(path) = preferences_path()
        && let Some(dir) = path.parent()
        && std::fs::create_dir_all(dir).is_ok()
    {
        let _ = std::fs::write(path, json);
    }
}
