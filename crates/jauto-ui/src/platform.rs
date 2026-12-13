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
