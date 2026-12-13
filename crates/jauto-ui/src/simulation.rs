use crate::{
    EditorSignals,
    app::Button,
    editor::{Field, input_keys},
    state,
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
    let snapshot = sim.snapshot().cloned();
    let status = if sim.error.is_some() {
        "invalid".to_owned()
    } else {
        snapshot
            .as_ref()
            .and_then(|v| v["status"].as_str())
            .unwrap_or("idle")
            .into()
    };
    rsx! {section {class:"simulation",aria_label:"Simulation",
        div {class:"simulation-heading",h2 {"Simulation"}span {class:"status-badge",role:"status","{status}"}
            div {role:"tablist",aria_label:"Simulation mode",
                button {role:"tab",id:"single-tab",aria_selected:(!*batch.read()).to_string(),aria_controls:"single-panel",tabindex:if *batch.read(){"-1"}else{"0"},onclick:move |_|batch.set(false),onkeydown:move |e|{if e.key()==Key::ArrowRight{batch.set(true);spawn(async {let _=document::eval("document.getElementById('batch-tab').focus()").await;});}},"Single input"}
                button {role:"tab",id:"batch-tab",aria_selected:batch.read().to_string(),aria_controls:"batch-panel",tabindex:if *batch.read(){"0"}else{"-1"},onclick:move |_|batch.set(true),onkeydown:move |e|{if e.key()==Key::ArrowLeft{batch.set(false);spawn(async {let _=document::eval("document.getElementById('single-tab').focus()").await;});}},"Batch testing"}
            }
        }
        if *batch.read(){div {role:"tabpanel",id:"batch-panel",aria_labelledby:"batch-tab",
            label {class:"field",span {"Inputs — one word per line; an empty line is ε"}textarea {aria_label:"Batch inputs",rows:"4",value:"{sim.batch_input}",onkeydown:input_keys,oninput:move |e|ui.simulation.write().batch_input=e.value()}}
            Button {label:"Run batch",primary:true,disabled:*ui.busy.read(),onclick:move |_|{spawn(run_batch());}}
            if !sim.batch_results.is_empty(){table {class:"batch-results",caption {"Batch results"}thead {tr {th {"Input"}th {"Outcome"}th {"Reason"}}}tbody {for (index,result) in sim.batch_results.iter().enumerate(){tr {key:"{index}",td {{result["input"].as_str().filter(|s|!s.is_empty()).unwrap_or("ε")}}td {{result["outcome"].as_str().unwrap_or("invalid")}}td {{result["incompleteReason"].as_str().or_else(||result["message"].as_str()).unwrap_or_default()}}}}}}}
        }}else{div {role:"tabpanel",id:"single-panel",aria_labelledby:"single-tab",
            div {class:"simulation-input",
                Field {id:"simulation-input",label:"Input string",value:sim.input.clone(),oninput:move |value:String|{let mut s=ui.simulation.write();s.stop();s.input=value;}}
                label {class:"field",span {"Playback speed"}select {aria_label:"Playback speed",value:"{sim.speed}",onchange:move |e|{if let Ok(speed)=e.value().parse(){ui.simulation.write().speed=speed;}},for (value,label) in [(100,"Fast"),(300,"Medium"),(500,"Normal"),(1000,"Slow")] {option {value:"{value}","{label}"}}}}
            }
            div {class:"simulation-actions",
                Button {label:"Reset",onclick:move |_|start(ui)}
                Button {label:"Previous",disabled:sim.cursor==0,onclick:move |_|ui.simulation.write().previous()}
                Button {label:"Next step",disabled:!sim.trace.is_empty()&&!sim.can_next(),onclick:move |_|next(ui)}
                Button {label:if sim.playing{"Pause"}else{"Play"},primary:true,disabled:!sim.trace.is_empty()&&!sim.can_next(),onclick:move |_|{if ui.simulation.read().playing{ui.simulation.write().playing=false;}else{if ui.simulation.read().trace.is_empty(){start(ui);}let can=ui.simulation.read().can_next();ui.simulation.write().playing=can;}}}
                Button {label:"Stop",disabled:sim.trace.is_empty(),onclick:move |_|ui.simulation.write().stop()}
                span {class:"muted","Frame {sim.cursor} / {sim.trace.len().saturating_sub(1)}"}
            }
            if let Some(error)=&sim.error {p {role:"alert",class:"simulation-error","{error}"}}
            if let Some(snapshot)=snapshot {
                div {class:"configurations",
                    for (index,branch) in snapshot["configurations"].as_array().into_iter().flatten().enumerate(){
                        div {class:"configuration",key:"{index}",
                            if let Some(state)=branch["config"]["currentState"].as_str(){strong {"State {state}"}}else{strong {{format!("States {}",branch["config"]["activeStates"].as_array().map(|a|a.iter().map(text).collect::<Vec<_>>().join(", ")).unwrap_or_default())}}}
                            if let Some(remaining)=branch["config"]["remainingInput"].as_str(){span {class:"remaining-input",{format!("Remaining: {}",if remaining.is_empty(){"ε"}else{remaining})}}}
                            if let Some(stack)=branch["config"]["stack"].as_array(){div {class:"stack-view",aria_label:"Stack",span {"Stack (bottom → top)"}code {{stack.iter().map(text).collect::<Vec<_>>().join(" · ")}}}}
                            if let Some(tapes)=branch["config"]["tapes"].as_array(){for (t,tape) in tapes.iter().enumerate(){div {class:"tape-view",aria_label:format!("Tape {}",t+1),span {"Tape {t+1}"}div {class:"tape-cells",for (cell,symbol) in tape.as_array().into_iter().flatten().enumerate(){span {class:if branch["config"]["headPositions"][t].as_u64()==Some(cell as u64){"tape-cell head"}else{"tape-cell"},"{text(symbol)}"}}}}}}
                        }
                    }
                }
                if let Some(path)=snapshot["acceptingPath"].as_array(){p {class:"accepting-path",{format!("Accepting path: {}",if path.is_empty(){"ε".into()}else{path.iter().map(text).collect::<Vec<_>>().join(" → ")})}}}
            }
        }}
    }}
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
