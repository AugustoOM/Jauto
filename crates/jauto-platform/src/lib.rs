#![forbid(unsafe_code)]
//! Host services independent of UI frameworks and IPC runtimes.
use jauto_core::Automaton;
use jauto_jff::{JffDocument, JffValidationWarning};
use serde::{Deserialize, Serialize};
use std::future::Future;

#[cfg(not(target_arch = "wasm32"))]
pub mod desktop;
#[cfg(target_arch = "wasm32")]
pub mod web;

pub const RECOVERY_KEY: &str = "jauto:recovery-draft:v1";
pub const MAX_IMPORT_UNITS: usize = 5_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlatformErrorKind {
    Io,
    Parse,
    Serialize,
    Storage,
    Browser,
    Unavailable,
    InvalidData,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformError {
    pub kind: PlatformErrorKind,
    pub message: String,
}
impl PlatformError {
    pub fn new(kind: PlatformErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}
impl std::fmt::Display for PlatformError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for PlatformError {}
pub type Result<T> = std::result::Result<T, PlatformError>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenedFile {
    pub name: String,
    pub content: String,
    pub path: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFile {
    pub name: String,
    pub path: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryDraft {
    pub automaton: Automaton,
    #[serde(default)]
    pub file_name: Option<String>,
    #[serde(default)]
    pub file_path: Option<String>,
}

/// Futures need not be Send: browser DOM handles stay on their owning thread.
pub trait PlatformServices {
    fn open_jff(&self) -> impl Future<Output = Result<Option<OpenedFile>>>;
    /// `None` means Save As; an existing path requests Save without another picker.
    fn save_jff(
        &self,
        default_name: &str,
        content: &str,
        current_path: Option<&str>,
    ) -> impl Future<Output = Result<Option<SavedFile>>>;
    fn export_png(&self, bytes: &[u8], default_name: &str) -> impl Future<Output = Result<bool>>;
    fn confirm_dialog(&self, message: &str) -> impl Future<Output = Result<bool>>;
    fn show_error_dialog(&self, message: &str) -> impl Future<Output = Result<()>>;
    fn save_recovery_draft(&self, draft: &RecoveryDraft) -> Result<()>;
    fn load_recovery_draft(&self) -> Result<Option<RecoveryDraft>>;
    fn clear_recovery_draft(&self) -> Result<()>;
}

#[derive(Debug, Clone, Serialize)]
pub struct OpenedAutomaton {
    pub automaton: Automaton,
    pub file_name: String,
    pub file_path: Option<String>,
    pub warnings: Vec<JffValidationWarning>,
}
#[derive(Debug, Clone, Serialize)]
pub struct OpenedDocument {
    pub document: JffDocument,
    pub file_name: String,
    pub file_path: Option<String>,
}
pub async fn open_automaton(service: &impl PlatformServices) -> Result<Option<OpenedAutomaton>> {
    let Some(file) = service.open_jff().await? else {
        return Ok(None);
    };
    let parsed = jauto_jff::parse_jff(&file.content).map_err(|e| {
        PlatformError::new(
            PlatformErrorKind::Parse,
            format!("Failed to parse file \"{}\": {e}", file.name),
        )
    })?;
    Ok(Some(OpenedAutomaton {
        automaton: parsed.automaton,
        file_name: file.name,
        file_path: file.path,
        warnings: parsed.warnings,
    }))
}
pub async fn open_document(service: &impl PlatformServices) -> Result<Option<OpenedDocument>> {
    let Some(file) = service.open_jff().await? else {
        return Ok(None);
    };
    let document = jauto_jff::parse_jff_document(&file.content).map_err(|e| {
        PlatformError::new(
            PlatformErrorKind::Parse,
            format!("Failed to parse file \"{}\": {e}", file.name),
        )
    })?;
    Ok(Some(OpenedDocument {
        document,
        file_name: file.name,
        file_path: file.path,
    }))
}
pub async fn save_automaton(
    service: &impl PlatformServices,
    automaton: &Automaton,
    name: &str,
    path: Option<&str>,
) -> Result<Option<SavedFile>> {
    let xml = jauto_jff::serialize_jff(automaton)
        .map_err(|e| PlatformError::new(PlatformErrorKind::Serialize, e.to_string()))?;
    service.save_jff(name, &xml, path).await
}
pub async fn save_document(
    service: &impl PlatformServices,
    document: &JffDocument,
    name: &str,
    path: Option<&str>,
) -> Result<Option<SavedFile>> {
    let xml = jauto_jff::serialize_jff_document(document)
        .map_err(|e| PlatformError::new(PlatformErrorKind::Serialize, e.to_string()))?;
    service.save_jff(name, &xml, path).await
}
pub(crate) fn check_import(content: &str) -> Result<()> {
    if content.encode_utf16().count() > MAX_IMPORT_UNITS {
        return Err(PlatformError::new(
            PlatformErrorKind::InvalidData,
            "Document exceeds the 5 MB import limit",
        ));
    }
    Ok(())
}
pub(crate) fn suggested_name(name: &str, extension: &str) -> String {
    let base = name
        .rsplit(['/', '\\'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("untitled");
    if base
        .to_ascii_lowercase()
        .ends_with(&format!(".{extension}"))
    {
        base.into()
    } else {
        format!("{base}.{extension}")
    }
}
pub(crate) fn encode_draft(draft: &RecoveryDraft) -> Result<String> {
    serde_json::to_string(draft).map_err(|e| {
        PlatformError::new(
            PlatformErrorKind::Storage,
            format!("Could not encode recovery draft: {e}"),
        )
    })
}
pub(crate) fn decode_draft(raw: &str) -> Result<RecoveryDraft> {
    serde_json::from_str(raw).map_err(|e| {
        PlatformError::new(
            PlatformErrorKind::Storage,
            format!("Invalid recovery draft: {e}"),
        )
    })
}
