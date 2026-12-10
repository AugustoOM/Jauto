use jauto_jff::{JffDocument, parse_jff_document, serialize_jff_document, tree::validate_export};
use serde_json::json;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output =
        std::path::PathBuf::from(std::env::args().nth(1).ok_or("expected export directory")?);
    std::fs::create_dir_all(&output)?;
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/jff/__tests__/fixtures/official");
    let mut paths = std::fs::read_dir(input)?
        .map(|e| e.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();
    let mut count = 0;
    for path in paths {
        if path.extension().is_none_or(|ext| ext != "jff") {
            continue;
        }
        let document = parse_jff_document(&std::fs::read_to_string(&path)?)?;
        let xml = serialize_jff_document(&document)?;
        validate_export(&xml)?;
        std::fs::write(
            output.join(path.file_name().ok_or("missing filename")?),
            xml,
        )?;
        count += 1;
    }
    let ids = ["s0", "s1", "0", "state-custom"];
    let states:Vec<_>=ids.iter().enumerate().map(|(i,id)|json!({"id":id,"name":format!(" q{i}\tλ\n "),"x":i*100,"y":0,"isInitial":i==0,"isFinal":i==3})).collect();
    let transitions: Vec<_> = (0..3)
        .map(|i| json!({"id":format!("t{i}"),"from":ids[i],"to":ids[i+1],"read":"a"}))
        .collect();
    let document: JffDocument = serde_json::from_value(
        json!({"kind":"fa","states":states,"transitions":transitions,"meta":{"notes":[{"text":"proof & <note>\n","x":-10,"y":1e-7}]}}),
    )?;
    let xml = serialize_jff_document(&document)?;
    validate_export(&xml)?;
    std::fs::write(output.join("integer-ids.jff"), xml)?;
    count += 1;
    for (tapes, name) in [(5, "five-tapes.jff"), (8, "eight-tapes.jff")] {
        let document: JffDocument = serde_json::from_value(
            json!({"kind":"turing","tapes":tapes,"states":[{"id":"q0","name":"q0","x":0,"y":0,"isInitial":true,"isFinal":true}],"transitions":[{"id":"t0","from":"q0","to":"q0","read":"a","write":"a","move":"R","tapeActions":(0..tapes).map(|_|json!({"read":"a","write":"a","move":"R"})).collect::<Vec<_>>()}]}),
        )?;
        let xml = serialize_jff_document(&document)?;
        validate_export(&xml)?;
        std::fs::write(output.join(name), xml)?;
        count += 1;
    }
    println!("Exported {count} Rust documents to {}", output.display());
    Ok(())
}
