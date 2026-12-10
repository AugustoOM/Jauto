use super::{
    automata::*,
    blocks::*,
    core,
    error::{JffError, Result},
    tree::parse_tree,
    xml::*,
};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
const PUMPING_FIELDS: &[&str] = &[
    "name",
    "first_player",
    "m",
    "w",
    "i",
    "xLength",
    "yLength",
    "uLength",
    "vLength",
    "attempt",
];
const CASE_FIELDS: &[&str] = &[
    "caseULength",
    "caseVLength",
    "caseXLength",
    "caseYLength",
    "caseI",
];
pub fn parse_document(xml: &str, session: &mut ParseSession) -> Result<Value> {
    let root = parse_tree(
        xml,
        &["production", "parameter", "case", "state", "transition"],
        true,
    )?;
    let structure = xml_node(root.get("structure"), "structure")?;
    let kind = trim(&text(&structure, "type")?).to_owned();
    if kind == "turing"
        && xml.match_indices("<block").any(|(at, _)| {
            xml[at + 6..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_')
        })
    {
        return parse_blocks(xml);
    }
    if ["fa", "pda", "turing"].contains(&kind.as_str()) {
        return Ok(parse_automaton(xml, session)?["automaton"].clone());
    }
    check_keys(&root, &["?xml", "structure"], "document")?;
    match kind.as_str() {
        "mealy" | "moore" => parse_transducer(&structure, &kind),
        "lsystem" => parse_lsystem(&structure),
        "regular pumping lemma" | "context-free pumping lemma" => parse_pumping(&structure, &kind),
        "grammar" => {
            check_keys(&structure, &["type", "production"], "grammar")?;
            let productions = xml_elements(structure.get("production"), "production")?
                .into_iter()
                .map(|p| {
                    check_keys(&p, &["left", "right"], "production")?;
                    let left = xml_text(p.get("left"), "production left", "")?;
                    if left.is_empty() {
                        return Err(JffError::parse(
                            "Grammar production left side cannot be empty",
                        ));
                    }
                    Ok(json!({"left":left,"right":xml_text(p.get("right"),"production right","")?}))
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(
                json!({"kind":"grammar","startSymbol":productions.first().map_or("S",|p|p["left"].as_str().unwrap_or("S")),"productions":productions}),
            )
        }
        "re" => {
            check_keys(&structure, &["type", "expression"], "regular expression")?;
            let expression = text(&structure, "expression")?;
            core::regular::parse_regular_expression(&expression)
                .map_err(|e| JffError::parse(e.to_string()))?;
            Ok(json!({"kind":"regular-expression","expression":expression}))
        }
        _ => Err(JffError::parse(format!(
            "Unsupported JFF document type: \"{kind}\""
        ))),
    }
}
fn parse_lsystem(node: &Map<String, Value>) -> Result<Value> {
    check_keys(
        node,
        &["type", "axiom", "production", "parameter"],
        "L-system",
    )?;
    let axiom = text(node, "axiom")?;
    if trim(&axiom).is_empty() {
        return Err(JffError::parse("L-system axiom cannot be empty"));
    }
    let productions = xml_elements(node.get("production"), "production")?
        .into_iter()
        .map(|p| {
            check_keys(&p, &["left", "right"], "L-system production")?;
            let left = xml_text(p.get("left"), "production left", "")?;
            if trim(&left).is_empty() {
                return Err(JffError::parse(
                    "L-system production left side cannot be empty",
                ));
            }
            let values: Vec<_> = match p.get("right") {
                Some(Value::Array(xs)) => xs.iter().collect(),
                None => vec![],
                Some(value) => vec![value],
            };
            let replacements = values
                .iter()
                .map(|v| xml_text(Some(v), "production right", ""))
                .collect::<Result<Vec<_>>>()?;
            Ok(json!({"left":left,"replacements":replacements}))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut parameters = Map::new();
    for p in xml_elements(node.get("parameter"), "parameter")? {
        check_keys(&p, &["name", "value"], "L-system parameter")?;
        let name = xml_text(p.get("name"), "parameter name", "")?;
        if !name.is_empty() {
            parameters.insert(
                name,
                json!(xml_text(p.get("value"), "parameter value", "")?),
            );
        }
    }
    let mut document = json!({"kind":"l-system","axiom":axiom,"productions":productions});
    if !parameters.is_empty() {
        document["parameters"] = Value::Object(parameters);
    }
    Ok(document)
}
fn parse_pumping(node: &Map<String, Value>, kind: &str) -> Result<Value> {
    let allowed: Vec<_> = ["type", "case"]
        .into_iter()
        .chain(PUMPING_FIELDS.iter().copied())
        .collect();
    check_keys(node, &allowed, "pumping lemma")?;
    let mut fields = Map::new();
    for field in PUMPING_FIELDS {
        if node.contains_key(*field) {
            fields.insert((*field).into(), json!(text(node, field)?));
        }
    }
    let cases = xml_elements(node.get("case"), "case")?
        .into_iter()
        .map(|c| {
            check_keys(&c, CASE_FIELDS, "pumping lemma case")?;
            let mut entry = Map::new();
            for field in CASE_FIELDS {
                if c.contains_key(*field) {
                    entry.insert((*field).into(), json!(text(&c, field)?));
                }
            }
            Ok(Value::Object(entry))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(
        json!({"kind":"pumping-lemma","family":if kind=="regular pumping lemma"{"regular"}else{"context-free"},"fields":fields,"cases":cases}),
    )
}
fn parse_transducer(structure: &Map<String, Value>, kind: &str) -> Result<Value> {
    check_keys(
        structure,
        &["type", "automaton", "state", "transition"],
        kind,
    )?;
    let nested = structure.contains_key("automaton");
    let node = if nested {
        xml_node(structure.get("automaton"), &format!("{kind} automaton"))?
    } else {
        structure.clone()
    };
    check_keys(
        &node,
        if nested {
            &["state", "transition"]
        } else {
            &["type", "state", "transition"]
        },
        kind,
    )?;
    let states=xml_elements(node.get("state"),"state")?.into_iter().map(|s|{check_keys(&s,&["@_id","@_name","x","y","initial","output"],&format!("{kind} state"))?;let id=trim(&xml_text(s.get("@_id"),"state id","")?).to_owned();if id.is_empty(){return Err(JffError::parse("Transducer state missing id"));}let x=parse_number(&text(&s,"x")?);let y=parse_number(&text(&s,"y")?);if !x.is_finite()||!y.is_finite(){return Err(JffError::parse("Transducer coordinates must be finite"));}let mut state=json!({"id":id,"name":xml_text(s.get("@_name"),"state name",&format!("q{id}"))?,"x":number_value(x),"y":number_value(y),"isInitial":s.contains_key("initial")});if kind=="moore"{state["output"]=json!(xml_text(s.get("output"),"state output","")?);}Ok(state)}).collect::<Result<Vec<_>>>()?;
    if states.iter().filter(|s| s["isInitial"] == true).count() != 1 {
        return Err(JffError::parse(
            "Transducer requires exactly one initial state",
        ));
    }
    let ids: HashSet<_> = states.iter().filter_map(|s| s["id"].as_str()).collect();
    let transitions = xml_elements(node.get("transition"), "transition")?
        .into_iter()
        .enumerate()
        .map(|(i, t)| {
            check_keys(
                &t,
                &["from", "to", "read", "transout"],
                &format!("{kind} transition"),
            )?;
            let from = trim(&text(&t, "from")?).to_owned();
            let to = trim(&text(&t, "to")?).to_owned();
            if !ids.contains(from.as_str()) || !ids.contains(to.as_str()) {
                return Err(JffError::parse(
                    "Transducer transition references a missing state",
                ));
            }
            let mut edge =
                json!({"id":format!("{kind}_t{i}"),"from":from,"to":to,"read":text(&t,"read")?});
            if kind == "mealy" {
                edge["output"] = json!(xml_text(t.get("transout"), "transition output", "")?);
            }
            Ok(edge)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({"kind":kind,"states":states,"transitions":transitions}))
}
pub fn serialize_document(document: &Value) -> Result<String> {
    match string(document, "kind")? {
        "fa" | "pda" | "turing" => serialize_automaton(document),
        "turing-blocks" => serialize_blocks(document),
        "mealy" | "moore" => serialize_transducer(document),
        "l-system" => serialize_lsystem(document),
        "pumping-lemma" => serialize_pumping(document),
        "grammar" => {
            let productions = array(document, "productions")?;
            if productions
                .iter()
                .any(|p| p["left"].as_str().is_none_or(str::is_empty))
            {
                return Err(JffError::serialize(
                    "Grammar production left side cannot be empty",
                ));
            }
            let mut lines = vec![HEADER.into(), "\t<type>grammar</type>".into()];
            for p in productions {
                let right = string(p, "right")?;
                lines.push(format!(
                    "\t<production><left>{}</left>{}</production>",
                    escaped(p, "left")?,
                    if right.is_empty() {
                        "<right/>".into()
                    } else {
                        format!("<right>{}</right>", escape_xml(right)?)
                    }
                ));
            }
            lines.push("</structure>".into());
            Ok(lines.join("\n"))
        }
        _ => {
            let expression = string(document, "expression")?;
            core::regular::parse_regular_expression(expression)
                .map_err(|e| JffError::serialize(e.to_string()))?;
            Ok(format!(
                "{HEADER}\n\t<type>re</type>\n\t<expression>{}</expression>\n</structure>",
                escape_xml(expression)?
            ))
        }
    }
}
fn serialize_lsystem(d: &Value) -> Result<String> {
    if trim(string(d, "axiom")?).is_empty() {
        return Err(JffError::serialize("L-system axiom cannot be empty"));
    }
    let mut lines = vec![
        HEADER.into(),
        "\t<type>lsystem</type>".into(),
        format!("\t<axiom>{}</axiom>", escaped(d, "axiom")?),
    ];
    for p in array(d, "productions")? {
        if trim(string(p, "left")?).is_empty() {
            return Err(JffError::serialize(
                "L-system production left side cannot be empty",
            ));
        }
        lines.push("\t<production>".into());
        lines.push(format!("\t\t<left>{}</left>", escaped(p, "left")?));
        for right in array(p, "replacements")? {
            lines.push(format!(
                "\t\t<right>{}</right>",
                escape_xml(
                    right
                        .as_str()
                        .ok_or_else(|| JffError::serialize("Invalid L-system replacement"))?
                )?
            ));
        }
        lines.push("\t</production>".into());
    }
    if let Some(parameters) = d["parameters"].as_object() {
        let mut entries: Vec<_> = parameters.iter().enumerate().collect();
        entries.sort_by_key(|(position, (key, _))| {
            let integer = key
                .parse::<u32>()
                .ok()
                .filter(|n| *n < u32::MAX && n.to_string() == **key);
            integer.map_or((1, 0, *position), |n| (0, n, 0))
        });
        for (_, (name, value)) in entries {
            lines.extend([
                "\t<parameter>".into(),
                format!("\t\t<name>{}</name>", escape_xml(name)?),
                format!(
                    "\t\t<value>{}</value>",
                    escape_xml(
                        value
                            .as_str()
                            .ok_or_else(|| JffError::serialize("Invalid parameter value"))?
                    )?
                ),
                "\t</parameter>".into(),
            ]);
        }
    }
    lines.push("</structure>".into());
    Ok(lines.join("\n"))
}
fn serialize_pumping(d: &Value) -> Result<String> {
    let kind = if d["family"] == "regular" {
        "regular pumping lemma"
    } else {
        "context-free pumping lemma"
    };
    let mut lines = vec![HEADER.into(), format!("\t<type>{kind}</type>")];
    let fields = xml_node(d.get("fields"), "fields")?;
    for name in PUMPING_FIELDS {
        if fields.contains_key(*name) {
            lines.push(format!(
                "\t<{name}>{}</{name}>",
                escape_xml(&text(&fields, name)?)?
            ));
        }
    }
    for entry in array(d, "cases")? {
        lines.push("\t<case>".into());
        let entry = xml_node(Some(entry), "case")?;
        for name in CASE_FIELDS {
            if entry.contains_key(*name) {
                lines.push(format!(
                    "\t\t<{name}>{}</{name}>",
                    escape_xml(&text(&entry, name)?)?
                ));
            }
        }
        lines.push("\t</case>".into());
    }
    lines.push("</structure>".into());
    Ok(lines.join("\n"))
}
fn serialize_transducer(d: &Value) -> Result<String> {
    let states = array(d, "states")?;
    if states.iter().filter(|s| s["isInitial"] == true).count() != 1 {
        return Err(JffError::serialize(
            "Transducer requires exactly one initial state",
        ));
    }
    let ids: HashMap<_, _> = states
        .iter()
        .enumerate()
        .map(|(i, s)| Ok((string(s, "id")?.to_owned(), i.to_string())))
        .collect::<Result<_>>()?;
    let transitions = array(d, "transitions")?;
    if transitions.iter().any(|t| {
        !ids.contains_key(t["from"].as_str().unwrap_or(""))
            || !ids.contains_key(t["to"].as_str().unwrap_or(""))
    }) {
        return Err(JffError::serialize(
            "Transducer transition references a missing state",
        ));
    }
    let mut lines = vec![
        HEADER.into(),
        format!("\t<type>{}</type>", string(d, "kind")?),
        "\t<automaton>".into(),
    ];
    for s in states {
        lines.push(format!(
            "\t\t<state id=\"{}\" name=\"{}\">",
            ids[string(s, "id")?],
            escaped(s, "name")?
        ));
        lines.push(format!("\t\t\t<x>{}</x>", numeric(s, "x")));
        lines.push(format!("\t\t\t<y>{}</y>", numeric(s, "y")));
        if s["isInitial"] == true {
            lines.push("\t\t\t<initial/>".into());
        }
        if s.get("output").is_some() {
            lines.push(format!("\t\t\t<output>{}</output>", escaped(s, "output")?));
        }
        lines.push("\t\t</state>".into());
    }
    for t in transitions {
        let target = states.iter().find(|s| s["id"] == t["to"]);
        let output = t["output"]
            .as_str()
            .or_else(|| target.and_then(|s| s["output"].as_str()))
            .unwrap_or("");
        lines.extend([
            "\t\t<transition>".into(),
            format!("\t\t\t<from>{}</from>", ids[string(t, "from")?]),
            format!("\t\t\t<to>{}</to>", ids[string(t, "to")?]),
            format!("\t\t\t<read>{}</read>", escaped(t, "read")?),
            format!("\t\t\t<transout>{}</transout>", escape_xml(output)?),
            "\t\t</transition>".into(),
        ]);
    }
    lines.extend(["\t</automaton>".into(), "</structure>".into()]);
    Ok(lines.join("\n"))
}
