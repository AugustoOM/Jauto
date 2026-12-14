use crate::gestures::{Gestures, Input};
use crate::{
    EditorSignals,
    app::{Button, edit},
    geometry::{self, Bounds, Point, RenderIndex, Viewport},
    state::{self, Selection, Tool},
};
use crate::{
    i18n::Text as T,
    icons::{Glyph, Icon},
};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Clone)]
struct EdgeRef(Arc<geometry::EdgeShape>);
impl PartialEq for EdgeRef {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}
// Compare small batches of shared geometry before building virtual SVG nodes.
// A drag normally changes only the batches containing incident edges.
#[component]
fn EdgeBatch(items: Vec<(EdgeRef, bool, bool)>) -> Element {
    rsx! {
        for (shape, selected, executed) in items {
            EdgeGlyph {
                key: "{shape.0.id}",
                shape: shape.clone(),
                selected,
                executed,
            }
        }
    }
}

#[component]
fn EdgeGlyph(shape: EdgeRef, selected: bool, executed: bool) -> Element {
    let edge = &shape.0;
    rsx! {
        g {
            class: "graph-edge",
            class: if selected { "selected" },
            class: if executed { "executed" },
            "data-edge-id": "{edge.id}",
            path { d: "{edge.path}", marker_end: "url(#live-arrow)" }
            text {
                x: "{edge.label_at.x}",
                y: "{edge.label_at.y}",
                text_anchor: "middle",
                "xml:space": "preserve",
                "{edge.label}"
            }
        }
    }
}

#[derive(serde::Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum CanvasEvent {
    Size {
        width: f64,
        height: f64,
    },
    Wheel {
        x: f64,
        y: f64,
        dx: f64,
        dy: f64,
        zoom: bool,
    },
    Space {
        held: bool,
    },
    Cancel,
}
fn local_point(e: &PointerEvent) -> Point {
    let p = e.element_coordinates();
    // WebView2 can report near-integers after display scaling (e.g. 159.998).
    let clean = |v: f64| {
        if (v - v.round()).abs() < 0.01 {
            v.round()
        } else {
            v
        }
    };
    Point {
        x: clean(p.x),
        y: clean(p.y),
    }
}

#[component]
pub fn EditorView() -> Element {
    let mut ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let mut inspector = use_signal(|| true);
    let watcher = use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None::<document::Eval>)));
    let cleanup = watcher.clone();
    use_drop(move || {
        if let Some(ch) = cleanup.borrow_mut().take() {
            let _ = ch.send(());
        }
    });
    use_future(move || {
        let watcher = watcher.clone();
        async move {
            let mut changes = document::eval(
                r#"
            const mq=matchMedia('(max-width: 859px)');
            const resize=()=>dioxus.send(!mq.matches);
            mq.addEventListener('change',resize);
            resize();
            await dioxus.recv();
            mq.removeEventListener('change',resize);
        "#,
            );
            *watcher.borrow_mut() = Some(changes);
            while let Ok(show) = changes.recv::<bool>().await {
                inspector.set(show);
            }
        }
    });
    let d = ui.document.read();
    rsx! {
        main { class: "editor",
            Toolbar { inspector }
            if !d.import_warnings.is_empty() {
                div { class: "warning", role: "status",
                    div {
                        for warning in &d.import_warnings {
                            div { {l.message(warning)} }
                        }
                    }
                    Button {
                        label: l.t(T::Dismiss),
                        icon: Glyph::Close,
                        compact: true,
                        onclick: move |_| ui.document.write().import_warnings.clear(),
                    }
                }
            }
            div { class: "workspace",
                div { class: "stage",
                    Canvas { key: "canvas-{d.document_id}" }
                    SemanticPanel { key: "semantic-{d.document_id}" }
                    crate::simulation::SimulationControls {}
                }
                if inspector() {
                    Inspector { inspector }
                }
            }
        }
    }
}

fn close_inspector(mut inspector: Signal<bool>) {
    let _focus = document::eval("document.getElementById('toggle-inspector')?.focus()");
    inspector.set(false);
}

#[component]
fn Toolbar(mut inspector: Signal<bool>) -> Element {
    let mut ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let d = ui.document.read();
    let count = jauto_core::graph::states(&d.automaton).len();
    let edges = state::transitions(&d.automaton).len();
    let toggle = l.t(if inspector() { T::Hide } else { T::Show });
    let modifier = (ui.held_modifier)();
    rsx! {
        div {
            class: "editor-toolbar",
            role: "toolbar",
            aria_label: l.t(T::Tools),
            onkeydown: move |e| {
                if matches!(e.key(), Key::ArrowLeft | Key::ArrowRight | Key::Home | Key::End) {
                    e.prevent_default();
                    let key = match e.key() {
                        Key::Home => "first",
                        Key::End => "last",
                        Key::ArrowLeft => "prev",
                        _ => "next",
                    };
                    spawn(async move {
                        let _ = document::eval(
                                &format!(
                                    r#"
                        const list=[...document.querySelectorAll('.editor-toolbar button:enabled')];
                        const i=list.indexOf(document.activeElement), mode='{key}';
                        list[mode==='first'?0:mode==='last'?list.length-1:(i+(mode==='prev'?-1:1)+list.length)%list.length]?.focus();
                    "#,
                                ),
                            )
                            .await;
                    });
                }
            },
            div { class: "tool-group",
                for (tool, label, icon, shortcut) in [
                    (Tool::Select, T::Select, Glyph::Select, ""),
                    (Tool::AddState, T::AddState, Glyph::State, l.t(T::RightClick)),
                    (Tool::AddTransition, T::AddLink, Glyph::Link, l.t(T::Drag)),
                    (Tool::Delete, T::Delete, Glyph::Delete, "Del"),
                ]
                {
                    Button {
                        label: l.t(label),
                        icon,
                        pressed: d.tool == tool,
                        danger: tool == Tool::Delete,
                        title: format!("{}  {shortcut}", l.t(label)),
                        onclick: move |_| ui.document.write().tool = tool,
                    }
                }
            }
            span { class: "toolbar-divider" }
            Button {
                label: l.t(T::Undo),
                icon: Glyph::Undo,
                compact: true,
                disabled: !d.history.commands.can_undo() && !d.pending_edits(),
                onclick: move |_| edit(|d| d.undo()),
            }
            Button {
                label: l.t(T::Redo),
                icon: Glyph::Redo,
                compact: true,
                disabled: !d.history.commands.can_redo(),
                onclick: move |_| edit(|d| d.redo()),
            }
            crate::conversion::ConversionTools {}
            span { class: "graph-count",
                if modifier.is_empty() {
                    {l.counts(count, edges)}
                } else if modifier == "shift" {
                    {l.t(T::Drag)}
                } else {
                    "Ctrl + "
                    {l.t(T::RightClick)}
                    " · "
                    {l.t(T::Delete)}
                }
            }
            button {
                id: "toggle-inspector",
                class: "button compact",
                aria_label: toggle,
                title: toggle,
                aria_controls: "inspector",
                aria_expanded: inspector().to_string(),
                onclick: move |_| if inspector() { close_inspector(inspector) } else { inspector.set(true) },
                Icon { icon: Glyph::Panel }
            }
        }
    }
}

#[component]
fn Canvas() -> Element {
    let mut ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let mut viewport = use_signal(Viewport::default);
    let mut gesture = use_signal(Gestures::default);
    let context = use_memo(move || {
        let d = ui.document.read();
        (d.tool, d.revision)
    });
    use_effect(move || {
        let _ = context.read();
        gesture.set(Gestures::default());
    });
    let mut size = use_signal(|| (1000.0, 500.0));
    let mut space = use_signal(|| false);
    let resize_channel =
        use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None::<document::Eval>)));
    let cleanup = resize_channel.clone();
    use_drop(move || {
        if let Some(channel) = cleanup.borrow_mut().take() {
            let _ = channel.send(());
        }
    });
    let committed_index = use_memo(move || RenderIndex::new(&ui.document.read().automaton));
    let index = use_memo(move || {
        let base = committed_index.read();
        if let Some((id, end)) = gesture.read().preview() {
            base.preview_move(id, end)
        } else {
            base.clone()
        }
    });
    let base = index.read();
    let view = *viewport.read();
    let (width, height) = *size.read();
    let top_left = view.world(0.0, 0.0);
    let visible = Bounds {
        x: top_left.x - 80.0,
        y: top_left.y - 80.0,
        width: width / view.zoom + 160.0,
        height: height / view.zoom + 160.0,
    };
    let nodes = base
        .nodes
        .iter()
        .filter(|s| {
            visible.intersects(Bounds {
                x: s.x - 80.0,
                y: s.y - 60.0,
                width: 160.0,
                height: 120.0,
            })
        })
        .cloned()
        .collect::<Vec<_>>();
    let edges = base
        .edges
        .iter()
        .filter(|e| e.bounds.intersects(visible))
        .cloned()
        .collect::<Vec<_>>();
    let selection = ui.document.read().selection.clone();
    let simulation = ui.simulation.read();
    let snapshot = simulation.snapshot();
    let mut active = std::collections::HashSet::new();
    let mut executed = std::collections::HashSet::new();
    if let Some(snapshot) = snapshot {
        if let Some(branches) = snapshot["configurations"].as_array() {
            for branch in branches {
                if let Some(state) = branch["config"]["currentState"].as_str() {
                    active.insert(state.to_owned());
                }
                if let Some(states) = branch["config"]["activeStates"].as_array() {
                    for state in states.iter().filter_map(Value::as_str) {
                        active.insert(state.to_owned());
                    }
                }
            }
        }
        executed = snapshot["transitionIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
    }
    let g = gesture.read();
    let link = g.link();
    let origin = g.source.as_deref().or_else(|| link.map(|(from, _)| from));
    let dest = link
        .and_then(|(_, p)| base.hit_state(p))
        .map(|s| s.id.as_str());
    let tool = ui.document.read().tool;
    let cursor = if g.panning() {
        "grabbing"
    } else if *space.read() {
        "grab"
    } else if g.preview().is_some() {
        "grabbing"
    } else if origin.is_some() || matches!(tool, Tool::AddTransition | Tool::AddState) {
        "crosshair"
    } else if tool == Tool::Delete {
        "not-allowed"
    } else {
        "default"
    };
    rsx! {
        section {
            class: "canvas-shell",
            style: format!(
                "background-position:{}px {}px;background-size:{2}px {2}px",
                view.x,
                view.y,
                24.0 * view.zoom,
            ),
            aria_label: l.t(T::Diagram),
            div { class: "viewport-tools",
                Button {
                    label: l.t(T::ZoomOut),
                    compact: true,
                    icon: Glyph::Minus,
                    onclick: move |_| {
                        let (w, h) = *size.read();
                        viewport.write().zoom_at(0.8, w / 2.0, h / 2.0);
                    },
                }
                span { "{(view.zoom*100.0).round()}%" }
                Button {
                    label: l.t(T::ZoomIn),
                    compact: true,
                    icon: Glyph::Plus,
                    onclick: move |_| {
                        let (w, h) = *size.read();
                        viewport.write().zoom_at(1.25, w / 2.0, h / 2.0);
                    },
                }
                Button {
                    label: l.t(T::Fit),
                    compact: true,
                    icon: Glyph::Fit,
                    onclick: move |_| {
                        let (w, h) = *size.read();
                        viewport.set(Viewport::fit(index.read().bounds, w, h));
                    },
                }
            }
            svg {
                id: "automaton-canvas",
                class: "automaton-canvas",
                style: "cursor:{cursor}",
                width: "100%",
                height: "100%",
                tabindex: "0",
                role: "img",
                "aria-label": l.t(T::Canvas),
                onmounted: move |_| {
                    let channel = resize_channel.clone();
                    spawn(async move {
                        let mut observer = document::eval(include_str!("../assets/canvas.js"));
                        *channel.borrow_mut() = Some(observer);
                        while let Ok(event) = observer.recv::<CanvasEvent>().await {
                            match event {
                                CanvasEvent::Size { width, height } => size.set((width, height)),
                                CanvasEvent::Space { held } => space.set(held),
                                CanvasEvent::Cancel => {
                                    space.set(false);
                                    gesture.set(Gestures::default());
                                    ui.held_modifier.set(String::new());
                                }
                                CanvasEvent::Wheel { x, y, dx, dy, zoom } => {
                                    if gesture.read().active() {
                                        continue;
                                    }
                                    let mut v = viewport.write();
                                    if zoom {
                                        v.zoom_at((-dy * 0.003).exp(), x, y);
                                    } else {
                                        v.x -= dx;
                                        v.y -= dy;
                                    }
                                }
                            }
                        }
                    });
                },
                onpointerdown: move |e| {
                    let button = e.trigger_button();
                    let right = button == Some(MouseButton::Secondary);
                    let modifiers = e.modifiers();
                    let input = Input {
                        id: e.pointer_id(),
                        point: local_point(&e),
                        touch: e.pointer_type() == "touch",
                        right,
                        pan: button == Some(MouseButton::Auxiliary) || *space.read(),
                        shift: modifiers.contains(Modifiers::SHIFT),
                        remove: right && modifiers.intersects(Modifiers::CONTROL | Modifiers::META),
                        tool: ui.document.read().tool,
                    };
                    gesture.write().down(input, *viewport.read(), &committed_index.read());
                },
                onpointermove: move |e| {
                    if !gesture.read().owns(e.pointer_id()) {
                        return;
                    }
                    if let Some(v) = gesture
                        .write()
                        .motion(e.pointer_id(), local_point(&e), &committed_index.read())
                    {
                        viewport.set(v);
                    }
                },
                onpointerup: move |e| {
                    let id = e.pointer_id();
                    if !gesture.read().owns(id) {
                        return;
                    }
                    let mut g = gesture.write();
                    let base = committed_index.read();
                    if let Some(v) = g.motion(id, local_point(&e), &base) {
                        viewport.set(v);
                    }
                    if g.panning() {
                        *g = Gestures::default();
                        return;
                    }
                    if let Err(err) = g.release(id, &base, &mut ui.document.write()) {
                        ui.message.set(Some(err));
                    }
                },
                onpointercancel: move |_| gesture.set(Gestures::default()),
                onlostpointercapture: move |e| {
                    if gesture.read().owns(e.pointer_id()) {
                        gesture.set(Gestures::default());
                    }
                },
                defs {
                    marker {
                        id: "live-arrow",
                        view_box: "0 0 10 10",
                        ref_x: "9",
                        ref_y: "5",
                        marker_width: "7",
                        marker_height: "7",
                        orient: "auto-start-reverse",
                        path { d: "M0 0L10 5L0 10Z" }
                    }
                }
                g { transform: "translate({view.x} {view.y}) scale({view.zoom})",
                    for group in edges.chunks(64) {
                        EdgeBatch {
                            items: group
                                .iter()
                                .map(|edge| (
                                    EdgeRef(edge.clone()),
                                    matches!(&selection, Some(Selection::Transition(id)) if id == &edge.id),
                                    executed.contains(edge.id.as_str()),
                                ))
                                .collect::<Vec<_>>(),
                        }
                    }
                    for node in nodes {
                        g {
                            key: "{node.id}",
                            class: "graph-node",
                            class: if matches!(&selection, Some(Selection::State(id)) if id == &node.id) { "selected" },
                            class: if active.contains(&node.id) { "active" },
                            class: if origin == Some(node.id.as_str()) { "link-origin" },
                            class: if dest == Some(node.id.as_str()) { "link-target" },
                            "data-state-id": "{node.id}",
                            transform: "translate({node.x} {node.y})",
                            if node.is_initial {
                                path {
                                    class: "initial-arrow",
                                    d: "M -65 0 H -31",
                                    marker_end: "url(#live-arrow)",
                                }
                            }
                            circle { r: "28" }
                            if node.is_final {
                                circle { class: "final-ring", r: "23" }
                            }
                            text {
                                "textLength": if node.name.chars().count()>5 { "39" },
                                "lengthAdjust": "spacingAndGlyphs",
                                "aria-label": "{node.name}",
                                text_anchor: "middle",
                                dominant_baseline: "central",
                                "xml:space": "preserve",
                                {if node.name.chars().count()>10 {format!("{}…",node.name.chars().take(7).collect::<String>())}else{node.name.clone()}}
                            }
                        }
                    }
                    for (text, p) in &base.notes {
                        text {
                            class: "diagram-note",
                            x: "{p.x}",
                            y: "{p.y}",
                            "xml:space": "preserve",
                            "{text}"
                        }
                    }
                    if let Some((from, end)) = link {
                        if let Some(s) = base.nodes.iter().find(|s| s.id == from) {
                            path {
                                class: "connection-preview",
                                d: "M {s.x} {s.y} L {end.x} {end.y}",
                            }
                        }
                    }
                }
            }
            if g.source.is_some() || tool == Tool::AddTransition {
                div { class: "connect-hint", role: "status",
                    if g.source.is_some() {
                        {l.t(T::ChooseTarget)}
                        Button {
                            label: l.t(T::Cancel),
                            icon: Glyph::Close,
                            onclick: move |_| gesture.set(Gestures::default()),
                        }
                    } else {
                        {l.t(T::Tap)}
                    }
                }
            }
            if base.nodes.is_empty() {
                div { class: "empty-canvas",
                    h2 { {l.t(T::Empty)} }
                    p { {l.t(T::Hint)} }
                    Button {
                        label: l.t(T::AddState),
                        icon: Glyph::Plus,
                        primary: true,
                        onclick: move |_| edit(|d| {
                            let (w, h) = *size.read();
                            let point = viewport.read().world(w * 0.5, h * 0.5);
                            d.add_state(point.x, point.y)?;
                            Ok(())
                        }),
                    }
                }
            }
            details { class: "canvas-hint",
                summary { title: l.t(T::Help), aria_label: l.t(T::Help),
                    Icon { icon: Glyph::Help }
                    span { {l.t(T::Help)} }
                }
                div { class: "guide",
                    for (action, gesture) in [
                        (T::AddState, T::RightClick),
                        (T::Connect, T::Drag),
                        (T::Pan, T::Wheel),
                        (T::Zoom, T::Pinch),
                    ]
                    {
                        p {
                            strong { {l.t(action)} }
                            span { {l.t(gesture)} }
                        }
                    }
                    p { {l.t(T::Touch)} }
                }
            }
        }
    }
}
pub fn input_keys(e: KeyboardEvent) {
    let control =
        e.modifiers().contains(Modifiers::CONTROL) || e.modifiers().contains(Modifiers::META);
    if e.key() != Key::Escape
        && !(control
            && matches!(e.key(),Key::Character(s) if matches!(s.to_ascii_lowercase().as_str(),"s"|"o"|"n")))
    {
        e.stop_propagation();
    }
}
#[component]
pub fn Field(
    id: String,
    label: String,
    value: String,
    #[props(default)] focus: bool,
    #[props(default)] numeric: bool,
    oninput: EventHandler<String>,
) -> Element {
    let focus_id = id.clone();
    rsx! {
        label { class: "field", r#for: "{id}",
            span { "{label}" }
            if id.ends_with("-move") {
                select {
                    id: "{id}",
                    value,
                    onkeydown: input_keys,
                    onchange: move |e| oninput.call(e.value()),
                    for code in ["L", "R", "S"] {
                        option { value: code, "{code}" }
                    }
                }
            } else {
                input {
                    id: "{id}",
                    r#type: if numeric { "number" } else { "text" },
                    step: "any",
                    required: numeric,
                    aria_invalid: if numeric && value.is_empty() { "true" } else { "false" },
                    value,
                    onkeydown: input_keys,
                    oninput: move |e| oninput.call(e.value()),
                    onmounted: move |_| {
                        if focus {
                            let id = serde_json::to_string(&focus_id).unwrap_or_default();
                            spawn(async move {
                                let _ = document::eval(
                                        &format!(
                                            "const e=document.getElementById({id});e?.focus();e?.select();",
                                        ),
                                    )
                                    .await;
                            });
                        }
                    },
                }
            }
        }
    }
}
fn draft_value(ui: EditorSignals, key: &str, value: Value) {
    let mut ui = ui;
    if let Some(draft) = &mut ui.document.write().draft {
        draft.props[key] = value;
    }
}
#[component]
fn Inspector(inspector: Signal<bool>) -> Element {
    let mut ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let d = ui.document.read();
    let draft = d.draft.clone();
    rsx! {
        aside {
            id: "inspector",
            class: "inspector",
            aria_label: l.t(T::Inspector),
            onkeydown: move |e| {
                if e.key() == Key::Escape {
                    close_inspector(inspector);
                }
                input_keys(e);
            },
            div { class: "inspector-title",
                h2 { {l.t(T::Inspector)} }
                Button {
                    label: l.t(T::Close),
                    icon: Glyph::Close,
                    compact: true,
                    onclick: move |_| close_inspector(inspector),
                }
            }
            if let Some(draft) = draft {
                div { class: "inspector-kind",
                    match &draft.selection {
                        Selection::State(_) => l.t(T::State),
                        Selection::Transition(_) => l.t(T::Link),
                    }
                }
                match &draft.selection {
                    Selection::State(_) => rsx! {
                        Field {
                            key: "name-{d.focus_nonce}",
                            id: "state-name",
                            label: l.t(T::Name),
                            value: draft.props["name"].as_str().unwrap_or_default().to_owned(),
                            focus: true,
                            oninput: move |v| draft_value(ui, "name", json!(v)),
                        }
                        div { class: "coordinate-fields",
                            for (key, label) in [("x", "X"), ("y", "Y")] {
                                Field {
                                    id: format!("state-{key}"),
                                    label,
                                    value: draft.props[key].as_f64().map(|v| v.to_string()).unwrap_or_default(),
                                    numeric: true,
                                    oninput: move |v: String| {
                                        draft_value(
                                            ui,
                                            key,
                                            v
                                                .parse::<f64>()
                                                .ok()
                                                .filter(|v| v.is_finite())
                                                .map_or(Value::Null, |v| json!(v)),
                                        );
                                    },
                                }
                            }
                        }
                        if d.invalid_coordinate().is_some() {
                            p { class: "simulation-error", role: "alert", {l.t(T::Coordinates)} }
                        }
                        for (key, label) in [("isInitial", l.t(T::Initial)), ("isFinal", l.t(T::Final))] {
                            label { class: "check-field",
                                input {
                                    r#type: "checkbox",
                                    checked: draft.props[key] == true,
                                    onchange: move |e| draft_value(ui, key, json!(e.checked())),
                                }
                                "{label}"
                            }
                        }
                    },
                    Selection::Transition(_) => rsx! {
                        p { class: "transition-endpoints",
                            {
                                format!(
                                    "{} → {}",
                                    d.state_name(draft.props["from"].as_str().unwrap_or_default()),
                                    d.state_name(draft.props["to"].as_str().unwrap_or_default()),
                                )
                            }
                        }
                        if let Some(actions) = draft.props["tapeActions"].as_array() {
                            for (index, action) in actions.iter().enumerate() {
                                fieldset {
                                    legend { "{l.t(T::Tape)} {index+1}" }
                                    for (key, label) in [("read", l.t(T::Read)), ("write", l.t(T::Write)), ("move", l.t(T::Move))] {
                                        Field {
                                            key: "tape-{index}-{key}-{d.focus_nonce}",
                                            id: format!("tape-{index}-{key}"),
                                            label,
                                            value: action[key].as_str().unwrap_or_default().to_owned(),
                                            focus: index == 0 && key == "read",
                                            oninput: move |v: String| {
                                                if key == "move" && !matches!(v.as_str(), "L" | "R" | "S") {
                                                    return;
                                                }
                                                let mut doc = ui.document.write();
                                                if let Some(draft) = &mut doc.draft {
                                                    draft.props["tapeActions"][index][key] = json!(v);
                                                    if index == 0 {
                                                        draft.props[key] = draft.props["tapeActions"][0][key].clone();
                                                    }
                                                }
                                            },
                                        }
                                    }
                                }
                            }
                        } else {
                            for (key, label) in [
                                ("read", l.t(T::Read)),
                                ("pop", l.t(T::Pop)),
                                ("push", l.t(T::Push)),
                                ("write", l.t(T::Write)),
                                ("move", l.t(T::Move)),
                            ]
                                .into_iter()
                                .filter(|(key, _)| draft.props.get(*key).is_some())
                            {
                                Field {
                                    key: "field-{key}-{d.focus_nonce}",
                                    id: format!("transition-{key}"),
                                    label,
                                    value: draft.props[key].as_str().unwrap_or_default().to_owned(),
                                    focus: key == "read",
                                    oninput: move |v: String| {
                                        if key != "move" || matches!(v.as_str(), "L" | "R" | "S") {
                                            draft_value(ui, key, json!(v));
                                        }
                                    },
                                }
                            }
                        }
                        p { class: "field-hint", {l.t(T::Blank)} }
                    },
                }
                div { class: "inspector-actions",
                    Button {
                        label: l.t(T::Apply),
                        icon: Glyph::Check,
                        primary: true,
                        disabled: !d.pending_edits(),
                        onclick: move |_| {
                            let invalid = ui.document.read().invalid_coordinate();
                            if let Some(id) = invalid {
                                let _focus = document::eval(
                                    &format!("document.getElementById('state-{id}')?.focus()"),
                                );
                            } else {
                                edit(|d| d.flush_inspector());
                            }
                        },
                    }
                    Button {
                        label: l.t(T::Remove),
                        icon: Glyph::Delete,
                        danger: true,
                        onclick: move |_| edit(|d| d.delete_selection()),
                    }
                }
            } else {
                p { class: "muted", {l.t(T::SelectHint)} }
            }
            if let jauto_core::Automaton::Turing(machine) = &d.automaton {
                label { class: "field",
                    span { {l.t(T::TapeCount)} }
                    select {
                        aria_label: l.t(T::TapeCount),
                        value: "{machine.tapes}",
                        onchange: move |e| {
                            if let Ok(count) = e.value().parse::<usize>() {
                                edit(|d| d.set_tapes(count));
                            }
                        },
                        for n in 1..=8 {
                            option { value: "{n}", "{n}" }
                        }
                    }
                }
            }
        }
    }
}
#[component]
fn SemanticPanel() -> Element {
    let ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let mut source = use_signal(String::new);
    let mut target = use_signal(String::new);
    let d = ui.document.read();
    let nodes = jauto_core::graph::states(&d.automaton);
    rsx! {
        details { class: "semantic-panel", onkeydown: input_keys,
            summary { {l.t(T::Accessible)} }
            div { class: "semantic-content",
                section { aria_label: l.t(T::States),
                    h3 { {l.t(T::States)} }
                    Button {
                        label: l.t(T::CreateState),
                        onclick: move |_| edit(|d| {
                            let count = jauto_core::graph::states(&d.automaton).len();
                            d.add_state(
                                160.0 + (count % 5) as f64 * 140.0,
                                180.0 + (count / 5) as f64 * 130.0,
                            )?;
                            Ok(())
                        }),
                    }
                    ul {
                        for node in nodes {
                            li {
                                button {
                                    onclick: {
                                        let id = node.id.clone();
                                        move |_| edit(|d| d.select(Some(Selection::State(id.clone()))))
                                    },
                                    "{node.name}"
                                }
                                span { class: "muted",
                                    {
                                        format!(
                                            " {} {}",
                                            if node.is_initial { l.t(T::Initial) } else { "" },
                                            if node.is_final { l.t(T::Final) } else { "" },
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
                section { aria_label: l.t(T::Links),
                    h3 { {l.t(T::Links)} }
                    label {
                        span { {l.t(T::From)} }
                        select {
                            aria_label: l.t(T::Source),
                            value: source(),
                            onchange: move |e| source.set(e.value()),
                            option { value: "", {l.t(T::Choose)} }
                            for n in nodes {
                                option { value: "{n.id}", "{n.name}" }
                            }
                        }
                    }
                    label {
                        span { {l.t(T::To)} }
                        select {
                            aria_label: l.t(T::Target),
                            value: target(),
                            onchange: move |e| target.set(e.value()),
                            option { value: "", {l.t(T::Choose)} }
                            for n in nodes {
                                option { value: "{n.id}", "{n.name}" }
                            }
                        }
                    }
                    Button {
                        label: l.t(T::CreateLink),
                        disabled: source.read().is_empty() || target.read().is_empty(),
                        onclick: move |_| {
                            let from = source();
                            let to = target();
                            edit(|d| {
                                d.add_transition(&from, &to)?;
                                Ok(())
                            });
                        },
                    }
                    ul {
                        for t in state::transitions(&d.automaton) {
                            li {
                                button {
                                    onclick: {
                                        let id = t["id"].as_str().unwrap_or_default().to_owned();
                                        move |_| edit(|d| d.select(Some(Selection::Transition(id.clone()))))
                                    },
                                    {
                                        format!(
                                            "{} → {}: {}",
                                            t["from"].as_str().unwrap_or_default(),
                                            t["to"].as_str().unwrap_or_default(),
                                            geometry::edge_label(&t),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
            p { role: "status", aria_live: "polite",
                {
                    l.counts(nodes.len(), state::transitions(&d.automaton).len())
                        .replace(" · ", ", ")
                }
            }
        }
    }
}
