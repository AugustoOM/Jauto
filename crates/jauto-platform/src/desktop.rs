use crate::*;
use rfd::{AsyncFileDialog, AsyncMessageDialog, MessageButtons, MessageDialogResult, MessageLevel};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

/// Injectable picker boundary; disk operations below always use the real filesystem.
pub trait NativeDialogs {
    fn pick_jff(&self) -> impl Future<Output = Option<PathBuf>>;
    fn save_path(&self, name: &str, extension: &str) -> impl Future<Output = Option<PathBuf>>;
    fn confirm(&self, message: &str) -> impl Future<Output = bool>;
    fn error(&self, message: &str) -> impl Future<Output = ()>;
}
#[derive(Debug, Clone, Copy, Default)]
pub struct RfdDialogs;
impl NativeDialogs for RfdDialogs {
    async fn pick_jff(&self) -> Option<PathBuf> {
        AsyncFileDialog::new()
            .add_filter("JFLAP Files", &["jff"])
            .pick_file()
            .await
            .map(|f| f.path().to_owned())
    }
    async fn save_path(&self, name: &str, extension: &str) -> Option<PathBuf> {
        AsyncFileDialog::new()
            .add_filter(
                if extension == "png" {
                    "PNG Image"
                } else {
                    "JFLAP Files"
                },
                &[extension],
            )
            .set_file_name(name)
            .save_file()
            .await
            .map(|f| f.path().to_owned())
    }
    async fn confirm(&self, message: &str) -> bool {
        AsyncMessageDialog::new()
            .set_title("Jauto")
            .set_description(message)
            .set_level(MessageLevel::Warning)
            .set_buttons(MessageButtons::YesNo)
            .show()
            .await
            == MessageDialogResult::Yes
    }
    async fn error(&self, message: &str) {
        AsyncMessageDialog::new()
            .set_title("Jauto")
            .set_description(message)
            .set_level(MessageLevel::Error)
            .set_buttons(MessageButtons::Ok)
            .show()
            .await;
    }
}
#[derive(Debug, Clone)]
pub struct DesktopPlatform<D = RfdDialogs> {
    dialogs: D,
    recovery_directory: PathBuf,
}
impl DesktopPlatform {
    pub fn new() -> Result<Self> {
        let dirs = directories::ProjectDirs::from("org", "Jauto", "Jauto").ok_or_else(|| {
            PlatformError::new(
                PlatformErrorKind::Unavailable,
                "Application data directory is unavailable",
            )
        })?;
        Ok(Self::with_dialogs(RfdDialogs, dirs.data_local_dir()))
    }
    pub fn with_recovery_directory(directory: impl Into<PathBuf>) -> Self {
        Self::with_dialogs(RfdDialogs, directory)
    }
}
impl<D> DesktopPlatform<D> {
    pub fn with_dialogs(dialogs: D, recovery_directory: impl Into<PathBuf>) -> Self {
        Self {
            dialogs,
            recovery_directory: recovery_directory.into(),
        }
    }
    pub fn recovery_path(&self) -> PathBuf {
        self.recovery_directory.join("recovery-draft-v1.json")
    }
}
fn io_error(operation: &str, path: &Path, error: std::io::Error) -> PlatformError {
    PlatformError::new(
        PlatformErrorKind::Io,
        format!("Could not {operation} \"{}\": {error}", path.display()),
    )
}
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "untitled.jff".into())
}
impl<D: NativeDialogs> PlatformServices for DesktopPlatform<D> {
    async fn open_jff(&self) -> Result<Option<OpenedFile>> {
        let Some(path) = self.dialogs.pick_jff().await else {
            return Ok(None);
        };
        let content = fs::read_to_string(&path).map_err(|e| io_error("read", &path, e))?;
        check_import(&content)?;
        Ok(Some(OpenedFile {
            name: file_name(&path),
            content,
            path: Some(path.to_string_lossy().into_owned()),
        }))
    }
    async fn save_jff(
        &self,
        default_name: &str,
        content: &str,
        current_path: Option<&str>,
    ) -> Result<Option<SavedFile>> {
        let path = if let Some(path) = current_path {
            PathBuf::from(path)
        } else {
            let Some(path) = self
                .dialogs
                .save_path(&suggested_name(default_name, "jff"), "jff")
                .await
            else {
                return Ok(None);
            };
            path
        };
        fs::write(&path, content).map_err(|e| io_error("write", &path, e))?;
        Ok(Some(SavedFile {
            name: file_name(&path),
            path: Some(path.to_string_lossy().into_owned()),
        }))
    }
    async fn export_png(&self, bytes: &[u8], default_name: &str) -> Result<bool> {
        let Some(path) = self
            .dialogs
            .save_path(&suggested_name(default_name, "png"), "png")
            .await
        else {
            return Ok(false);
        };
        fs::write(&path, bytes).map_err(|e| io_error("write", &path, e))?;
        Ok(true)
    }
    async fn confirm_dialog(&self, message: &str) -> Result<bool> {
        Ok(self.dialogs.confirm(message).await)
    }
    async fn show_error_dialog(&self, message: &str) -> Result<()> {
        self.dialogs.error(message).await;
        Ok(())
    }
    fn save_recovery_draft(&self, draft: &RecoveryDraft) -> Result<()> {
        // Encode first, then replace the previous complete checkpoint in one rename.
        let json = encode_draft(draft)?;
        fs::create_dir_all(&self.recovery_directory)
            .map_err(|e| io_error("create recovery directory", &self.recovery_directory, e))?;
        let path = self.recovery_path();
        let mut temp = tempfile::Builder::new()
            .prefix(".recovery-")
            .tempfile_in(&self.recovery_directory)
            .map_err(|e| io_error("create recovery checkpoint", &path, e))?;
        temp.write_all(json.as_bytes())
            .and_then(|()| temp.as_file().sync_all())
            .map_err(|e| io_error("write recovery checkpoint", &path, e))?;
        temp.persist(&path)
            .map_err(|e| io_error("replace recovery checkpoint", &path, e.error))?;
        Ok(())
    }
    fn load_recovery_draft(&self) -> Result<Option<RecoveryDraft>> {
        let path = self.recovery_path();
        match fs::read_to_string(&path) {
            Ok(raw) => decode_draft(&raw).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(io_error("read recovery checkpoint", &path, e)),
        }
    }
    fn clear_recovery_draft(&self) -> Result<()> {
        let path = self.recovery_path();
        match fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(io_error("remove recovery checkpoint", &path, e)),
        }
    }
}
