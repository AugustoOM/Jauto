use crate::{
    EditorSignals,
    app::Button,
    editor::{Field, input_keys},
    state,
};
use crate::{
    i18n::Text as T,
    icons::{Glyph, Icon},
};
use dioxus::prelude::*;
use serde_json::{Value, json};

pub async fn delay(ms: u32) {
    #[cfg(target_arch = "wasm32")]
    gloo_timers::future::TimeoutFuture::new(ms).await;
    #[cfg(not(target_arch = "wasm32"))]
    tokio::time::sleep(std::time::Duration::from_millis(ms.into())).await;
}
fn prepare(ui: &mut EditorSignals) -> Option<jauto_core::Automaton> {
    let result = ui.document.write().flush_inspector();
    if let Err(e) = result {
        ui.message.set(Some(e));
        return None;
    }
    let machine = ui.document.read().automaton.clone();
    ui.simulation.write().invalidate_if_changed(&machine);
    Some(machine)
}
fn start(mut ui: EditorSignals) {
    if let Some(machine) = prepare(&mut ui)
        && let Err(e) = ui.simulation.write().start(&machine)
    {
        ui.message.set(Some(e));
    }
}
fn next(mut ui: EditorSignals) {
    if prepare(&mut ui).is_none() {
        return;
    }
    if ui.simulation.read().trace.is_empty() {
        start(ui);
    } else {
        ui.simulation.write().next();
    }
}
fn text(value: &Value) -> String {
    value
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| "�".into())
}
#[component]
pub fn SimulationControls() -> Element {
    let mut ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let mut collapsed = use_signal(|| false);
    let mut batch = use_signal(|| false);
    use_future(move || async move {
        let mut elapsed = 0;
        loop {
            delay(50).await;
            let playing = ui.simulation.read().playing;
            if !playing {
                elapsed = 0;
                continue;
            }
            elapsed += 50;
            if elapsed >= ui.simulation.read().speed {
                elapsed = 0;
                next(ui);
            }
        }
    });
    let sim = ui.simulation.read();
    let snapshot = sim.snapshot();
    let doc = ui.document.read();
    let status = if sim.error.is_some() {
        "invalid".to_owned()
    } else {
        snapshot
            .as_ref()
            .and_then(|v| v["status"].as_str())
            .unwrap_or("idle")
            .into()
    };
    let playing = sim.playing;
    rsx! {
        section { class: "simulation", aria_label: l.t(T::Simulation),
            div { class: "simulation-heading",
                h2 {
                    button {
                        class: "button collapse",
                        aria_expanded: (!collapsed()).to_string(),
                        aria_controls: "sim-body",
                        onclick: move |_| collapsed.toggle(),
                        Icon { icon: if collapsed() { Glyph::Up } else { Glyph::Down } }
                        {l.t(T::Simulation)}
                    }
                }
                if !batch() {
                    span {
                        class: "status-badge",
                        role: "status",
                        "data-outcome": "{status}",
                        if status == "accepted" {
                            Icon { icon: Glyph::Check }
                        }
                        if status == "rejected" || status == "invalid" {
                            Icon { icon: Glyph::Alert }
                        }
                        {l.message(&status)}
                    }
                }
                if !collapsed() {
                    div {
                        role: "tablist",
                        aria_label: l.t(T::Mode),
                        onkeydown: move |e| {
                            let next = match e.key() {
                                Key::ArrowLeft | Key::ArrowRight => !batch(),
                                Key::Home => false,
                                Key::End => true,
                                _ => return,
                            };
                            e.prevent_default();
                            if next {
                                ui.simulation.write().playing = false;
                            }
                            batch.set(next);
                            let id = if next { "batch-tab" } else { "single-tab" };
                            spawn(async move {
                                let _ = document::eval(&format!("document.getElementById('{id}').focus()"))
                                    .await;
                            });
                        },
                        button {
                            role: "tab",
                            id: "single-tab",
                            aria_selected: (!batch()).to_string(),
                            aria_controls: "single-panel",
                            tabindex: if batch() { "-1" } else { "0" },
                            onclick: move |_| batch.set(false),
                            {l.t(T::Single)}
                        }
                        button {
                            role: "tab",
                            id: "batch-tab",
                            aria_selected: batch().to_string(),
                            aria_controls: "batch-panel",
                            tabindex: if batch() { "0" } else { "-1" },
                            onclick: move |_| {
                                ui.simulation.write().playing = false;
                                batch.set(true);
                            },
                            {l.t(T::Batch)}
                        }
                    }
                } else if playing {
                    Button {
                        label: l.t(T::Pause),
                        icon: Glyph::Pause,
                        onclick: move |_| ui.simulation.write().playing = false,
                    }
                }
            }
            div { id: "sim-body", hidden: collapsed(),
                if *batch.read() {
                    div {
                        role: "tabpanel",
                        id: "batch-panel",
                        aria_labelledby: "batch-tab",
                        label { class: "field",
                            span { {l.t(T::BatchInfo)} }
                            textarea {
                                aria_label: l.t(T::Inputs),
                                rows: "4",
                                value: "{sim.batch_input}",
                                onkeydown: input_keys,
                                oninput: move |e| ui.simulation.write().batch_input = e.value(),
                            }
                        }
                        Button {
                            label: l.t(T::RunBatch),
                            icon: Glyph::Play,
                            primary: true,
                            disabled: *ui.busy.read(),
                            onclick: move |_| {
                                spawn(run_batch());
                            },
                        }
                        if !sim.batch_results.is_empty() {
                            table { class: "batch-results",
                                caption { {l.t(T::Results)} }
                                thead {
                                    tr {
                                        th { {l.t(T::Input)} }
                                        th { {l.t(T::Outcome)} }
                                        th { {l.t(T::Reason)} }
                                    }
                                }
                                tbody {
                                    for (index, result) in sim.batch_results.iter().enumerate() {
                                        tr { key: "{index}",
                                            td {
                                                {result["input"].as_str().filter(|s| !s.is_empty()).unwrap_or("ε")}
                                            }
                                            td { "data-outcome": result["outcome"].as_str().unwrap_or("invalid"),
                                                {l.message(result["outcome"].as_str().unwrap_or("invalid"))}
                                            }
                                            td {
                                                {
                                                    l.message(
                                                        result["incompleteReason"]
                                                            .as_str()
                                                            .or_else(|| result["message"].as_str())
                                                            .unwrap_or_default(),
                                                    )
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    div {
                        role: "tabpanel",
                        id: "single-panel",
                        aria_labelledby: "single-tab",
                        div { class: "transport",
                            div { class: "simulation-input",
                                Field {
                                    id: "simulation-input",
                                    label: l.t(T::String),
                                    value: sim.input.clone(),
                                    oninput: move |value: String| {
                                        let mut s = ui.simulation.write();
                                        s.stop();
                                        s.input = value;
                                    },
                                }
                                label { class: "field",
                                    span { {l.t(T::Speed)} }
                                    select {
                                        aria_label: l.t(T::Speed),
                                        value: "{sim.speed}",
                                        onkeydown: input_keys,
                                        onchange: move |e| {
                                            if let Ok(speed) = e.value().parse() {
                                                ui.simulation.write().speed = speed;
                                            }
                                        },
                                        for (value, label) in [
                                            (100, l.t(T::Fast)),
                                            (300, l.t(T::Medium)),
                                            (500, l.t(T::Normal)),
                                            (1000, l.t(T::Slow)),
                                        ]
                                        {
                                            option { value: "{value}", "{label}" }
                                        }
                                    }
                                }
                            }
                            div { class: "simulation-actions",
                                Button {
                                    label: l.t(T::Reset),
                                    icon: Glyph::Reset,
                                    onclick: move |_| start(ui),
                                }
                                Button {
                                    label: l.t(T::Previous),
                                    icon: Glyph::Previous,
                                    disabled: sim.cursor == 0,
                                    onclick: move |_| ui.simulation.write().previous(),
                                }
                                Button {
                                    label: l.t(T::Next),
                                    icon: Glyph::Next,
                                    disabled: playing || (!sim.trace.is_empty() && !sim.can_next()),
                                    onclick: move |_| next(ui),
                                }
                                Button {
                                    label: l.t(if playing { T::Pause } else { T::Play }),
                                    icon: if playing { Glyph::Pause } else { Glyph::Play },
                                    primary: true,
                                    disabled: !sim.trace.is_empty() && !sim.can_next(),
                                    onclick: move |_| {
                                        if ui.simulation.read().playing {
                                            ui.simulation.write().playing = false;
                                        } else {
                                            if ui.simulation.read().trace.is_empty() {
                                                start(ui);
                                            }
                                            let can = ui.simulation.read().can_next();
                                            ui.simulation.write().playing = can;
                                        }
                                    },
                                }
                                Button {
                                    label: l.t(T::Stop),
                                    icon: Glyph::Stop,
                                    disabled: sim.trace.is_empty(),
                                    onclick: move |_| ui.simulation.write().stop(),
                                }
                                span { class: "muted",
                                    "{l.t(T::Frame)} {sim.cursor} / {sim.trace.len().saturating_sub(1)}"
                                }
                            }
                        }
                        if let Some(error) = &sim.error {
                            p { role: "alert", class: "simulation-error", {l.message(error)} }
                        }
                        if let Some(snapshot) = snapshot {
                            div { class: "configurations",
                                for (index, branch) in snapshot["configurations"].as_array().into_iter().flatten().enumerate() {
                                    div {
                                        class: "configuration",
                                        key: "{index}",
                                        if let Some(state) = branch["config"]["currentState"].as_str() {
                                            strong { "{l.t(T::State)} {doc.state_name(state)}" }
                                        } else {
                                            strong {
                                                {
                                                    let states=branch["config"]["activeStates"].as_array().into_iter()
                                                        .flatten().filter_map(Value::as_str)
                                                        .map(|id|doc.state_name(id)).collect::<Vec<_>>();
                                                    let label=l.t(if states.len()==1{T::State}else{T::States});
                                                    format!("{label} {}",states.join(", "))
                                                }
                                            }
                                        }
                                        if let Some(remaining) = branch["config"]["remainingInput"].as_str() {
                                            span { class: "remaining-input",
                                                {
                                                    format!(
                                                        "{} · {}",
                                                        l.t(T::Remaining),
                                                        if remaining.is_empty() { "ε" } else { remaining },
                                                    )
                                                }
                                            }
                                        }
                                        if let Some(stack) = branch["config"]["stack"].as_array() {
                                            div {
                                                class: "stack-view",
                                                aria_label: l.t(T::Stack),
                                                span { {l.t(T::StackOrder)} }
                                                code {
                                                    {stack.iter().map(text).collect::<Vec<_>>().join(" · ")}
                                                }
                                            }
                                        }
                                        if let Some(tapes) = branch["config"]["tapes"].as_array() {
                                            for (t, tape) in tapes.iter().enumerate() {
                                                div {
                                                    class: "tape-view",
                                                    aria_label: format!("{} {}", l.t(T::Tape), t + 1),
                                                    span { "{l.t(T::Tape)} {t+1}" }
                                                    div { class: "tape-cells",
                                                        for (cell, symbol) in tape.as_array().into_iter().flatten().enumerate() {
                                                            span { class: if branch["config"]["headPositions"][t].as_u64() == Some(cell as u64) { "tape-cell head" } else { "tape-cell" },
                                                                "{text(symbol)}"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if let Some(path) = snapshot["acceptingPath"].as_array() {
                                p { class: "accepting-path",
                                    {
                                        format!(
                                            "{} · {}",
                                            l.t(T::Path),
                                            if path.is_empty() {
                                                "ε".into()
                                            } else {
                                                path.iter().map(text).collect::<Vec<_>>().join(" → ")
                                            },
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
async fn run_batch() {
    let mut ui = consume_context::<EditorSignals>();
    let Some(machine) = prepare(&mut ui) else {
        return;
    };
    let signature = state::semantic_signature(&machine);
    let input = ui.simulation.read().batch_input.clone();
    let inputs = input
        .split('\n')
        .map(|s| s.trim_end_matches('\r').to_owned())
        .collect::<Vec<_>>();
    ui.simulation.write().batch_results.clear();
    ui.busy.set(true);
    let kind = match &machine {
        jauto_core::Automaton::Fa(_) => {
            if jauto_core::validation::is_deterministic(&machine) {
                jauto_simulator::BatchKind::Dfa
            } else {
                jauto_simulator::BatchKind::Nfa
            }
        }
        jauto_core::Automaton::Pda(_) => jauto_simulator::BatchKind::Pda,
        jauto_core::Automaton::Turing(_) => jauto_simulator::BatchKind::Tm,
    };
    for chunk in inputs.chunks(32) {
        let request = jauto_simulator::BatchRequest {
            kind,
            machine: json!(machine),
            inputs: chunk.to_vec(),
            max_steps: Some(json!(10000)),
            options: Default::default(),
        };
        let results = match jauto_simulator::run_batch(&request) {
            Ok(results) => results,
            Err(error) => chunk
                .iter()
                .map(|_| json!({"outcome":"invalid","message":error.to_string()}))
                .collect(),
        };
        for (input, mut result) in chunk.iter().zip(results) {
            result["input"] = json!(input);
            ui.simulation.write().batch_results.push(result);
        }
        delay(0).await;
        if state::semantic_signature(&ui.document.read().automaton) != signature {
            ui.simulation.write().batch_results.clear();
            ui.message
                .set(Some("The machine changed. Restart batch testing.".into()));
            break;
        }
    }
    ui.busy.set(false);
}
