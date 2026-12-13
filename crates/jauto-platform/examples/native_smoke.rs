//! Interactive acceptance check. Use a disposable workspace directory, not a user draft.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    use jauto_platform::{desktop::DesktopPlatform, *};
    use std::{fs, path::PathBuf};
    let mut args = std::env::args().skip(1);
    let first = args
        .next()
        .ok_or("Pass an absolute directory for smoke artifacts")?;
    let png_only = first == "--png-only";
    let root = PathBuf::from(if png_only {
        args.next()
            .ok_or("Pass the smoke directory after --png-only")?
    } else {
        first
    });
    if !root.is_absolute() {
        return Err("Smoke directory must be absolute".into());
    }
    fs::create_dir_all(&root)?;
    let service = DesktopPlatform::with_recovery_directory(root.join("recovery"));
    if png_only {
        assert!(pollster::block_on(service.export_png(
            include_bytes!("../tests/browser/pixel.png"),
            "phase4-diagram-verified.png"
        ))?);
        return Ok(());
    }
    let sample = include_str!("../../../packages/jff/__tests__/fixtures/official/ex1.3a.jff");
    fs::write(root.join("source.jff"), sample)?;
    let stage = |name: &str| -> std::io::Result<()> { fs::write(root.join("progress.txt"), name) };
    pollster::block_on(async {
        stage("open source.jff")?;
        let opened = open_automaton(&service)
            .await?
            .ok_or("Opening the source was canceled")?;
        assert_eq!(opened.automaton, jauto_jff::parse_jff(sample)?.automaton);
        let saved = save_automaton(
            &service,
            &opened.automaton,
            "source.jff",
            opened.file_path.as_deref(),
        )
        .await?
        .ok_or("Save returned canceled")?;
        assert_eq!(
            jauto_core::graph::states(
                &jauto_jff::parse_jff(&fs::read_to_string(saved.path.as_ref().unwrap())?)?
                    .automaton
            )
            .len(),
            jauto_core::graph::states(&opened.automaton).len()
        );
        stage("save as phase4-copy.jff")?;
        let copy = save_automaton(&service, &opened.automaton, "phase4-copy.jff", None)
            .await?
            .ok_or("Save As was canceled")?;
        assert_ne!(saved.path, copy.path);
        jauto_jff::parse_jff(&fs::read_to_string(copy.path.as_ref().unwrap())?)?;
        stage("export phase4-diagram.png")?;
        assert!(
            service
                .export_png(
                    include_bytes!("../tests/browser/pixel.png"),
                    "phase4-diagram.png"
                )
                .await?
        );
        stage("cancel open")?;
        assert!(service.open_jff().await?.is_none());
        stage("cancel save as")?;
        assert!(
            service
                .save_jff("cancel.jff", sample, None)
                .await?
                .is_none()
        );
        let draft = RecoveryDraft {
            automaton: opened.automaton,
            file_name: Some(copy.name.clone()),
            file_path: copy.path.clone(),
        };
        service.save_recovery_draft(&draft)?;
        let restarted = DesktopPlatform::with_recovery_directory(root.join("recovery"));
        assert_eq!(restarted.load_recovery_draft()?, Some(draft));
        restarted.clear_recovery_draft()?;
        assert!(restarted.load_recovery_draft()?.is_none());
        stage("confirm yes")?;
        assert!(
            service
                .confirm_dialog("Prueba Jauto: continuar con la comprobación de plataforma?")
                .await?
        );
        stage("error dialog")?;
        service
            .show_error_dialog("Prueba de diálogo de error. No se ha producido un error de disco.")
            .await?;
        stage("complete")?;
        fs::write(
            root.join("result.json"),
            serde_json::to_string_pretty(
                &serde_json::json!({"passed":true,"open":true,"save":true,"saveAs":true,"png":true,"cancelOpen":true,"cancelSave":true,"recoveryAfterRestart":true,"confirm":true,"errorDialog":true,"source":saved.path,"copy":copy.path}),
            )?,
        )?;
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}
#[cfg(target_arch = "wasm32")]
fn main() {}
