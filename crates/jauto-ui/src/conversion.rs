use crate::{
    EditorSignals,
    app::{Button, edit},
    editor::input_keys,
};
use crate::{i18n::Text as T, icons::Glyph};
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
    let mut ui = use_context::<EditorSignals>();
    let l = (ui.language)();
    let mut open = use_signal(|| false);
    let mut expression = use_signal(|| "a*b(a+b)".to_owned());
    let mut error = use_signal(String::new);
    if !matches!(ui.document.read().automaton, jauto_core::Automaton::Fa(_)) {
        return rsx! {};
    }
    rsx! {
        Button {
            label: l.t(T::Conversions),
            icon: Glyph::Convert,
            onclick: move |_| {
                if let Err(err) = ui.document.write().flush_inspector() {
                    ui.message.set(Some(err));
                    return;
                }
                error.set(String::new());
                open.set(true);
            },
        }
        if *open.read() {
            dialog {
                class: "modal",
                id: "conversion-dialog",
                aria_labelledby: "conversion-title",
                onmounted: move |_| {
                    spawn(async {
                        let _ = document::eval(
                                "document.getElementById('conversion-dialog').showModal()",
                            )
                            .await;
                    });
                },
                onkeydown: move |e| {
                    e.stop_propagation();
                    if e.key() == Key::Escape {
                        e.prevent_default();
                        close_conversion(open);
                    }
                },
                h2 { id: "conversion-title", {l.t(T::ConvertTitle)} }
                p { {l.t(T::ConvertHint)} }
                div { class: "conversion-actions",
                    Button {
                        label: l.t(T::Determinize),
                        onclick: move |_| {
                            let result = convert(false);
                            match result {
                                Ok(()) => close_conversion(open),
                                Err(e) => error.set(e),
                            }
                        },
                    }
                    Button {
                        label: l.t(T::Minimize),
                        onclick: move |_| {
                            let result = convert(true);
                            match result {
                                Ok(()) => close_conversion(open),
                                Err(e) => error.set(e),
                            }
                        },
                    }
                    Button {
                        label: l.t(T::ToRegex),
                        onclick: move |_| {
                            let machine = ui.document.read().automaton.clone();
                            if let jauto_core::Automaton::Fa(a) = machine {
                                match jauto_core::fa::finite_automaton_to_regular_expression(&a) {
                                    Ok(re) => expression.set(re),
                                    Err(e) => error.set(e),
                                }
                            }
                        },
                    }
                }
                label { class: "field",
                    span { {l.t(T::Regex)} }
                    textarea {
                        id: "conversion-expression",
                        aria_label: l.t(T::Regex),
                        rows: "3",
                        value: expression(),
                        onkeydown: input_keys,
                        oninput: move |e| expression.set(e.value()),
                    }
                }
                p { class: "muted", {l.t(T::Syntax)} }
                if !error.read().is_empty() {
                    p { role: "alert", class: "simulation-error", {l.message(&error())} }
                }
                div { class: "dialog-actions",
                    Button {
                        label: l.t(T::CloseConversion),
                        onclick: move |_| close_conversion(open),
                    }
                    Button {
                        label: l.t(T::ToNfa),
                        primary: true,
                        onclick: move |_| {
                            match jauto_core::regular::parse_regular_expression(&expression()) {
                                Ok(ast) => {
                                    let mut a = jauto_core::regular::regular_expression_to_nfa(&ast);
                                    for (i, s) in a.states.iter_mut().enumerate() {
                                        s.x = 140.0 + (i % 6) as f64 * 140.0;
                                        s.y = 150.0 + (i / 6) as f64 * 130.0;
                                    }
                                    edit(|d| d.replace(jauto_core::Automaton::Fa(a), "Regex to NFA"));
                                    close_conversion(open);
                                }
                                Err(e) => error.set(e.to_string()),
                            }
                        },
                    }
                }
            }
        }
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
