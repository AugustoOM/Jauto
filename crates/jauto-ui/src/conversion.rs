use crate::{
    EditorSignals,
    app::{Button, edit},
    editor::input_keys,
};
use dioxus::prelude::*;
fn close_conversion(mut open: Signal<bool>) {
    spawn(async move {
        // Closing before unmount restores the browser's saved focus target.
        let _ = document::eval("document.getElementById('conversion-dialog')?.close()").await;
        open.set(false);
    });
}
#[component]
pub fn ConversionTools() -> Element {
    let ui = use_context::<EditorSignals>();
    let mut open = use_signal(|| false);
    let mut expression = use_signal(|| "a*b(a+b)".to_owned());
    let mut error = use_signal(String::new);
    if !matches!(ui.document.read().automaton, jauto_core::Automaton::Fa(_)) {
        return rsx! {};
    }
    rsx! {
        Button {label:"Conversions",onclick:move |_|{edit(|d|d.flush_inspector());error.set(String::new());open.set(true);}}
        if *open.read(){dialog {class:"modal",id:"conversion-dialog",aria_labelledby:"conversion-title",onmounted:move |_|{spawn(async {let _=document::eval("document.getElementById('conversion-dialog').showModal()").await;});},onkeydown:move |e|{e.stop_propagation();if e.key()==Key::Escape{e.prevent_default();close_conversion(open);}},
            h2 {id:"conversion-title","Regular language conversions"}p {"Replace the current graph with an equivalent machine. Every conversion can be undone."}
            div {class:"conversion-actions",
                Button {label:"NFA → DFA",onclick:move |_|{let result=convert(false);match result {Ok(())=>close_conversion(open),Err(e)=>error.set(e)}}}
                Button {label:"Minimize DFA",onclick:move |_|{let result=convert(true);match result {Ok(())=>close_conversion(open),Err(e)=>error.set(e)}}}
                Button {label:"FA → regex",onclick:move |_|{let machine=ui.document.read().automaton.clone();if let jauto_core::Automaton::Fa(a)=machine{match jauto_core::fa::finite_automaton_to_regular_expression(&a){Ok(re)=>expression.set(re),Err(e)=>error.set(e)}}}}
            }
            label {class:"field",span {"Regular expression"}textarea {id:"conversion-expression",aria_label:"Regular expression",rows:"3",value:expression(),onkeydown:input_keys,oninput:move |e|expression.set(e.value())}}
            p {class:"muted","JFLAP syntax: + union, * repetition, ! epsilon, parentheses and escaped symbols."}
            if !error.read().is_empty(){p {role:"alert",class:"simulation-error","{error}"}}
            div {class:"dialog-actions",
                Button {label:"Close conversion",onclick:move |_|close_conversion(open)}
                Button {label:"Regex → NFA",primary:true,onclick:move |_|{match jauto_core::regular::parse_regular_expression(&expression()){Ok(ast)=>{let mut a=jauto_core::regular::regular_expression_to_nfa(&ast);for (i,s) in a.states.iter_mut().enumerate(){s.x=140.0+(i%6) as f64*140.0;s.y=150.0+(i/6) as f64*130.0;}edit(|d|d.replace(jauto_core::Automaton::Fa(a),"Regex to NFA"));close_conversion(open);},Err(e)=>error.set(e.to_string())}}}
            }
        }}
    }
}
fn convert(minimize: bool) -> Result<(), String> {
    let mut ui = consume_context::<EditorSignals>();
    let machine = ui.document.read().automaton.clone();
    let jauto_core::Automaton::Fa(a) = machine else {
        return Err("Choose a finite automaton".into());
    };
    let machine = if minimize {
        jauto_core::fa::minimize_dfa(&a)?
    } else {
        jauto_core::fa::determinize(&a)?
    };
    ui.document.write().replace(
        jauto_core::Automaton::Fa(machine),
        if minimize {
            "Minimize DFA"
        } else {
            "NFA to DFA"
        },
    )
}
