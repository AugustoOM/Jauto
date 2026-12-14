use crate::icons::{Glyph, Icon};
use crate::{EditorSignals, platform, state::View, use_editor_signals};
use dioxus::prelude::*;
use futures_util::StreamExt;
use jauto_core::AutomatonKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Home,
    New(AutomatonKind),
    Open,
    Close,
}
#[derive(Clone, Copy)]
pub struct Shell {
    pub pending: Signal<Option<Action>>,
}
#[derive(Clone, Copy)]
struct Dispatcher(Coroutine<Action>);
fn queue(action: Action) {
    consume_context::<Dispatcher>().0.send(action);
}
#[component]
pub fn Button(
    label: String,
    #[props(default)] title: String,
    #[props(default)] disabled: bool,
    #[props(default)] primary: bool,
    pressed: Option<bool>,
    icon: Option<Glyph>,
    #[props(default)] compact: bool,
    #[props(default)] danger: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let tooltip = if title.is_empty() && (compact || icon.is_some()) {
        label.clone()
    } else {
        title
    };
    rsx! {button {
        r#type:"button", class:"button", class:if primary{"primary"}, class:if compact{"compact"},
        class:if danger{"danger"},title:tooltip,aria_label:"{label}",disabled,
        aria_pressed:pressed.map(|v|v.to_string()),onclick,
        if let Some(icon)=icon {Icon{icon}}
        if !compact {span{"{label}"}}
    }}
}
#[component]
pub fn App() -> Element {
    let mut ui = use_editor_signals();
    let pending = use_signal(|| None);
    use_context_provider(|| Shell { pending });
    let dispatcher = use_coroutine(|mut rx: UnboundedReceiver<Action>| async move {
        while let Some(action) = rx.next().await {
            perform(action).await;
        }
    });
    use_context_provider(|| Dispatcher(dispatcher));
    let focus_key = use_memo(move || {
        let document = ui.document.read();
        (
            document.document_id,
            document.view,
            document.revision,
            *pending.read(),
            *ui.busy.read(),
        )
    });
    use_effect(move || {
        let _ = focus_key.read();
        spawn(async {
            // Removed views/dialogs can leave focus on body, outside our key handler.
            let _ = document::eval("if(document.activeElement===document.body)document.getElementById('app-root')?.focus();return null;").await;
        });
    });
    #[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
    crate::desktop::use_native_shell(ui);
    use_hook(move || match platform::load_recovery() {
        Ok(Some(d)) => ui.document.write().restore(d),
        Ok(None) => {}
        Err(e) => ui.message.set(Some(e.to_string())),
    });
    #[cfg(target_arch = "wasm32")]
    let unload = use_hook(|| {
        std::rc::Rc::new(std::cell::RefCell::new(
            jauto_platform::web::BeforeUnloadGuard::new().ok(),
        ))
    });
    use_effect(move || {
        let d = ui.document.read();
        let dirty = d.is_dirty();
        let result = if dirty {
            // Checkpoint pending inspector edits without committing them to live history.
            let mut checkpoint = d.clone();
            match checkpoint.recovery() {
                Ok(draft) => platform::save_recovery(&draft),
                Err(error) => {
                    ui.message.set(Some(error));
                    return;
                }
            }
        } else {
            platform::clear_recovery()
        };
        if let Err(e) = result {
            ui.message.set(Some(e.to_string()));
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(guard) = unload.borrow_mut().as_mut()
            && let Err(e) = guard.set_dirty(dirty)
        {
            ui.message.set(Some(e.to_string()));
        }
    });
    use_effect(move || {
        let machine = ui.document.read().automaton.clone();
        ui.simulation.write().invalidate_if_changed(&machine);
    });
    let d = ui.document.read();
    let editor = d.view == View::Editor;
    let name = d
        .file_name
        .clone()
        .unwrap_or_else(|| "Untitled.jff".to_string());
    let dirty = d.is_dirty();
    let light = *ui.light.read();
    rsx! {
        style { {include_str!("../assets/app.css")} {include_str!("../assets/controls.css")} }
        document::Title { {format!("{name}{} — Jauto", if dirty {" *"}else{""})} }
        div {id:"app-root",tabindex:"-1",class:"app", "data-theme":if light{"light"}else{"dark"},onkeydown:global_keys,onkeyup:move |_|ui.held_modifier.set(String::new()),
            header {class:"app-header",
                button {class:"brand",onclick:move |_|request(Action::Home),span {class:"brand-mark","J"} "Jauto" span {class:"brand-detail","Automata Studio"}}
                if editor {div {class:"document-name",span {"{name}"} if dirty{span {class:"dirty",aria_label:"Unsaved changes","●"}}}}
                nav {aria_label:"File actions",
                    Button {label:"Open".to_string(),title:"Ctrl+O".to_string(),disabled:*ui.busy.read(),onclick:move |_|request(Action::Open)}
                    if editor {
                        Button {label:"Save".to_string(),primary:true,title:"Ctrl+S".to_string(),disabled:*ui.busy.read(),onclick:move |_|{spawn(async { save_current(false).await; });}}
                        Button {label:"Save as".to_string(),disabled:*ui.busy.read(),onclick:move |_|{spawn(async { save_current(true).await; });}}
                    }
                    Button {label:if light{"Dark theme".to_string()}else{"Light theme".to_string()},onclick:move |_|{ui.toggle_theme();}}
                }
            }
            if let Some(message)=ui.message.read().clone(){div {class:"message",role:"alert",span {"{message}"} button {aria_label:"Dismiss message",onclick:move |_|ui.message.set(None),"×"}}}
            if editor {Editor {}}else{Home {}}
            if let Some(action)=*pending.read(){UnsavedDialog {action}}
            footer {class:"app-footer",span {"JFLAP 7.1 compatible"}span {"FA · PDA · Turing machines"}}
        }
    }
}
#[component]
fn Home() -> Element {
    let ui = use_context::<EditorSignals>();
    rsx! {main {class:"home",
        div {class:"eyebrow","A SPACE FOR FORMAL LANGUAGES"}
        h1 {"From an idea to" br {} em {"a working machine."}}
        p {class:"intro","Build, explore and test your automata. Start with a model or open a JFLAP file."}
        div {class:"machine-cards",
            for (kind,title,subtitle,symbol) in [(AutomatonKind::Fa,"Finite automaton","DFA and NFA · epsilon transitions","→"),(AutomatonKind::Pda,"Pushdown automaton","States and a stack · context-free languages","≋"),(AutomatonKind::Turing,"Turing machine","Read, write and move · up to 8 tapes","▦")] {
                button {class:"machine-card",onclick:move |_|request(Action::New(kind)),span {class:"card-symbol","{symbol}"} h2 {"{title}"}p {"{subtitle}"}span {class:"card-action","Create machine ↗"}}
            }
        }
        div {class:"home-actions",Button {label:"Open JFLAP file".to_string(),onclick:move |_|request(Action::Open)}
            if ui.document.read().can_resume(){Button {label:"Resume current document".to_string(),primary:true,onclick:move |_|{let mut ui=ui;ui.document.write().view=View::Editor;}}}
        }
    }}
}
#[component]
fn Editor() -> Element {
    rsx! {crate::editor::EditorView {}}
}
pub fn edit(f: impl FnOnce(&mut crate::state::DocumentState) -> Result<(), String>) {
    let mut ui = consume_context::<EditorSignals>();
    let result = f(&mut ui.document.write());
    if let Err(error) = result {
        ui.message.set(Some(error));
    }
}
fn global_keys(event: KeyboardEvent) {
    let mut ui = consume_context::<EditorSignals>();
    if event.is_composing() {
        return;
    }
    let mods = event.modifiers();
    ui.held_modifier.set(if mods.contains(Modifiers::SHIFT) {
        "Shift: connect".into()
    } else if mods.contains(Modifiers::CONTROL) || mods.contains(Modifiers::META) {
        "Ctrl: delete".into()
    } else {
        String::new()
    });
    let control = mods.contains(Modifiers::CONTROL) || mods.contains(Modifiers::META);
    match event.key() {
        Key::Character(key) if control => match key.to_ascii_lowercase().as_str() {
            "s" => {
                event.prevent_default();
                let save_as = mods.contains(Modifiers::SHIFT);
                spawn(async move {
                    save_current(save_as).await;
                });
            }
            "o" => {
                event.prevent_default();
                request(Action::Open);
            }
            "n" => {
                event.prevent_default();
                request(Action::New(if mods.contains(Modifiers::ALT) {
                    AutomatonKind::Turing
                } else if mods.contains(Modifiers::SHIFT) {
                    AutomatonKind::Pda
                } else {
                    AutomatonKind::Fa
                }));
            }
            "z" => {
                event.prevent_default();
                edit(|d| {
                    if mods.contains(Modifiers::SHIFT) {
                        d.redo()
                    } else {
                        d.undo()
                    }
                });
            }
            "y" => {
                event.prevent_default();
                edit(|d| d.redo());
            }
            #[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
            "w" => {
                event.prevent_default();
                request(Action::Close);
            }
            _ => {}
        },
        Key::Delete | Key::Backspace => {
            event.prevent_default();
            edit(|d| d.delete_selection());
        }
        Key::ArrowLeft if mods.contains(Modifiers::ALT) => {
            event.prevent_default();
            request(Action::Home);
        }
        _ => {}
    }
}
pub fn request(action: Action) {
    let mut ui = consume_context::<EditorSignals>();
    if *ui.busy.read() {
        return;
    }
    if let Err(error) = ui.document.write().flush_inspector() {
        ui.message.set(Some(error));
        return;
    }
    if ui.document.read().is_dirty() {
        consume_context::<Shell>().pending.set(Some(action));
    } else {
        queue(action);
    }
}
pub async fn save_current(save_as: bool) -> bool {
    let mut ui = consume_context::<EditorSignals>();
    if *ui.busy.read() || ui.document.read().view != View::Editor {
        return false;
    }
    let capture = {
        let mut d = ui.document.write();
        if let Err(e) = d.flush_inspector() {
            ui.message.set(Some(e));
            return false;
        }
        (
            d.token(),
            d.automaton.clone(),
            d.file_name
                .clone()
                .unwrap_or_else(|| "untitled.jff".to_string()),
            if save_as { None } else { d.file_path.clone() },
        )
    };
    ui.busy.set(true);
    let result = platform::save(&capture.1, &capture.2, capture.3.as_deref()).await;
    ui.busy.set(false);
    match result {
        Ok(Some(saved)) => {
            let clean = ui.document.write().mark_saved(capture.0, saved);
            if clean && let Err(e) = platform::clear_recovery() {
                ui.message.set(Some(e.to_string()));
            }
            clean
        }
        Ok(None) => false,
        Err(e) => {
            ui.message.set(Some(e.to_string()));
            false
        }
    }
}
pub async fn perform(action: Action) {
    let mut ui = consume_context::<EditorSignals>();
    match action {
        Action::Home => {
            ui.simulation.write().playing = false;
            ui.document.write().view = View::Home;
        }
        Action::New(kind) => {
            ui.document.write().new_document(kind);
            ui.simulation.write().stop();
        }
        Action::Open => {
            ui.busy.set(true);
            let result = platform::open().await;
            ui.busy.set(false);
            match result {
                Ok(Some(opened)) => {
                    ui.document.write().load(
                        opened.automaton,
                        Some(opened.file_name),
                        opened.file_path,
                        opened.warnings.into_iter().map(|w| w.message).collect(),
                    );
                    ui.simulation.write().stop();
                }
                Ok(None) => {}
                Err(e) => ui.message.set(Some(e.to_string())),
            }
        }
        Action::Close => {
            #[cfg(all(feature = "desktop", not(target_arch = "wasm32")))]
            {
                let window = dioxus_desktop::window();
                window.set_close_behavior(dioxus_desktop::WindowCloseBehaviour::WindowCloses);
                window.close();
            }
        }
    }
}
#[component]
fn UnsavedDialog(action: Action) -> Element {
    let mut shell = use_context::<Shell>();
    let ui = use_context::<EditorSignals>();
    rsx! {dialog {class:"modal",aria_labelledby:"unsaved-title",onmounted:move |_|{spawn(async {let _=document::eval("document.getElementById('unsaved-dialog').showModal()").await;});},id:"unsaved-dialog",onkeydown:move |event|{event.stop_propagation();if event.key()==Key::Escape {event.prevent_default();if !*ui.busy.read(){dismiss_pending(None);}}},
        h2 {id:"unsaved-title","Save changes before continuing?"}p {"Your current document has unsaved changes."}
        div {class:"dialog-actions",
            Button {label:"Cancel".to_string(),disabled:*ui.busy.read(),onclick:move |_|dismiss_pending(None)}
            Button {label:"Discard".to_string(),disabled:*ui.busy.read(),onclick:move |_|dismiss_pending(Some(action))}
            Button {label:"Save changes".to_string(),primary:true,disabled:*ui.busy.read(),onclick:move |_|{spawn(async move {if save_current(false).await {let _=document::eval("document.getElementById('unsaved-dialog')?.close()").await;queue(action);shell.pending.set(None);}});}}
        }
    }}
}
fn dismiss_pending(action: Option<Action>) {
    let mut shell = consume_context::<Shell>();
    spawn(async move {
        let _ = document::eval("document.getElementById('unsaved-dialog')?.close()").await;
        if let Some(action) = action {
            queue(action);
        }
        shell.pending.set(None);
    });
}
