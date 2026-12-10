use super::{
    error::{JffError, Result},
    xml::*,
};
use quick_xml::{
    Reader,
    events::{BytesStart, Event},
};
use serde_json::{Map, Value, json};
#[derive(Default)]
struct Element {
    name: String,
    attributes: Map<String, Value>,
    children: Map<String, Value>,
    text: String,
    position: usize,
}
fn insert(node: &mut Map<String, Value>, name: &str, value: Value, arrays: &[&str]) {
    match node.get_mut(name) {
        Some(Value::Array(values)) => values.push(value),
        Some(previous) => {
            let old = std::mem::replace(previous, Value::Null);
            *previous = Value::Array(vec![old, value]);
        }
        None => {
            node.insert(
                name.into(),
                if arrays.contains(&name) {
                    Value::Array(vec![value])
                } else {
                    value
                },
            );
        }
    }
}
fn finish(mut element: Element) -> (String, Value) {
    let value = if element.children.is_empty() && element.attributes.is_empty() {
        Value::String(element.text)
    } else {
        if !element.text.is_empty() {
            element
                .children
                .insert("#text".into(), Value::String(element.text));
        }
        element.children.extend(element.attributes);
        Value::Object(element.children)
    };
    (element.name, value)
}
fn syntax(message: impl Into<String>) -> JffError {
    JffError::parse(format!("Invalid XML: {}", message.into()))
}
fn reference_syntax(entity: &str) -> Result<()> {
    if let Some(digits) = entity.strip_prefix('#') {
        let valid = if let Some(hex) = digits.strip_prefix('x') {
            hex.chars().all(|c| c.is_ascii_hexdigit())
        } else {
            digits.chars().all(|c| c.is_ascii_digit())
        };
        if !valid {
            return Err(syntax("char '&' is not expected."));
        }
    } else if entity.is_empty()
        || entity.len() > 20
        || !entity
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(syntax("char '&' is not expected."));
    }
    Ok(())
}
fn element(start: &BytesStart<'_>, position: usize) -> Result<Element> {
    let name = String::from_utf8_lossy(start.name().as_ref()).into_owned();
    let mut attributes = Map::new();
    for attribute in start.attributes().with_checks(false) {
        let attribute = attribute.map_err(|e| syntax(e.to_string()))?;
        let key = String::from_utf8_lossy(attribute.key.as_ref()).into_owned();
        if attributes.contains_key(&format!("@_{key}")) {
            return Err(syntax(format!("Attribute '{key}' is repeated.")));
        }
        let raw = String::from_utf8_lossy(attribute.value.as_ref());
        attributes.insert(format!("@_{key}"), json!(decode_entities(&raw)?));
    }
    Ok(Element {
        name,
        attributes,
        position,
        ..Default::default()
    })
}
pub fn parse_tree(xml: &str, arrays: &[&str], limit: bool) -> Result<Map<String, Value>> {
    if limit && xml.encode_utf16().count() > 5_000_000 {
        return Err(JffError::parse("Document exceeds the 5 MB import limit"));
    }
    let upper = xml.to_ascii_uppercase();
    if upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY") {
        return Err(JffError::parse(
            "DTD and custom XML entities are not supported",
        ));
    }
    let mut reader = Reader::from_str(xml);
    reader.config_mut().check_end_names = false;
    reader.config_mut().allow_unmatched_ends = true;
    let mut stack: Vec<Element> = vec![];
    let mut document = Map::new();
    let mut saw_element = false;
    loop {
        let position = reader.buffer_position() as usize;
        let event = reader.read_event().map_err(|e| {
            let msg = e.to_string();
            if msg.to_ascii_lowercase().contains("reference") {
                syntax("char '&' is not expected.")
            } else {
                syntax(msg)
            }
        })?;
        match event {
            Event::Start(start) => {
                saw_element = true;
                stack.push(element(&start, position)?);
            }
            Event::Empty(start) => {
                saw_element = true;
                let (name, value) = finish(element(&start, position)?);
                insert(
                    stack.last_mut().map_or(&mut document, |e| &mut e.children),
                    &name,
                    value,
                    arrays,
                );
            }
            Event::End(end) => {
                let found = String::from_utf8_lossy(end.name().as_ref()).into_owned();
                let Some(open) = stack.pop() else {
                    return Err(syntax(format!(
                        "Closing tag '{found}' has not been opened."
                    )));
                };
                if open.name != found {
                    let prefix = &xml[..open.position];
                    let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
                    let col = prefix
                        .rsplit('\n')
                        .next()
                        .map_or(0, |s| s.encode_utf16().count())
                        + 1;
                    return Err(syntax(format!(
                        "Expected closing tag '{}' (opened in line {line}, col {col}) instead of closing tag '{found}'.",
                        open.name
                    )));
                }
                let (name, value) = finish(open);
                insert(
                    stack.last_mut().map_or(&mut document, |e| &mut e.children),
                    &name,
                    value,
                    arrays,
                );
            }
            Event::Text(text) => {
                let text = text.decode().map_err(|e| syntax(e.to_string()))?;
                if let Some(current) = stack.last_mut() {
                    current.text.push_str(&text);
                } else if !trim(&text).is_empty() {
                    return Err(syntax(if saw_element {
                        "Extra text at the end".into()
                    } else {
                        format!(
                            "char '{}' is not expected.",
                            trim(&text).chars().next().unwrap_or(' ')
                        )
                    }));
                }
            }
            Event::GeneralRef(reference) => {
                let entity = reference.decode().map_err(|e| syntax(e.to_string()))?;
                reference_syntax(&entity)?;
                let decoded = decode_entities(&format!("&{entity};"))?;
                if let Some(current) = stack.last_mut() {
                    current.text.push_str(&decoded);
                } else {
                    return Err(syntax("char '&' is not expected."));
                }
            }
            Event::CData(text) => {
                if let Some(current) = stack.last_mut() {
                    current
                        .text
                        .push_str(&text.decode().map_err(|e| syntax(e.to_string()))?);
                }
            }
            Event::Decl(declaration) => {
                let version = declaration.version().map_err(|e| syntax(e.to_string()))?;
                if parse_number(&String::from_utf8_lossy(&version)) != 1.0 {
                    return Err(JffError::parse("Only XML 1.0 is supported"));
                }
                document.insert(
                    "?xml".into(),
                    json!({"@_version":String::from_utf8_lossy(&version)}),
                );
            }
            Event::DocType(_) => {
                return Err(JffError::parse(
                    "DTD and custom XML entities are not supported",
                ));
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !stack.is_empty() {
        let message = if stack.len() == 1 {
            format!("Unclosed tag '{}'.", stack[0].name)
        } else {
            format!(
                "Invalid '[{}]' found.",
                stack
                    .iter()
                    .map(|e| format!("    \"{}\"", e.name))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        };
        return Err(syntax(message));
    }
    if !saw_element {
        return Err(syntax("Start tag expected."));
    }
    Ok(document)
}
/// Independent XML checks used for exported documents, never for decoding source entities twice.
pub fn validate_export(xml: &str) -> Result<()> {
    roxmltree::Document::parse(xml)
        .map(|_| ())
        .map_err(|e| JffError::serialize(format!("Exported XML is not well formed: {e}")))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn text_cdata_and_attributes_keep_semantics() {
        let doc = parse_tree("<a id=\"&#9;\"><![CDATA[&amp;]]>&amp;lt;</a>", &[], true).unwrap();
        assert_eq!(doc["a"]["#text"], "&amp;&lt;");
        assert_eq!(doc["a"]["@_id"], "\t");
    }
    #[test]
    fn limit_and_dtd_are_rejected() {
        assert!(
            parse_tree(&" ".repeat(5_000_001), &[], true)
                .unwrap_err()
                .message
                .contains("5 MB")
        );
        assert!(parse_tree("<!DOCTYPE a><a/>", &[], false).is_err());
        assert!(validate_export("<a/>").is_ok());
    }
}
