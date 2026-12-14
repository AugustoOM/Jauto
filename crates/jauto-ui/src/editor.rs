use crate::{
    EditorSignals,
    app::{Button, edit},
    geometry::{self, Bounds, Point, RenderIndex, Viewport},
    state::{self, Selection, Tool},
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
#[component]
fn EdgeGlyph(shape: EdgeRef, selected: bool, executed: bool) -> Element {
    let edge = &shape.0;
    rsx! {g {class:if selected{"graph-edge selected"}else if executed{"graph-edge executed"}else{"graph-edge"},"data-edge-id":"{edge.id}",path {d:"{edge.path}",marker_end:"url(#live-arrow)"}text {x:"{edge.label_at.x}",y:"{edge.label_at.y}",text_anchor:"middle","xml:space":"preserve","{edge.label}"}}}
}

#[derive(Debug, Clone)]
enum Gesture {
    Move {
        id: String,
        client: Point,
        start: Point,
        end: Point,
    },
    Pan {
        client: Point,
        start: Viewport,
    },
    Link {
        from: String,
        end: Point,
    },
}
#[component]
pub fn EditorView() -> Element {
    let mut ui = use_context::<EditorSignals>();
    let mut inspector = use_signal(|| true);
    let d = ui.document.read();
    let count = jauto_core::graph::states(&d.automaton).len();
    let edges = state::transitions(&d.automaton).len();
    rsx! {main {class:"editor",
        div {class:"editor-toolbar",role:"toolbar",aria_label:"Graph tools",
            for (tool,label) in [(Tool::Select,"Select"),(Tool::AddState,"Add state"),(Tool::AddTransition,"Add transition"),(Tool::Delete,"Delete")] {Button {label,pressed:d.tool==tool,onclick:move |_|ui.document.write().tool=tool}}
            span {class:"toolbar-divider"}
            Button {label:"Undo",disabled:!d.history.commands.can_undo()&&!d.pending_edits(),onclick:move |_|edit(|d|d.undo())}
            Button {label:"Redo",disabled:!d.history.commands.can_redo(),onclick:move |_|edit(|d|d.redo())}
            Button {label:if *inspector.read(){"Hide inspector"}else{"Show inspector"},onclick:move |_|{edit(|d|d.flush_inspector());let value=!*inspector.read();inspector.set(value);}}
            Button {label:"Export PNG",onclick:move |_|{spawn(async move{edit(|d|d.flush_inspector());let machine=ui.document.read().automaton.clone();let name=ui.document.read().file_name.clone().unwrap_or_else(||"diagram".into());match geometry::diagram_png(&machine){Ok(bytes)=>{if let Err(e)=crate::platform::export(&bytes,&format!("{}.png",name.trim_end_matches(".jff"))).await{ui.message.set(Some(e.to_string()));}},Err(e)=>ui.message.set(Some(e))}});}}
            crate::conversion::ConversionTools {}
            span {class:"modifier-hint","{ui.held_modifier.read()}"}
            span {class:"graph-count","{count} states · {edges} transitions"}
        }
        for warning in &d.import_warnings {div {class:"warning",role:"status","{warning}"}}
        div {class:"workspace",
            Canvas {}
            if *inspector.read(){Inspector {}}
        }
        SemanticPanel {}
        crate::simulation::SimulationControls {}
    }}
}
#[component]
fn Canvas() -> Element {
    let ui = use_context::<EditorSignals>();
    let mut viewport = use_signal(Viewport::default);
    let mut gesture = use_signal(|| None::<Gesture>);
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
        if let Some(Gesture::Move { id, end, .. }) = &*gesture.read() {
            base.preview_move(id, *end)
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
    let snapshot = ui.simulation.read().snapshot().cloned();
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
    rsx! {section {class:"canvas-shell",aria_label:"Automaton diagram",
        div {class:"viewport-tools",
            Button {label:"Zoom out",onclick:move |_|{let (w,h)=*size.read();viewport.write().zoom_at(0.8,w/2.0,h/2.0);}}
            span {"{(view.zoom*100.0).round()}%"}
            Button {label:"Zoom in",onclick:move |_|{let (w,h)=*size.read();viewport.write().zoom_at(1.25,w/2.0,h/2.0);}}
            Button {label:"Fit diagram",onclick:move |_|{let (w,h)=*size.read();viewport.set(Viewport::fit(index.read().bounds,w,h));}}
        }
        svg {id:"automaton-canvas",class:"automaton-canvas",width:"100%",height:"100%",tabindex:"0",role:"img","aria-label":"Interactive automaton. Right-click to add a state. Shift-drag connects states.",
            onmounted:move |_|{let channel=resize_channel.clone();spawn(async move{
                let mut observer=document::eval(r#"
                    const canvas=document.getElementById('automaton-canvas');
                    const resize=new ResizeObserver(entries=>{
                        const {width,height}=entries[0].contentRect;
                        dioxus.send([width,height]);
                    });
                    resize.observe(canvas);
                    await dioxus.recv();
                    resize.disconnect();
                "#);
                *channel.borrow_mut()=Some(observer);
                while let Ok([width,height])=observer.recv::<[f64;2]>().await {
                    size.set((width,height));
                }
            });},
            oncontextmenu:move |e|e.prevent_default(),
            onkeydown:move |e|{if e.key()==Key::Character(" ".into()){e.prevent_default();space.set(true);}},onkeyup:move |_|space.set(false),
            onwheel:move |e|{e.prevent_default();let delta=e.delta().strip_units().y;let (w,h)=*size.read();viewport.write().zoom_at(if delta<0.0{1.1}else{1.0/1.1},w/2.0,h/2.0);},
            onpointerdown:move |e| {
                let p=e.element_coordinates();let client=e.client_coordinates();let world=viewport.read().world(p.x,p.y);let hit=index.read().hit_state(world).cloned();let edge=index.read().hit_edge(world).map(|e|e.id.clone());let button=e.trigger_button();let modifiers=e.modifiers();let tool=ui.document.read().tool;
                if button==Some(MouseButton::Secondary) {e.prevent_default();if modifiers.contains(Modifiers::CONTROL)||modifiers.contains(Modifiers::META){if let Some(s)=hit{edit(|d|{d.select(Some(Selection::State(s.id)))?;d.delete_selection()});}else if let Some(id)=edge{edit(|d|{d.select(Some(Selection::Transition(id)))?;d.delete_selection()});}}else{edit(|d|{d.add_state(world.x,world.y)?;Ok(())});}return}
                if button==Some(MouseButton::Auxiliary)||*space.read(){e.prevent_default();gesture.set(Some(Gesture::Pan{client:Point{x:client.x,y:client.y},start:*viewport.read()}));}
                else if tool==Tool::AddState{edit(|d|{d.add_state(world.x,world.y)?;Ok(())});}
                else if let Some(s)=hit {
                    if tool==Tool::Delete {edit(|d|{d.select(Some(Selection::State(s.id)))?;d.delete_selection()});}
                    else if tool==Tool::AddTransition||modifiers.contains(Modifiers::SHIFT){gesture.set(Some(Gesture::Link{from:s.id,end:world}));}
                    else{edit(|d|d.select(Some(Selection::State(s.id.clone()))));gesture.set(Some(Gesture::Move{id:s.id,client:Point{x:client.x,y:client.y},start:Point{x:s.x,y:s.y},end:Point{x:s.x,y:s.y}}));}
                }else if let Some(id)=edge{edit(|d|{d.select(Some(Selection::Transition(id)))?;if tool==Tool::Delete{d.delete_selection()?;}Ok(())});}else{edit(|d|d.select(None));}
                if gesture.read().is_some(){let pointer=e.pointer_id();spawn(async move{let _=document::eval(&format!("document.getElementById('automaton-canvas')?.setPointerCapture({pointer})")).await;});}
            },
            onpointermove:move |e| {let client=e.client_coordinates();let local=e.element_coordinates();let current=gesture.read().clone();match current{Some(Gesture::Move{id,client:start_client,start,..})=>{let zoom=viewport.read().zoom;gesture.set(Some(Gesture::Move{id,client:start_client,start,end:Point{x:start.x+(client.x-start_client.x)/zoom,y:start.y+(client.y-start_client.y)/zoom}}));},Some(Gesture::Pan{client:start,start:old})=>viewport.set(Viewport{x:old.x+client.x-start.x,y:old.y+client.y-start.y,zoom:old.zoom}),Some(Gesture::Link{from,..})=>gesture.set(Some(Gesture::Link{from,end:viewport.read().world(local.x,local.y)})),None=>{}}},
            onpointerup:move |e| {let current=gesture.read().clone();match current{Some(Gesture::Move{id,start,end,..})=>{if (start.x-end.x).abs()+(start.y-end.y).abs()>0.1 {edit(|d|d.move_state(&id,end.x,end.y));}},Some(Gesture::Link{from,end})=>{if let Some(target)=index.read().hit_state(end).map(|s|s.id.clone()){edit(|d|{d.add_transition(&from,&target)?;Ok(())});}},_=>{}}gesture.set(None);let pointer=e.pointer_id();spawn(async move{let _=document::eval(&format!("const c=document.getElementById('automaton-canvas');if(c?.hasPointerCapture({pointer}))c.releasePointerCapture({pointer});")).await;});},
            onpointercancel:move |_|gesture.set(None),
            defs {marker {id:"live-arrow",view_box:"0 0 10 10",ref_x:"9",ref_y:"5",marker_width:"7",marker_height:"7",orient:"auto-start-reverse",path {d:"M0 0L10 5L0 10Z"}}}
            g {transform:"translate({view.x} {view.y}) scale({view.zoom})",
                for edge in edges {EdgeGlyph {key:"{edge.id}",shape:EdgeRef(edge.clone()),selected:matches!(&selection,Some(Selection::Transition(id)) if id==&edge.id),executed:executed.contains(edge.id.as_str())}}
                for node in nodes {g {key:"{node.id}",class:if matches!(&selection,Some(Selection::State(id)) if id==&node.id){"graph-node selected"}else if active.contains(&node.id){"graph-node active"}else{"graph-node"},"data-state-id":"{node.id}",transform:"translate({node.x} {node.y})",
                    if node.is_initial{path {class:"initial-arrow",d:"M -65 0 H -31",marker_end:"url(#live-arrow)"}}
                    circle {r:"28"}
                    if node.is_final{circle {class:"final-ring",r:"23"}}
                    text {text_anchor:"middle",dominant_baseline:"central","xml:space":"preserve","{node.name}"}
                }}
                for (text,p) in &base.notes {text {class:"diagram-note",x:"{p.x}",y:"{p.y}","xml:space":"preserve","{text}"}}
                if let Some(Gesture::Link{from,end})=&*gesture.read(){if let Some(s)=base.nodes.iter().find(|s|s.id==*from){path {class:"connection-preview",d:"M {s.x} {s.y} L {end.x} {end.y}"}}}
            }
        }
        if base.nodes.is_empty(){div {class:"empty-canvas",h2 {"Your machine starts here"}p {"Create states and connect them with transitions."}Button {label:"Add state",onclick:move |_|edit(|d|{d.add_state(160.0,180.0)?;Ok(())})}}}
        div {class:"canvas-hint","Right-click: state · Shift-drag: connect · Space-drag: pan"}
    }}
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
        label {class:"field",r#for:"{id}",
            span {"{label}"}
            input {id,r#type:if numeric{"number"}else{"text"},step:"any",value,onkeydown:input_keys,
                oninput:move |e|oninput.call(e.value()),
                onmounted:move |_|{if focus{let id=serde_json::to_string(&focus_id).unwrap_or_default();spawn(async move {let _=document::eval(&format!("const e=document.getElementById({id});e?.focus();e?.select();")).await;});}}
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
fn Inspector() -> Element {
    let mut ui = use_context::<EditorSignals>();
    let d = ui.document.read();
    let draft = d.draft.clone();
    rsx! {aside {class:"inspector",aria_label:"Inspector",onkeydown:input_keys,
        h2 {"Inspector"}
        if let Some(draft)=draft {
            div {class:"inspector-kind",match &draft.selection{Selection::State(_)=>"STATE",Selection::Transition(_)=>"TRANSITION"}}
            match &draft.selection {
                Selection::State(_)=>rsx!{
                    Field {key:"name-{d.focus_nonce}",id:"state-name",label:"Name",value:draft.props["name"].as_str().unwrap_or_default().to_owned(),focus:true,oninput:move |v|draft_value(ui,"name",json!(v))}
                    div {class:"coordinate-fields",for (key,label) in [("x","X"),("y","Y")] {Field {id:format!("state-{key}"),label,value:draft.props[key].to_string(),numeric:true,oninput:move |v:String|{if let Ok(value)=v.parse::<f64>() && value.is_finite(){draft_value(ui,key,json!(value));}}}}}
                    for (key,label) in [("isInitial","Initial state"),("isFinal","Final state")] {label {class:"check-field",input {r#type:"checkbox",checked:draft.props[key]==true,onchange:move |e|draft_value(ui,key,json!(e.checked()))}"{label}"}}
                },
                Selection::Transition(_)=>rsx!{
                    p {class:"transition-endpoints",{format!("{} → {}",draft.props["from"].as_str().unwrap_or_default(),draft.props["to"].as_str().unwrap_or_default())}}
                    if let Some(actions)=draft.props["tapeActions"].as_array(){
                        for (index,action) in actions.iter().enumerate(){fieldset {legend {"Tape {index+1}"}for (key,label) in [("read","Read"),("write","Write"),("move","Move (L/R/S)")] {
                            Field {key:"tape-{index}-{key}-{d.focus_nonce}",id:format!("tape-{index}-{key}"),label,value:action[key].as_str().unwrap_or_default().to_owned(),focus:index==0&&key=="read",oninput:move |v:String|{if key=="move"&&!matches!(v.as_str(),"L"|"R"|"S"){return}let mut doc=ui.document.write();if let Some(draft)=&mut doc.draft{draft.props["tapeActions"][index][key]=json!(v);if index==0{draft.props[key]=draft.props["tapeActions"][0][key].clone();}}}}
                        }}}
                    }else{
                        for (key,label) in [("read","Read"),("pop","Pop"),("push","Push"),("write","Write"),("move","Move (L/R/S)")].into_iter().filter(|(key,_)|draft.props.get(*key).is_some()) {
                            Field {key:"field-{key}-{d.focus_nonce}",id:format!("transition-{key}"),label,value:draft.props[key].as_str().unwrap_or_default().to_owned(),focus:key=="read",oninput:move |v:String|{if key!="move"||matches!(v.as_str(),"L"|"R"|"S"){draft_value(ui,key,json!(v));}}}
                        }
                    }
                    p {class:"field-hint","Empty read means ε; an empty Turing symbol means blank."}
                },
            }
            div {class:"inspector-actions",Button {label:"Apply changes",primary:true,disabled:!d.pending_edits(),onclick:move |_|edit(|d|d.flush_inspector())}Button {label:"Delete selected",onclick:move |_|edit(|d|d.delete_selection())}}
        }else{p {class:"muted","Select a state or a transition to edit it."}}
        if let jauto_core::Automaton::Turing(machine)=&d.automaton{label {class:"field",span {"Number of tapes"}select {aria_label:"Number of tapes",value:"{machine.tapes}",onchange:move |e|{if let Ok(count)=e.value().parse::<usize>(){edit(|d|d.set_tapes(count));}},for n in 1..=8{option {value:"{n}","{n}"}}}}}
    }}
}
#[component]
fn SemanticPanel() -> Element {
    let ui = use_context::<EditorSignals>();
    let mut source = use_signal(String::new);
    let mut target = use_signal(String::new);
    let d = ui.document.read();
    let nodes = jauto_core::graph::states(&d.automaton);
    rsx! {details {class:"semantic-panel",onkeydown:input_keys,summary {"Accessible graph editor"}
        div {class:"semantic-content",
            section {aria_label:"States",h3 {"States"}Button {label:"Create state",onclick:move |_|edit(|d|{let count=jauto_core::graph::states(&d.automaton).len();d.add_state(160.0+(count%5) as f64*140.0,180.0+(count/5) as f64*130.0)?;Ok(())})}
                ul {for node in nodes {li {button {onclick:{let id=node.id.clone();move |_|edit(|d|d.select(Some(Selection::State(id.clone()))))},"{node.name}"}span {class:"muted",{format!("{}{}",if node.is_initial{" initial"}else{""},if node.is_final{" final"}else{""})}}}}}
            }
            section {aria_label:"Transitions",h3 {"Transitions"}
                label {span {"From"}select {aria_label:"Transition source",value:source(),onchange:move |e|source.set(e.value()),option {value:"","Choose state"}for n in nodes{option {value:"{n.id}","{n.name}"}}}}
                label {span {"To"}select {aria_label:"Transition target",value:target(),onchange:move |e|target.set(e.value()),option {value:"","Choose state"}for n in nodes{option {value:"{n.id}","{n.name}"}}}}
                Button {label:"Create transition",disabled:source.read().is_empty()||target.read().is_empty(),onclick:move |_|{let from=source();let to=target();edit(|d|{d.add_transition(&from,&to)?;Ok(())});}}
                ul {for t in state::transitions(&d.automaton){li {button {onclick:{let id=t["id"].as_str().unwrap_or_default().to_owned();move |_|edit(|d|d.select(Some(Selection::Transition(id.clone()))))},{format!("{} → {}: {}",t["from"].as_str().unwrap_or_default(),t["to"].as_str().unwrap_or_default(),geometry::edge_label(&t))}}}}}
            }
        }
        p {role:"status",aria_live:"polite","{nodes.len()} states, {state::transitions(&d.automaton).len()} transitions"}
    }}
}
