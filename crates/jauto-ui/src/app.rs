use crate::i18n::{Language, Text as T};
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
    rsx! {
        button {
            r#type: "button",
            class: "button",
            class: if primary { "primary" },
            class: if compact { "compact" },
            class: if danger { "danger" },
            title: tooltip,
            aria_label: "{label}",
            disabled,
            aria_pressed: pressed.map(|v| v.to_string()),
            onclick,
            if let Some(icon) = icon {
                Icon { icon }
            }
            if !compact {
                span { "{label}" }
            }
        }
    }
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
            // A partially typed coordinate cannot be serialized. Keep the last valid checkpoint.
            if d.invalid_coordinate().is_some() {
                #[cfg(target_arch = "wasm32")]
                if let Some(guard) = unload.borrow_mut().as_mut() {
                    let _ = guard.set_dirty(true);
                }
                return;
            }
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
    let l = (ui.language)();
    let name = d
        .file_name
        .clone()
        .unwrap_or_else(|| l.t(T::Untitled).to_string());
    let dirty = d.is_dirty();
    let light = *ui.light.read();
    rsx! {
        style {
            {include_str!("../assets/app.css")}
            {include_str!("../assets/controls.css")}
            {include_str!("../assets/shell.css")}
            {include_str!("../assets/editor.css")}
            {include_str!("../assets/simulation.css")}
        }
        document::Title { {format!("{name}{} — Jauto", if dirty { " *" } else { "" })} }
        div {
            id: "app-root",
            tabindex: "-1",
            class: "app",
            class: if editor { "editing" },
            "data-theme": if light { "light" } else { "dark" },
            onkeydown: global_keys,
            onkeyup: move |_| ui.held_modifier.set(String::new()),
            if editor {
                Header { name, dirty }
            }
            if let Some(message) = ui.message.read().clone() {
                div { class: "message", role: "alert",
                    span { {l.message(&message)} }
                    button {
                        aria_label: l.t(T::Dismiss),
                        onclick: move |_| ui.message.set(None),
                        "×"
                    }
                }
            }
            if editor {
                Editor {}
            } else {
                Home {}
            }
            if let Some(action) = *pending.read() {
                UnsavedDialog { action }
            }
        }
    }
}
#[component]
fn Logo() -> Element {
    #[cfg(target_arch = "wasm32")]
    let source = asset!("/assets/Logo.png");
    #[cfg(not(target_arch = "wasm32"))]
    let source = use_hook(|| {
        use base64::Engine;
        let data =
            base64::engine::general_purpose::STANDARD.encode(include_bytes!("../assets/Logo.png"));
        format!("data:image/png;base64,{data}")
    });
    rsx! {
        img {
            class: "wordmark",
            src: source,
            alt: "Jauto",
            width: "250",
            height: "65",
        }
    }
}

#[component]
fn Preferences() -> Element {
    let ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let light = (ui.light)();
    rsx! {
        div { class: "preferences",
            label { class: "language",
                Icon { icon: Glyph::Globe }
                select {
                    aria_label: l.t(T::Language),
                    value: l.code(),
                    onkeydown: crate::editor::input_keys,
                    onchange: move |e| ui.set_preferences(Language::from_tag(&e.value()), light),
                    option { value: "es", "Español" }
                    option { value: "en", "English" }
                }
            }
            Button {
                label: l.t(if light { T::Dark } else { T::Light }),
                icon: if light { Glyph::Moon } else { Glyph::Sun },
                compact: true,
                onclick: move |_| ui.toggle_theme(),
            }
        }
    }
}

#[component]
fn Header(name: String, dirty: bool) -> Element {
    let ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let busy = (ui.busy)();
    rsx! {
        header { class: "app-header",
            button {
                class: "brand",
                aria_label: l.t(T::Home),
                onclick: move |_| request(Action::Home),
                Logo {}
            }
            nav { aria_label: l.t(T::FileActions),
                button {
                    class: "button file-trigger",
                    "popovertarget": "file-actions",
                    "{l.t(T::File)}"
                    Icon { icon: Glyph::Down }
                }
                div {
                    id: "file-actions",
                    class: "file-popover",
                    "popover": "auto",
                    onkeydown: crate::editor::input_keys,
                    onclick: move |_| {
                        spawn(async {
                            let _ = document::eval(
                                    "document.getElementById('file-actions')?.hidePopover()",
                                )
                                .await;
                        });
                    },
                    strong { "{l.t(T::New)}" }
                    for (kind, title, _, icon) in MACHINES {
                        Button {
                            label: l.t(title),
                            icon,
                            disabled: busy,
                            onclick: move |_| request(Action::New(kind)),
                        }
                    }
                    hr {}
                    Button {
                        label: l.t(T::Open),
                        icon: Glyph::Folder,
                        disabled: busy,
                        onclick: move |_| request(Action::Open),
                    }
                    Button {
                        label: l.t(T::SaveAs),
                        icon: Glyph::Save,
                        title: "Ctrl+Shift+S",
                        disabled: busy,
                        onclick: move |_| {
                            spawn(async {
                                save_current(true).await;
                            });
                        },
                    }
                    Button {
                        label: l.t(T::Export),
                        icon: Glyph::Export,
                        disabled: busy,
                        onclick: move |_| export_diagram(),
                    }
                }
            }
            div { class: "document-name", title: "{name}",
                span { "{name}" }
                if dirty {
                    span {
                        class: "dirty",
                        aria_label: l.t(T::Unsaved),
                        title: l.t(T::Unsaved),
                        "●"
                    }
                }
            }
            Button {
                label: l.t(T::Save),
                primary: true,
                icon: Glyph::Save,
                title: "Ctrl+S",
                disabled: busy,
                onclick: move |_| {
                    spawn(async {
                        save_current(false).await;
                    });
                },
            }
            Preferences {}
        }
    }
}

pub fn export_diagram() {
    let mut ui = consume_context::<EditorSignals>();
    spawn(async move {
        if let Err(error) = ui.document.write().flush_inspector() {
            ui.message.set(Some(error));
            return;
        }
        let name = ui
            .document
            .read()
            .file_name
            .clone()
            .unwrap_or_else(|| "diagram".into());
        let render = crate::geometry::diagram_png(&ui.document.read().automaton);
        match render {
            Ok(bytes) => {
                if let Err(e) =
                    platform::export(&bytes, &format!("{}.png", name.trim_end_matches(".jff")))
                        .await
                {
                    ui.message.set(Some(e.to_string()));
                }
            }
            Err(e) => ui.message.set(Some(e)),
        }
    });
}

const MACHINES: [(AutomatonKind, T, T, Glyph); 3] = [
    (AutomatonKind::Fa, T::Fa, T::FaInfo, Glyph::Graph),
    (AutomatonKind::Pda, T::Pda, T::PdaInfo, Glyph::Stack),
    (AutomatonKind::Turing, T::Tm, T::TmInfo, Glyph::Tape),
];

#[component]
fn Home() -> Element {
    let mut ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let doc = ui.document.read();
    rsx! {
        div { class: "home-options", Preferences {} }
        main { class: "home",
            header {
                Logo {}
                h1 { "{l.t(T::Intro)}" }
            }
            if doc.can_resume() {
                button {
                    class: "resume",
                    onclick: move |_| ui.document.write().view = View::Editor,
                    Icon { icon: Glyph::Arrow }
                    span {
                        strong { "{l.t(T::Resume)}" }
                        small {
                            if doc.recovered {
                                "{l.t(T::Draft)} · "
                            }
                            {doc.file_name.as_deref().unwrap_or(l.t(T::Untitled))}
                        }
                    }
                }
            }
            h2 { "{l.t(T::Title)}" }
            div { class: "machine-cards",
                for (kind, title, description, icon) in MACHINES {
                    button {
                        class: "machine-card",
                        disabled: (ui.busy)(),
                        onclick: move |_| request(Action::New(kind)),
                        span { class: "card-symbol",
                            Icon { icon }
                        }
                        span {
                            strong { "{l.t(title)}" }
                            small { "{l.t(description)}" }
                        }
                        Icon { icon: Glyph::Arrow }
                    }
                }
            }
            button {
                class: "open-file",
                aria_label: l.t(T::Open),
                disabled: (ui.busy)(),
                onclick: move |_| request(Action::Open),
                Icon { icon: Glyph::Folder }
                "{l.t(T::OpenFile)}"
            }
            footer { "{l.t(T::Compatible)}" }
        }
    }
}

#[component]
fn Editor() -> Element {
    rsx! {
        crate::editor::EditorView {}
    }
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
        "shift".into()
    } else if mods.contains(Modifiers::CONTROL) || mods.contains(Modifiers::META) {
        "ctrl".into()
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
    let l = (ui.language)();
    rsx! {
        dialog {
            class: "modal",
            aria_labelledby: "unsaved-title",
            onmounted: move |_| {
                spawn(async {
                    let _ = document::eval(
                            "document.getElementById('unsaved-dialog').showModal()",
                        )
                        .await;
                });
            },
            id: "unsaved-dialog",
            onkeydown: move |event| {
                event.stop_propagation();
                if event.key() == Key::Escape {
                    event.prevent_default();
                    if !*ui.busy.read() {
                        dismiss_pending(None);
                    }
                }
            },
            h2 { id: "unsaved-title", "{l.t(T::Question)}" }
            p { "{l.t(T::Pending)}" }
            div { class: "dialog-actions",
                Button {
                    label: l.t(T::Cancel),
                    disabled: *ui.busy.read(),
                    onclick: move |_| dismiss_pending(None),
                }
                Button {
                    label: l.t(T::Discard),
                    danger: true,
                    disabled: *ui.busy.read(),
                    onclick: move |_| dismiss_pending(Some(action)),
                }
                Button {
                    label: l.t(T::SaveChanges),
                    primary: true,
                    disabled: *ui.busy.read(),
                    onclick: move |_| {
                        spawn(async move {
                            if save_current(false).await {
                                let _ = document::eval(
                                        "document.getElementById('unsaved-dialog')?.close()",
                                    )
                                    .await;
                                queue(action);
                                shell.pending.set(None);
                            }
                        });
                    },
                }
            }
        }
    }
}
fn dismiss_pending(action: Option<Action>) {
    let mut shell = consume_context::<Shell>();
    spawn(async move {
        let _ = document::eval("document.getElementById('unsaved-dialog')?.close()").await;
        if let Some(action) = action {
            let mut ui = consume_context::<EditorSignals>();
            if action == Action::Home {
                ui.document.write().new_document(AutomatonKind::Fa);
                ui.document.write().view = View::Home;
                ui.simulation.write().stop();
            }
            if action == Action::Close {
                let _ = platform::clear_recovery();
            }
            queue(action);
        }
        shell.pending.set(None);
    });
}
