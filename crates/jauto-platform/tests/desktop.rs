#![cfg(not(target_arch = "wasm32"))]
use jauto_core::{AutomatonKind, create_empty_automaton};
use jauto_platform::{desktop::*, *};
use std::{cell::RefCell, collections::VecDeque, fs, path::PathBuf, rc::Rc};

#[derive(Default)]
struct Dialogs {
    open: RefCell<VecDeque<Option<PathBuf>>>,
    save: RefCell<VecDeque<Option<PathBuf>>>,
    calls: Rc<RefCell<Vec<String>>>,
}
impl NativeDialogs for Dialogs {
    async fn pick_jff(&self) -> Option<PathBuf> {
        self.calls.borrow_mut().push("open".into());
        self.open.borrow_mut().pop_front().flatten()
    }
    async fn save_path(&self, name: &str, extension: &str) -> Option<PathBuf> {
        self.calls
            .borrow_mut()
            .push(format!("save:{name}:{extension}"));
        self.save.borrow_mut().pop_front().flatten()
    }
    async fn confirm(&self, message: &str) -> bool {
        self.calls.borrow_mut().push(message.into());
        false
    }
    async fn error(&self, message: &str) {
        self.calls.borrow_mut().push(message.into());
    }
}
fn draft() -> RecoveryDraft {
    RecoveryDraft {
        automaton: create_empty_automaton(AutomatonKind::Fa),
        file_name: Some("máquina 😀.jff".into()),
        file_path: None,
    }
}
#[test]
fn canceled_open_parse_failure_and_disk_failure_remain_distinct() {
    pollster::block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("bad.jff");
        fs::write(&bad, "<bad>").unwrap();
        let dialogs = Dialogs::default();
        dialogs
            .open
            .borrow_mut()
            .extend([None, Some(bad), Some(dir.path().join("missing.jff"))]);
        let service = DesktopPlatform::with_dialogs(dialogs, dir.path());
        assert!(open_automaton(&service).await.unwrap().is_none());
        let error = open_automaton(&service).await.unwrap_err();
        assert_eq!(error.kind, PlatformErrorKind::Parse);
        assert!(error.message.contains("bad.jff"));
        assert_eq!(
            open_automaton(&service).await.unwrap_err().kind,
            PlatformErrorKind::Io
        );
    });
}
#[test]
fn opens_with_diagnostics_and_saves_existing_path_without_a_dialog() {
    pollster::block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("draft.jff");
        fs::write(&path, "<structure><type>fa</type><automaton/></structure>").unwrap();
        let dialogs = Dialogs::default();
        dialogs.open.borrow_mut().push_back(Some(path.clone()));
        let calls = dialogs.calls.clone();
        let service = DesktopPlatform::with_dialogs(dialogs, dir.path());
        let opened = open_automaton(&service).await.unwrap().unwrap();
        assert!(
            opened
                .warnings
                .iter()
                .any(|w| w.message.contains("initial state"))
        );
        assert_eq!(opened.file_path.as_deref(), path.to_str());
        let saved = save_automaton(&service, &opened.automaton, "other.jff", path.to_str())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(saved.name, "draft.jff");
        assert!(
            fs::read_to_string(path)
                .unwrap()
                .contains("<type>fa</type>")
        );
        assert_eq!(*calls.borrow(), ["open"]);
    });
}
#[test]
fn save_as_and_export_use_selected_paths_and_preserve_cancel() {
    pollster::block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nuevo.jff");
        let image = dir.path().join("image.png");
        let dialogs = Dialogs::default();
        dialogs
            .save
            .borrow_mut()
            .extend([None, Some(path.clone()), None, Some(image.clone())]);
        let calls = dialogs.calls.clone();
        let service = DesktopPlatform::with_dialogs(dialogs, dir.path());
        let automaton = create_empty_automaton(AutomatonKind::Fa);
        assert!(
            save_automaton(&service, &automaton, "/folder/nuevo.JFF", None)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            save_automaton(&service, &automaton, "nuevo", None)
                .await
                .unwrap()
                .is_some()
        );
        assert!(jauto_jff::parse_jff(&fs::read_to_string(path).unwrap()).is_ok());
        let bytes = b"\x89PNG\r\n\x1a\n";
        assert!(!service.export_png(bytes, "image").await.unwrap());
        assert!(service.export_png(bytes, "image").await.unwrap());
        assert_eq!(fs::read(image).unwrap(), bytes);
        assert_eq!(
            *calls.borrow(),
            [
                "save:nuevo.JFF:jff",
                "save:nuevo.jff:jff",
                "save:image.png:png",
                "save:image.png:png"
            ]
        );
    });
}
#[test]
fn write_errors_are_reported_and_never_reported_as_cancel() {
    pollster::block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let service = DesktopPlatform::with_dialogs(Dialogs::default(), dir.path());
        let error = service
            .save_jff("x.jff", "content", dir.path().to_str())
            .await
            .unwrap_err();
        assert_eq!(error.kind, PlatformErrorKind::Io);
        let dialogs = Dialogs::default();
        dialogs
            .save
            .borrow_mut()
            .push_back(Some(dir.path().to_owned()));
        let service = DesktopPlatform::with_dialogs(dialogs, dir.path());
        assert_eq!(
            service.export_png(b"png", "x").await.unwrap_err().kind,
            PlatformErrorKind::Io
        );
    });
}
#[test]
fn recovery_round_trips_and_replaces_a_complete_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let service = DesktopPlatform::with_recovery_directory(dir.path().join("data"));
    assert!(service.load_recovery_draft().unwrap().is_none());
    let mut a = draft();
    service.save_recovery_draft(&a).unwrap();
    assert_eq!(service.load_recovery_draft().unwrap(), Some(a.clone()));
    a.file_path = Some("C:/máquinas/😀.jff".into());
    service.save_recovery_draft(&a).unwrap();
    assert_eq!(service.load_recovery_draft().unwrap(), Some(a));
    assert_eq!(
        fs::read_dir(service.recovery_path().parent().unwrap())
            .unwrap()
            .count(),
        1
    );
    service.clear_recovery_draft().unwrap();
    service.clear_recovery_draft().unwrap();
    assert!(service.load_recovery_draft().unwrap().is_none());
}
#[test]
fn corrupt_draft_is_diagnosed_and_retained_for_recovery() {
    let dir = tempfile::tempdir().unwrap();
    let service = DesktopPlatform::with_recovery_directory(dir.path());
    fs::write(service.recovery_path(), "{incomplete").unwrap();
    assert_eq!(
        service.load_recovery_draft().unwrap_err().kind,
        PlatformErrorKind::Storage
    );
    assert_eq!(
        fs::read_to_string(service.recovery_path()).unwrap(),
        "{incomplete"
    );
    let path = dir.path().join("not-a-directory");
    fs::write(&path, "keep").unwrap();
    let bad = DesktopPlatform::with_recovery_directory(&path);
    assert_eq!(
        bad.save_recovery_draft(&draft()).unwrap_err().kind,
        PlatformErrorKind::Io
    );
    assert_eq!(fs::read_to_string(path).unwrap(), "keep");
}
#[test]
fn import_limit_uses_utf16_and_dialogs_have_explicit_results() {
    pollster::block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("large.jff");
        fs::write(&path, "😀".repeat(MAX_IMPORT_UNITS / 2 + 1)).unwrap();
        let dialogs = Dialogs::default();
        dialogs.open.borrow_mut().push_back(Some(path));
        let calls = dialogs.calls.clone();
        let service = DesktopPlatform::with_dialogs(dialogs, dir.path());
        assert_eq!(
            service.open_jff().await.unwrap_err().kind,
            PlatformErrorKind::InvalidData
        );
        assert!(!service.confirm_dialog("Discard?").await.unwrap());
        service.show_error_dialog("Failed").await.unwrap();
        assert!(calls.borrow().contains(&"Failed".into()));
    });
}

#[test]
fn extended_documents_use_the_same_file_boundary() {
    pollster::block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("expression.jff");
        let xml = "<structure><type>re</type><expression>a*b(a+b)</expression></structure>";
        fs::write(&path, xml).unwrap();
        let dialogs = Dialogs::default();
        dialogs.open.borrow_mut().push_back(Some(path.clone()));
        let service = DesktopPlatform::with_dialogs(dialogs, dir.path());
        let opened = open_document(&service).await.unwrap().unwrap();
        assert!(matches!(
            opened.document,
            jauto_jff::JffDocument::RegularExpression(_)
        ));
        save_document(&service, &opened.document, "expression.jff", path.to_str())
            .await
            .unwrap();
        assert!(jauto_jff::parse_jff_document(&fs::read_to_string(path).unwrap()).is_ok());
    });
}

#[test]
fn failed_serialization_never_opens_a_picker_or_writes_a_file() {
    pollster::block_on(async {
        let dir = tempfile::tempdir().unwrap();
        let dialogs = Dialogs::default();
        let calls = dialogs.calls.clone();
        let service = DesktopPlatform::with_dialogs(dialogs, dir.path());
        let document = jauto_jff::JffDocument::RegularExpression(
            jauto_jff::model::RegularExpressionDocument {
                expression: "a\u{1}".into(),
            },
        );
        assert_eq!(
            save_document(&service, &document, "bad.jff", None)
                .await
                .unwrap_err()
                .kind,
            PlatformErrorKind::Serialize
        );
        assert!(calls.borrow().is_empty());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    });
}
