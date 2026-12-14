use crate::i18n::{Language, Text as T};

thread_local! {
    static MAIN_MENU: std::cell::RefCell<Option<muda::Menu>> = const {std::cell::RefCell::new(None)};
}

fn localize_menu(l: Language) {
    MAIN_MENU.with_borrow(|menu| {
        let Some(menu) = menu else { return };
        for (item, title) in menu.items().iter().zip([T::File, T::Edit, T::View]) {
            let Some(sub) = item.as_submenu() else {
                continue;
            };
            sub.set_text(l.t(title));
            for child in sub.items() {
                let Some(action) = child.as_menuitem() else {
                    continue;
                };
                let key = match action.id().as_ref() {
                    "menu:home" => T::Home,
                    "menu:new-fa" => T::Fa,
                    "menu:new-pda" => T::Pda,
                    "menu:new-tm" => T::Tm,
                    "menu:open" => T::Open,
                    "menu:save" => T::Save,
                    "menu:save-as" => T::SaveAs,
                    "menu:export-png" => T::Export,
                    "menu:close" => T::Close,
                    "menu:undo" => T::Undo,
                    "menu:redo" => T::Redo,
                    "menu:theme" => T::Theme,
                    _ => continue,
                };
                let label = if action.id().as_ref().starts_with("menu:new-") {
                    format!("{} · {}", l.t(T::New), l.t(key))
                } else {
                    l.t(key).to_owned()
                };
                action.set_text(label);
            }
        }
    });
}
use crate::{
    Action, EditorSignals,
    app::{self, Shell},
};
use dioxus::prelude::*;
use dioxus_desktop::{
    WindowCloseBehaviour, muda,
    tao::event::{Event, WindowEvent},
};

pub fn menu() -> Result<muda::Menu, muda::Error> {
    use muda::{
        Menu, MenuItem, PredefinedMenuItem, Submenu,
        accelerator::{Accelerator, Code, Modifiers},
    };
    let menu = Menu::new();
    let file = Submenu::new("File", true);
    let edit = Submenu::new("Edit", true);
    let view = Submenu::new("View", true);
    let ctrl = if cfg!(target_os = "macos") {
        Modifiers::META
    } else {
        Modifiers::CONTROL
    };
    for (id, label, key, mods) in [
        ("menu:home", "Back to Home", Code::ArrowLeft, Modifiers::ALT),
        ("menu:new-fa", "New DFA/NFA", Code::KeyN, ctrl),
        (
            "menu:new-pda",
            "New PDA",
            Code::KeyN,
            ctrl | Modifiers::SHIFT,
        ),
        (
            "menu:new-tm",
            "New Turing Machine",
            Code::KeyN,
            ctrl | Modifiers::ALT,
        ),
        ("menu:open", "Open…", Code::KeyO, ctrl),
        ("menu:save", "Save", Code::KeyS, ctrl),
        (
            "menu:save-as",
            "Save As…",
            Code::KeyS,
            ctrl | Modifiers::SHIFT,
        ),
    ] {
        file.append(&MenuItem::with_id(
            id,
            label,
            true,
            Some(Accelerator::new(Some(mods), key)),
        ))?;
    }
    file.append(&MenuItem::with_id(
        "menu:export-png",
        "Export PNG…",
        true,
        None,
    ))?;
    file.append(&PredefinedMenuItem::separator())?;
    file.append(&MenuItem::with_id(
        "menu:close",
        "Close",
        true,
        Some(Accelerator::new(Some(ctrl), Code::KeyW)),
    ))?;
    edit.append(&MenuItem::with_id(
        "menu:undo",
        "Undo",
        true,
        Some(Accelerator::new(Some(ctrl), Code::KeyZ)),
    ))?;
    edit.append(&MenuItem::with_id(
        "menu:redo",
        "Redo",
        true,
        Some(Accelerator::new(Some(ctrl | Modifiers::SHIFT), Code::KeyZ)),
    ))?;
    edit.append_items(&[
        &PredefinedMenuItem::separator(),
        &PredefinedMenuItem::cut(None),
        &PredefinedMenuItem::copy(None),
        &PredefinedMenuItem::paste(None),
        &PredefinedMenuItem::select_all(None),
    ])?;
    view.append(&MenuItem::with_id("menu:theme", "Toggle theme", true, None))?;
    view.append(&PredefinedMenuItem::fullscreen(None))?;
    menu.append_items(&[&file, &edit, &view])?;
    MAIN_MENU.set(Some(menu.clone()));
    localize_menu(crate::platform::preferences().language.unwrap_or_default());
    Ok(menu)
}
pub fn use_native_shell(ui: EditorSignals) {
    let window = dioxus_desktop::use_window();
    use_effect(move || localize_menu((ui.language)()));
    let init = window.clone();
    use_hook(move || init.set_close_behavior(WindowCloseBehaviour::WindowHides));
    let title_window = window.clone();
    use_effect(move || {
        let d = ui.document.read();
        title_window.window.set_title(&format!(
            "{}{} — Jauto",
            d.file_name
                .as_deref()
                .unwrap_or((ui.language)().t(T::Untitled)),
            if d.is_dirty() { " *" } else { "" }
        ));
    });
    let closing = window.clone();
    dioxus_desktop::use_wry_event_handler(move |event, _| {
        if let Event::WindowEvent {
            window_id,
            event: WindowEvent::CloseRequested,
            ..
        } = event
            && *window_id == closing.window.id()
        {
            app::request(Action::Close);
            let show = closing.clone();
            spawn(async move {
                crate::simulation::delay(0).await;
                if *ui.busy.read()
                    || *consume_context::<Shell>().pending.read() == Some(Action::Close)
                {
                    show.window.set_visible(true);
                    show.window.set_focus();
                }
            });
        }
    });
    dioxus_desktop::use_muda_event_handler(move |event| {
        let id = event.id().as_ref().to_owned();
        spawn(async move {
            let modal = document::eval("return !!document.querySelector('dialog[open]')")
                .await
                .ok()
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            if modal {
                return;
            }
            if *ui.busy.read() {
                return;
            }
            if ui.document.read().view != crate::state::View::Editor
                && matches!(
                    id.as_str(),
                    "menu:save" | "menu:save-as" | "menu:undo" | "menu:redo" | "menu:export-png"
                )
            {
                return;
            }
            match id.as_str() {
                "menu:home" => app::request(Action::Home),
                "menu:new-fa" => app::request(Action::New(jauto_core::AutomatonKind::Fa)),
                "menu:new-pda" => app::request(Action::New(jauto_core::AutomatonKind::Pda)),
                "menu:new-tm" => app::request(Action::New(jauto_core::AutomatonKind::Turing)),
                "menu:open" => app::request(Action::Open),
                "menu:close" => app::request(Action::Close),
                "menu:save" => {
                    spawn(async {
                        app::save_current(false).await;
                    });
                }
                "menu:save-as" => {
                    spawn(async {
                        app::save_current(true).await;
                    });
                }
                "menu:undo" | "menu:redo" => {
                    let redo = id == "menu:redo";
                    spawn(async move {
                        let command = if redo { "redo" } else { "undo" };
                        let editable=document::eval(&format!("const e=document.activeElement;const editable=!!e?.closest('input,textarea,select,[contenteditable=true]');if(editable)document.execCommand('{command}');return editable;")).await.ok().and_then(|v|v.as_bool()).unwrap_or(false);
                        if !editable {
                            app::edit(|d| if redo { d.redo() } else { d.undo() });
                        }
                    });
                }
                "menu:export-png" => app::export_diagram(),
                "menu:theme" => ui.toggle_theme(),
                _ => {}
            }
        });
    });
}
