use super::{
    automata::{HEADER, array, escaped, numeric, string, text},
    error::{JffError, Result},
    tree::parse_tree,
    xml::*,
};
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
fn valid_tag(tag: &str) -> bool {
    let mut chars = tag.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c))
}
pub fn parse_blocks(xml: &str) -> Result<Value> {
    let root = parse_tree(xml, &["state", "block", "transition"], false)?;
    check_keys(&root, &["?xml", "structure"], "document")?;
    let structure = xml_node(root.get("structure"), "structure")?;
    check_keys(
        &structure,
        &["type", "automaton"],
        "building-block structure",
    )?;
    if trim(&text(&structure, "type")?) != "turing" {
        return Err(JffError::parse("Building blocks require a Turing document"));
    }
    parse_machine(
        &xml_node(structure.get("automaton"), "automaton")?,
        &HashSet::new(),
    )
}
fn parse_machine(node: &Map<String, Value>, ancestors: &HashSet<String>) -> Result<Value> {
    let blocks = xml_elements(node.get("block"), "block")?;
    let tags = blocks
        .iter()
        .map(|b| xml_text(b.get("tag"), "block tag", ""))
        .collect::<Result<Vec<_>>>()?;
    let allowed: Vec<_> = ["state", "block", "transition"]
        .into_iter()
        .chain(tags.iter().map(String::as_str))
        .collect();
    check_keys(node, &allowed, "building-block automaton")?;
    let mut states = vec![];
    for s in xml_elements(node.get("state"), "state")? {
        check_keys(
            &s,
            &["@_id", "@_name", "x", "y", "initial", "final", "label"],
            "state",
        )?;
        let id = trim(&xml_text(s.get("@_id"), "state id", "")?).to_owned();
        let mut state = json!({"id":id,"name":xml_text(s.get("@_name"),"state name",&format!("q{id}"))?,"x":number_value(xml_number(s.get("x"),"x",0.0)?),"y":number_value(xml_number(s.get("y"),"y",0.0)?),"isInitial":s.contains_key("initial"),"isFinal":s.contains_key("final")});
        if s.contains_key("label") {
            state["label"] = json!(text(&s, "label")?);
        }
        states.push(state);
    }
    for b in blocks {
        check_keys(
            &b,
            &["@_id", "@_name", "tag", "x", "y", "initial", "final"],
            "block",
        )?;
        let tag = xml_text(b.get("tag"), "block tag", "")?;
        if !valid_tag(&tag) {
            return Err(JffError::parse(format!(
                "Invalid building-block tag \"{tag}\""
            )));
        }
        if ancestors.contains(&tag) {
            return Err(JffError::parse(format!(
                "Recursive building block \"{tag}\" is not supported"
            )));
        }
        if !node.contains_key(&tag) {
            return Err(JffError::parse(format!(
                "Missing embedded machine for block \"{tag}\""
            )));
        }
        let mut nested = ancestors.clone();
        nested.insert(tag.clone());
        let machine = parse_machine(&xml_node(node.get(&tag), &tag)?, &nested)?;
        states.push(json!({"id":trim(&xml_text(b.get("@_id"),"block id","")?),"name":xml_text(b.get("@_name"),"block name",&tag)?,"x":number_value(xml_number(b.get("x"),"x",0.0)?),"y":number_value(xml_number(b.get("y"),"y",0.0)?),"isInitial":b.contains_key("initial"),"isFinal":b.contains_key("final"),"block":{"tag":tag,"machine":machine}}));
    }
    let ids: HashSet<_> = states.iter().filter_map(|s| s["id"].as_str()).collect();
    if states.iter().filter(|s| s["isInitial"] == true).count() != 1 {
        return Err(JffError::parse(
            "Every building-block machine requires exactly one initial state",
        ));
    }
    let transitions=xml_elements(node.get("transition"),"transition")?.into_iter().enumerate().map(|(i,t)|{
  check_keys(&t,&["@_block","from","to","read","write","move"],"building-block transition")?;let from=trim(&text(&t,"from")?).to_owned();let to=trim(&text(&t,"to")?).to_owned();if !ids.contains(from.as_str())||!ids.contains(to.as_str()){return Err(JffError::parse("Building-block transition references a missing state"));}
  let block_edge=t.get("@_block").and_then(Value::as_str)==Some("true")||(!t.contains_key("write")&&!t.contains_key("move"));let movement=if block_edge{"S".into()}else{text(&t,"move")?};if !["L","R","S"].contains(&movement.as_str()){return Err(JffError::parse("Building-block transition movement must be L, R or S"));}
  let mut edge=json!({"id":format!("block_t{i}"),"from":from,"to":to,"read":text(&t,"read")?,"write":if block_edge{"~".into()}else{text(&t,"write")?},"move":movement});if block_edge{edge["blockEdge"]=json!(true);}Ok(edge)
 }).collect::<Result<Vec<_>>>()?;
    Ok(json!({"kind":"turing-blocks","tapes":1,"states":states,"transitions":transitions}))
}
pub fn serialize_blocks(machine: &Value) -> Result<String> {
    let mut lines = vec![
        HEADER.into(),
        "\t<type>turing</type>".into(),
        "\t<automaton>".into(),
    ];
    serialize_machine(machine, &mut lines, 2)?;
    lines.push("\t</automaton>".into());
    lines.push("</structure>".into());
    Ok(lines.join("\n"))
}
fn serialize_machine(machine: &Value, lines: &mut Vec<String>, depth: usize) -> Result<()> {
    let states = array(machine, "states")?;
    if states.iter().filter(|s| s["isInitial"] == true).count() != 1 {
        return Err(JffError::serialize(
            "Every building-block machine requires exactly one initial state",
        ));
    }
    let indent = "\t".repeat(depth);
    let ids: HashMap<_, _> = states
        .iter()
        .enumerate()
        .map(|(i, s)| Ok((string(s, "id")?.to_owned(), i.to_string())))
        .collect::<Result<_>>()?;
    let mut nested = Map::new();
    for s in states {
        let block = s.get("block").filter(|b| !b.is_null());
        let tag = block.and_then(|b| b.get("tag")).and_then(Value::as_str);
        if let Some(tag) = tag.filter(|tag| !tag.is_empty())
            && !valid_tag(tag)
        {
            return Err(JffError::serialize(format!(
                "Invalid building-block tag \"{tag}\""
            )));
        }
        let node = if block.is_some() { "block" } else { "state" };
        lines.push(format!(
            "{indent}<{node} id=\"{}\" name=\"{}\">",
            ids[string(s, "id")?],
            escaped(s, "name")?
        ));
        if let Some(block) = block {
            let tag = string(block, "tag")?;
            lines.push(format!("{indent}\t<tag>{}</tag>", escape_xml(tag)?));
            nested.insert(tag.into(), block["machine"].clone());
        }
        lines.push(format!("{indent}\t<x>{}</x>", numeric(s, "x")));
        lines.push(format!("{indent}\t<y>{}</y>", numeric(s, "y")));
        if let Some(label) = s["label"].as_str().filter(|l| !l.is_empty()) {
            lines.push(format!("{indent}\t<label>{}</label>", escape_xml(label)?));
        }
        if s["isInitial"] == true {
            lines.push(format!("{indent}\t<initial/>"));
        }
        if s["isFinal"] == true {
            lines.push(format!("{indent}\t<final/>"));
        }
        lines.push(format!("{indent}</{node}>"));
    }
    for t in array(machine, "transitions")? {
        let from = string(t, "from")?;
        let to = string(t, "to")?;
        if !ids.contains_key(from) || !ids.contains_key(to) {
            return Err(JffError::serialize(
                "Building-block transition references a missing state",
            ));
        }
        let block_edge = t["blockEdge"] == true;
        lines.push(format!(
            "{indent}<transition{}>",
            if block_edge { " block=\"true\"" } else { "" }
        ));
        lines.push(format!("{indent}\t<from>{}</from>", ids[from]));
        lines.push(format!("{indent}\t<to>{}</to>", ids[to]));
        lines.push(format!("{indent}\t<read>{}</read>", escaped(t, "read")?));
        if !block_edge {
            lines.push(format!("{indent}\t<write>{}</write>", escaped(t, "write")?));
            lines.push(format!("{indent}\t<move>{}</move>", string(t, "move")?));
        }
        lines.push(format!("{indent}</transition>"));
    }
    for (tag, child) in nested {
        lines.push(format!("{indent}<{tag}>"));
        serialize_machine(&child, lines, depth + 1)?;
        lines.push(format!("{indent}</{tag}>"));
    }
    Ok(())
}
