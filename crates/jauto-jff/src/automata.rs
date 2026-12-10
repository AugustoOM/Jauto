use super::{
    core,
    error::{JffError, Result},
    tree::parse_tree,
    xml::*,
};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
pub const HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n<!--Created with Jauto.-->\n<structure>";
#[derive(Debug, Default, Clone)]
pub struct ParseSession {
    pub fa: u64,
    pub pda: u64,
    pub tm: u64,
}
impl ParseSession {
    fn next(&mut self, kind: &str) -> String {
        let (prefix, counter) = match kind {
            "fa" => ("fa", &mut self.fa),
            "pda" => ("pda", &mut self.pda),
            _ => ("tm", &mut self.tm),
        };
        let id = format!("jff_{prefix}_t{counter}");
        *counter += 1;
        id
    }
}
pub fn text(node: &Map<String, Value>, key: &str) -> Result<String> {
    xml_text(node.get(key), key, "")
}
pub fn states(node: &Map<String, Value>) -> Result<Vec<Value>> {
    xml_elements(node.get("state"),"state")?.into_iter().map(|s|{
  check_keys(&s,&["@_id","@_name","x","y","initial","final","label"],"state")?;
  let id=trim(&xml_text(s.get("@_id"),"state id","")?).to_owned();if id.is_empty(){return Err(JffError::parse("State missing id attribute"));}
  let mut state=json!({"id":id,"name":xml_text(s.get("@_name"),"state name",&format!("q{id}"))?,"x":number_value(xml_number(s.get("x"),"x",0.0)?),"y":number_value(xml_number(s.get("y"),"y",0.0)?),"isInitial":s.contains_key("initial"),"isFinal":s.contains_key("final")});
  if let Some(label)=s.get("label").filter(|v|!v.is_null()){state["label"]=json!(xml_text(Some(label),"label","")?);}Ok(state)
 }).collect()
}
fn tape_values(value: Option<&Value>, tag: &str, count: usize) -> Result<Vec<String>> {
    let entries: Vec<Option<&Value>> = match value {
        Some(Value::Array(xs)) => xs.iter().map(Some).collect(),
        other => vec![other],
    };
    let mut result = vec![String::new(); count];
    let mut seen = HashSet::new();
    for entry in &entries {
        if undefined(*entry) || entry.is_some_and(Value::is_string) {
            if entries.len() > 1 || count > 1 {
                return Err(JffError::parse(format!("<{tag}> must identify its tape")));
            }
            result[0] = xml_text(*entry, tag, "")?;
            seen.insert(0);
            continue;
        }
        let node = xml_node(*entry, tag)?;
        check_keys(&node, &["@_tape", "#text"], tag)?;
        let tape = parse_number(&xml_text(node.get("@_tape"), "tape", "1")?) - 1.0;
        if !tape.is_finite()
            || tape.fract() != 0.0
            || tape < 0.0
            || tape >= count as f64
            || !seen.insert(tape as usize)
        {
            return Err(JffError::parse(format!(
                "Invalid or duplicate tape number on <{tag}>"
            )));
        }
        result[tape as usize] = xml_text(node.get("#text"), tag, "")?;
    }
    if seen.len() != count {
        return Err(JffError::parse(format!(
            "TM transition must define <{tag}> for every tape"
        )));
    }
    Ok(result)
}
fn structure_errors(value: &Value) -> Result<Vec<String>> {
    let model: core::models::Automaton = serde_json::from_value(value.clone())
        .map_err(|e| JffError::serialize(format!("Invalid automaton data: {e}")))?;
    Ok(core::validation::validate_structure(&model)
        .into_iter()
        .map(|d| d.message)
        .collect())
}
pub fn parse_automaton(xml: &str, session: &mut ParseSession) -> Result<Value> {
    let root = parse_tree(xml, &["state", "transition", "note"], true)?;
    check_keys(&root, &["?xml", "structure"], "document")?;
    if !root.contains_key("structure") {
        return Err(JffError::parse("Missing <structure> root element"));
    }
    let structure = xml_node(root.get("structure"), "structure")?;
    let kind = trim(&text(&structure, "type")?).to_owned();
    if kind.is_empty() {
        return Err(JffError::parse("Missing <type> element"));
    }
    if !["fa", "pda", "turing"].contains(&kind.as_str()) {
        return Err(JffError::parse(format!(
            "Unsupported automaton type: \"{kind}\""
        )));
    }
    check_keys(
        &structure,
        &["type", "tapes", "automaton", "state", "transition", "note"],
        "structure",
    )?;
    let nested = structure.contains_key("automaton");
    if nested
        && ["state", "transition", "note"]
            .iter()
            .any(|k| structure.contains_key(*k))
    {
        return Err(JffError::parse(
            "Mixed nested and legacy automaton structures are not supported",
        ));
    }
    let node = if nested {
        xml_node(structure.get("automaton"), "automaton")?
    } else {
        structure.clone()
    };
    check_keys(
        &node,
        if nested {
            &["tapes", "state", "transition", "note"]
        } else {
            &["type", "tapes", "state", "transition", "note"]
        },
        "automaton",
    )?;
    if kind != "turing" && (structure.contains_key("tapes") || node.contains_key("tapes")) {
        return Err(JffError::parse(
            "Tape declarations are only supported for Turing machines",
        ));
    }
    let tapes = xml_number(
        structure.get("tapes").or_else(|| node.get("tapes")),
        "tapes",
        1.0,
    )?;
    if tapes.fract() != 0.0 || !(1.0..=8.0).contains(&tapes) {
        return Err(JffError::parse("Tape count must be between 1 and 8"));
    }
    let states = states(&node)?;
    let notes:Vec<Value>=xml_elements(node.get("note"),"note")?.into_iter().map(|n|{check_keys(&n,&["text","x","y"],"note")?;Ok(json!({"text":text(&n,"text")?,"x":number_value(xml_number(n.get("x"),"x",0.0)?),"y":number_value(xml_number(n.get("y"),"y",0.0)?)}))}).collect::<Result<_>>()?;
    let transitions = xml_elements(node.get("transition"), "transition")?
        .into_iter()
        .map(|t| {
            let (context, allowed): (&str, &[&str]) = match kind.as_str() {
                "fa" => (
                    "FA transition",
                    &["from", "to", "read", "controlx", "controly"],
                ),
                "pda" => (
                    "PDA transition",
                    &["from", "to", "read", "pop", "push", "controlx", "controly"],
                ),
                _ => (
                    "TM transition",
                    &[
                        "from", "to", "read", "write", "move", "controlx", "controly",
                    ],
                ),
            };
            check_keys(&t, allowed, context)?;
            let from = trim(&text(&t, "from")?).to_owned();
            let to = trim(&text(&t, "to")?).to_owned();
            let mut edge = Map::new();
            edge.insert("from".into(), json!(from));
            edge.insert("to".into(), json!(to));
            if kind == "turing" {
                let reads = tape_values(t.get("read"), "read", tapes as usize)?;
                let writes = tape_values(t.get("write"), "write", tapes as usize)?;
                let moves = tape_values(t.get("move"), "move", tapes as usize)?;
                let mut actions = vec![];
                for i in 0..tapes as usize {
                    let movement = trim(&moves[i]);
                    if !["L", "R", "S"].contains(&movement) {
                        return Err(JffError::parse("TM movement must be L, R or S"));
                    }
                    actions.push(json!({"read":reads[i],"write":writes[i],"move":movement}));
                }
                edge.extend(
                    actions[0]
                        .as_object()
                        .cloned()
                        .ok_or_else(|| JffError::parse("Missing primary tape action"))?,
                );
                if tapes > 1.0 {
                    edge.insert("tapeActions".into(), json!(actions));
                }
            } else {
                edge.insert("read".into(), json!(text(&t, "read")?));
                if kind == "pda" {
                    edge.insert("pop".into(), json!(text(&t, "pop")?));
                    edge.insert("push".into(), json!(text(&t, "push")?));
                }
            }
            edge.insert("id".into(), json!(session.next(&kind)));
            edge.extend(parse_layout(&t)?);
            Ok(Value::Object(edge))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut automaton = json!({"kind":kind,"states":states,"transitions":transitions});
    if kind == "turing" {
        automaton["tapes"] = number_value(tapes);
    }
    if !notes.is_empty() {
        automaton["meta"] = json!({"notes":notes});
    }
    let errors = structure_errors(&automaton)?;
    if !errors.is_empty() {
        return Err(JffError::parse(errors.join("; ")));
    }
    let warnings = if states.iter().any(|s| s["isInitial"] == true) {
        vec![]
    } else {
        vec![json!({"message":"No initial state found; set one before simulation"})]
    };
    Ok(json!({"automaton":automaton,"warnings":warnings}))
}
pub fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| JffError::serialize(format!("Invalid document field {key}")))
}
pub fn string<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| JffError::serialize(format!("Invalid document field {key}")))
}
pub fn escaped(value: &Value, key: &str) -> Result<String> {
    escape_xml(string(value, key)?)
}
pub fn numeric(value: &Value, key: &str) -> String {
    number_text(number(&value[key]))
}
fn id_map(states: &[Value]) -> Result<HashMap<String, String>> {
    let mut ids = HashMap::new();
    let mut used = HashSet::new();
    for s in states {
        let id = string(s, "id")?;
        if (id == "0"
            || (!id.starts_with('0') && id.bytes().all(|b| b.is_ascii_digit()) && !id.is_empty()))
            && parse_number(id) <= 2_147_483_647.0
        {
            ids.insert(id.into(), id.into());
            used.insert(id.to_owned());
        }
    }
    let mut next = 0;
    for s in states {
        let id = string(s, "id")?;
        if ids.contains_key(id) {
            continue;
        }
        while used.contains(&next.to_string()) {
            next += 1;
        }
        let mapped = next.to_string();
        ids.insert(id.into(), mapped.clone());
        used.insert(mapped);
        next += 1;
    }
    Ok(ids)
}
pub fn serialize_automaton(a: &Value) -> Result<String> {
    let errors = structure_errors(a)?;
    if !errors.is_empty() {
        return Err(JffError::serialize(errors.join("; ")));
    }
    let states = array(a, "states")?;
    let edges = array(a, "transitions")?;
    let ids = id_map(states)?;
    let kind = string(a, "kind")?;
    let mut lines = vec![HEADER.into(), format!("\t<type>{kind}</type>")];
    if kind == "turing" {
        lines.push(format!("\t<tapes>{}</tapes>", numeric(a, "tapes")));
    }
    lines.push("\t<automaton>".into());
    for s in states {
        let id = &ids[string(s, "id")?];
        let name = string(s, "name")?;
        let name_attr = if name.is_empty() {
            String::new()
        } else {
            format!(" name=\"{}\"", escape_xml(name)?)
        };
        lines.push(format!("\t\t<state id=\"{}\"{name_attr}>", escape_xml(id)?));
        lines.push(format!("\t\t\t<x>{}</x>", numeric(s, "x")));
        lines.push(format!("\t\t\t<y>{}</y>", numeric(s, "y")));
        if let Some(label) = s
            .get("label")
            .filter(|v| !v.is_null() && !undefined(Some(v)))
        {
            lines.push(format!(
                "\t\t\t<label>{}</label>",
                escape_xml(
                    label
                        .as_str()
                        .ok_or_else(|| JffError::serialize("Invalid state label"))?
                )?
            ));
        }
        if s["isInitial"] == true {
            lines.push("\t\t\t<initial/>".into());
        }
        if s["isFinal"] == true {
            lines.push("\t\t\t<final/>".into());
        }
        lines.push("\t\t</state>".into());
    }
    for t in edges {
        lines.push("\t\t<transition>".into());
        for key in ["from", "to"] {
            lines.push(format!(
                "\t\t\t<{key}>{}</{key}>",
                escape_xml(&ids[string(t, key)?])?
            ));
        }
        if kind == "turing" {
            let actions = t
                .get("tapeActions")
                .and_then(Value::as_array)
                .map_or_else(|| vec![t], |xs| xs.iter().collect());
            let count = number(&a["tapes"]);
            if actions.len() as f64 != count {
                return Err(JffError::serialize(
                    "TM transition action count must match tape count",
                ));
            }
            for (i, action) in actions.iter().enumerate() {
                let attr = if count > 1.0 {
                    format!(" tape=\"{}\"", i + 1)
                } else {
                    String::new()
                };
                for tag in ["read", "write", "move"] {
                    lines.push(format!(
                        "\t\t\t<{tag}{attr}>{}</{tag}>",
                        escaped(action, tag)?
                    ));
                }
            }
        } else {
            for tag in if kind == "pda" {
                vec!["read", "pop", "push"]
            } else {
                vec!["read"]
            } {
                lines.push(format!("\t\t\t<{tag}>{}</{tag}>", escaped(t, tag)?));
            }
        }
        let layout = serialize_layout(
            t.as_object()
                .ok_or_else(|| JffError::serialize("Invalid transition"))?,
        )?;
        for line in layout.lines() {
            lines.push(line.into());
        }
        lines.push("\t\t</transition>".into());
    }
    if let Some(notes) = a
        .get("meta")
        .and_then(|m| m.get("notes"))
        .and_then(Value::as_array)
    {
        for note in notes {
            if !number(&note["x"]).is_finite() || !number(&note["y"]).is_finite() {
                return Err(JffError::serialize("Note coordinates must be finite"));
            }
            lines.push(format!(
                "\t\t<note><text>{}</text><x>{}</x><y>{}</y></note>",
                escaped(note, "text")?,
                numeric(note, "x"),
                numeric(note, "y")
            ));
        }
    }
    lines.push("\t</automaton>".into());
    lines.push("</structure>".into());
    Ok(lines.join("\n"))
}
