//! Headless reference for comparing the native and WASM PNG renderers.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let input = args
        .next()
        .ok_or("Usage: export_diagram input.jff output.png")?;
    let output = args
        .next()
        .ok_or("Usage: export_diagram input.jff output.png")?;
    let document = jauto_jff::parse_jff(&std::fs::read_to_string(input)?)?;
    let png = jauto_ui::geometry::diagram_png(&document.automaton)?;
    std::fs::write(output, png)?;
    Ok(())
}
