use crate::state::transitions;
use jauto_core::{Automaton, AutomatonState, graph::states};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

pub const RADIUS: f64 = 28.0;
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
impl Bounds {
    pub fn intersects(self, other: Self) -> bool {
        self.x <= other.x + other.width
            && self.x + self.width >= other.x
            && self.y <= other.y + other.height
            && self.y + self.height >= other.y
    }
    fn include(&mut self, x: f64, y: f64) {
        let right = (self.x + self.width).max(x);
        let bottom = (self.y + self.height).max(y);
        self.x = self.x.min(x);
        self.y = self.y.min(y);
        self.width = right - self.x;
        self.height = bottom - self.y;
    }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewport {
    pub x: f64,
    pub y: f64,
    pub zoom: f64,
}
impl Default for Viewport {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
        }
    }
}
impl Viewport {
    pub fn world(self, x: f64, y: f64) -> Point {
        Point {
            x: (x - self.x) / self.zoom,
            y: (y - self.y) / self.zoom,
        }
    }
    pub fn zoom_at(&mut self, factor: f64, x: f64, y: f64) {
        let anchor = self.world(x, y);
        self.zoom = (self.zoom * factor).clamp(0.2, 4.0);
        self.x = x - anchor.x * self.zoom;
        self.y = y - anchor.y * self.zoom;
    }
    pub fn fit(bounds: Bounds, width: f64, height: f64) -> Self {
        let zoom = ((width - 80.0) / bounds.width.max(1.0))
            .min((height - 80.0) / bounds.height.max(1.0))
            .clamp(0.2, 1.5);
        Self {
            x: (width - bounds.width * zoom) / 2.0 - bounds.x * zoom,
            y: (height - bounds.height * zoom) / 2.0 - bounds.y * zoom,
            zoom,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct EdgeShape {
    pub id: String,
    pub from: String,
    pub to: String,
    pub path: String,
    pub label: String,
    pub label_at: Point,
    pub bounds: Bounds,
    pub samples: Vec<Point>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct RenderIndex {
    pub nodes: Vec<AutomatonState>,
    pub edges: Vec<Arc<EdgeShape>>,
    pub bounds: Bounds,
    pub notes: Vec<(String, Point)>,
    source_edges: Arc<Vec<Value>>,
    source_kind: jauto_core::AutomatonKind,
    source_tapes: f64,
}
/// Borrowed lookup/grouping index, separate from sampled drawing geometry.
pub struct TopologyIndex<'a> {
    pub states_by_id: HashMap<&'a str, &'a AutomatonState>,
    pub transition_groups: HashMap<(&'a str, &'a str), Vec<usize>>,
}
impl<'a> TopologyIndex<'a> {
    pub fn new(machine: &'a Automaton) -> Self {
        let states_by_id = states(machine)
            .iter()
            .filter(|s| s.x.is_finite() && s.y.is_finite())
            .map(|s| (s.id.as_str(), s))
            .collect();
        let endpoints: Box<dyn Iterator<Item = (&str, &str)> + '_> = match machine {
            Automaton::Fa(a) => Box::new(
                a.transitions
                    .iter()
                    .map(|t| (t.from.as_str(), t.to.as_str())),
            ),
            Automaton::Pda(a) => Box::new(
                a.transitions
                    .iter()
                    .map(|t| (t.from.as_str(), t.to.as_str())),
            ),
            Automaton::Turing(a) => Box::new(
                a.automaton
                    .transitions
                    .iter()
                    .map(|t| (t.from.as_str(), t.to.as_str())),
            ),
        };
        let mut transition_groups: HashMap<_, Vec<_>> = HashMap::new();
        for (index, (from, to)) in endpoints.enumerate() {
            let pair = if from <= to { (from, to) } else { (to, from) };
            transition_groups.entry(pair).or_default().push(index);
        }
        Self {
            states_by_id,
            transition_groups,
        }
    }
}
fn value_number(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite())
}
fn symbol(value: &Value, key: &str, blank: &str) -> String {
    value[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or(blank)
        .to_owned()
}
pub fn edge_label(t: &Value) -> String {
    if let Some(actions) = t.get("tapeActions").and_then(Value::as_array) {
        return actions
            .iter()
            .map(|a| {
                format!(
                    "{} → {}, {}",
                    symbol(a, "read", "□"),
                    symbol(a, "write", "□"),
                    symbol(a, "move", "R")
                )
            })
            .collect::<Vec<_>>()
            .join(" | ");
    }
    if t.get("pop").is_some() {
        return format!(
            "{}, {} → {}",
            symbol(t, "read", "ε"),
            symbol(t, "pop", "ε"),
            symbol(t, "push", "ε")
        );
    }
    if t.get("write").is_some() {
        return format!(
            "{} → {}, {}",
            symbol(t, "read", "□"),
            symbol(t, "write", "□"),
            symbol(t, "move", "R")
        );
    }
    symbol(t, "read", "ε")
}
impl RenderIndex {
    pub fn new(machine: &Automaton) -> Self {
        let nodes: Vec<_> = states(machine)
            .iter()
            .filter(|s| s.x.is_finite() && s.y.is_finite())
            .cloned()
            .collect();
        let topology = TopologyIndex::new(machine);
        let by_id = &topology.states_by_id;
        let edges = transitions(machine);
        let mut shapes = vec![];
        for (edge_index, edge) in edges.iter().enumerate() {
            let id = edge["id"].as_str().unwrap_or_default();
            let a = edge["from"].as_str().unwrap_or_default();
            let b = edge["to"].as_str().unwrap_or_default();
            let (Some(from), Some(to)) = (by_id.get(a), by_id.get(b)) else {
                continue;
            };
            let pair = if a <= b { (a, b) } else { (b, a) };
            let group = &topology.transition_groups[&pair];
            let index = group.iter().position(|i| *i == edge_index).unwrap_or(0);
            let start;
            let end;
            let control;
            let path;
            let mut samples = vec![];
            if a == b {
                let height = 65.0 + index as f64 * 28.0;
                start = Point {
                    x: from.x - 20.0,
                    y: from.y - 20.0,
                };
                end = Point {
                    x: from.x + 20.0,
                    y: from.y - 20.0,
                };
                control = Point {
                    x: from.x,
                    y: from.y - height,
                };
                path = format!(
                    "M {} {} C {} {} {} {} {} {}",
                    start.x,
                    start.y,
                    from.x - height,
                    from.y - height * 1.6,
                    from.x + height,
                    from.y - height * 1.6,
                    end.x,
                    end.y
                );
                for i in 0..=24 {
                    let t = i as f64 / 24.0;
                    let u = 1.0 - t;
                    samples.push(Point {
                        x: u * u * u * start.x
                            + 3.0 * u * u * t * (from.x - height)
                            + 3.0 * u * t * t * (from.x + height)
                            + t * t * t * end.x,
                        y: u * u * u * start.y
                            + 3.0 * u * u * t * (from.y - height * 1.6)
                            + 3.0 * u * t * t * (from.y - height * 1.6)
                            + t * t * t * end.y,
                    });
                }
            } else {
                let dx = to.x - from.x;
                let dy = to.y - from.y;
                let distance = dx.hypot(dy).max(1.0);
                let nx = dx / distance;
                let ny = dy / distance;
                start = Point {
                    x: from.x + nx * RADIUS,
                    y: from.y + ny * RADIUS,
                };
                end = Point {
                    x: to.x - nx * (RADIUS + 3.0),
                    y: to.y - ny * (RADIUS + 3.0),
                };
                let offset = if group.len() > 1 {
                    ((index / 2 + 1) as f64)
                        * 42.0
                        * if index % 2 == 0 { 1.0 } else { -1.0 }
                        * if a <= b { 1.0 } else { -1.0 }
                } else {
                    0.0
                };
                control = Point {
                    x: value_number(edge, "controlX")
                        .unwrap_or((start.x + end.x) / 2.0 - ny * offset),
                    y: value_number(edge, "controlY")
                        .unwrap_or((start.y + end.y) / 2.0 + nx * offset),
                };
                path = format!(
                    "M {} {} Q {} {} {} {}",
                    start.x, start.y, control.x, control.y, end.x, end.y
                );
                for i in 0..=24 {
                    let t = i as f64 / 24.0;
                    let u = 1.0 - t;
                    samples.push(Point {
                        x: u * u * start.x + 2.0 * u * t * control.x + t * t * end.x,
                        y: u * u * start.y + 2.0 * u * t * control.y + t * t * end.y,
                    });
                }
            }
            let label = edge_label(edge);
            let midpoint = samples[12];
            let label_at = if a == b {
                Point {
                    x: control.x,
                    y: from.y - (65.0 + index as f64 * 28.0) * 1.25,
                }
            } else {
                Point {
                    x: midpoint.x,
                    y: midpoint.y - 12.0,
                }
            };
            let mut bounds = Bounds {
                x: start.x,
                y: start.y,
                width: 0.0,
                height: 0.0,
            };
            for p in &samples {
                bounds.include(p.x, p.y);
            }
            let half = label.chars().count() as f64 * 4.5 + 12.0;
            bounds.include(label_at.x - half, label_at.y - 20.0);
            bounds.include(label_at.x + half, label_at.y + 8.0);
            shapes.push(Arc::new(EdgeShape {
                id: id.into(),
                from: a.into(),
                to: b.into(),
                path,
                label,
                label_at,
                bounds,
                samples,
            }));
        }
        let mut bounds = Bounds {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        };
        let mut first = true;
        for s in &nodes {
            if first {
                bounds.x = s.x;
                bounds.y = s.y;
                bounds.width = 0.0;
                bounds.height = 0.0;
                first = false;
            }
            let half = (s.name.chars().count() as f64 * 4.5).max(40.0);
            bounds.include(s.x - half - 25.0, s.y - 40.0);
            bounds.include(s.x + half, s.y + 45.0);
        }
        for e in &shapes {
            bounds.include(e.bounds.x, e.bounds.y);
            bounds.include(e.bounds.x + e.bounds.width, e.bounds.y + e.bounds.height);
        }
        let mut notes = vec![];
        let value = serde_json::to_value(machine).unwrap_or(Value::Null);
        if let Some(items) = value["meta"]["notes"].as_array() {
            for note in items {
                if let (Some(text), Some(x), Some(y)) = (
                    note["text"].as_str(),
                    value_number(note, "x"),
                    value_number(note, "y"),
                ) {
                    bounds.include(x, y - 20.0);
                    bounds.include(x + text.chars().count() as f64 * 9.0, y + 25.0);
                    notes.push((text.into(), Point { x, y }));
                }
            }
        }
        bounds.x -= 35.0;
        bounds.y -= 35.0;
        bounds.width += 70.0;
        bounds.height += 70.0;
        Self {
            nodes,
            edges: shapes,
            bounds,
            notes,
            source_edges: Arc::new(edges),
            source_kind: crate::state::kind(machine),
            source_tapes: match machine {
                Automaton::Turing(a) => a.tapes,
                _ => 1.0,
            },
        }
    }
    /// Drag previews share unaffected geometry and rebuild only incident edges.
    pub fn preview_move(&self, id: &str, point: Point) -> Self {
        let mut preview = self.clone();
        let incident: Vec<_> = self
            .source_edges
            .iter()
            .filter(|edge| edge["from"] == id || edge["to"] == id)
            .collect();
        let mut needed = std::collections::HashSet::from([id]);
        for edge in &incident {
            if let Some(from) = edge["from"].as_str() {
                needed.insert(from);
            }
            if let Some(to) = edge["to"].as_str() {
                needed.insert(to);
            }
        }
        let subset: Vec<_> = preview
            .nodes
            .iter_mut()
            .filter_map(|node| {
                if node.id == id {
                    node.x = point.x;
                    node.y = point.y;
                }
                needed
                    .contains(node.id.as_str())
                    .then(|| serde_json::to_value(node).unwrap_or(Value::Null))
            })
            .collect();
        let machine = serde_json::from_value(
            serde_json::json!({"kind":self.source_kind,"tapes":self.source_tapes,"states":subset,"transitions":incident}),
        );
        if let Ok(machine) = machine {
            let changed = Self::new(&machine);
            let replacements: HashMap<_, _> = changed
                .edges
                .iter()
                .map(|edge| (edge.id.as_str(), edge))
                .collect();
            for edge in &mut preview.edges {
                if let Some(replacement) = replacements.get(edge.id.as_str()) {
                    *edge = (*replacement).clone();
                }
            }
            preview.bounds.include(changed.bounds.x, changed.bounds.y);
            preview.bounds.include(
                changed.bounds.x + changed.bounds.width,
                changed.bounds.y + changed.bounds.height,
            );
        }
        preview
    }
    pub fn hit_state(&self, p: Point) -> Option<&AutomatonState> {
        self.nodes
            .iter()
            .rev()
            .find(|s| (s.x - p.x).hypot(s.y - p.y) <= RADIUS + 5.0)
    }
    pub fn hit_edge(&self, p: Point) -> Option<&EdgeShape> {
        self.edges
            .iter()
            .rev()
            .find(|e| {
                e.samples
                    .windows(2)
                    .any(|s| distance_to_segment(p, s[0], s[1]) < 10.0)
            })
            .map(Arc::as_ref)
    }
}
fn distance_to_segment(p: Point, a: Point, b: Point) -> f64 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = dx * dx + dy * dy;
    let t = if length == 0.0 {
        0.0
    } else {
        ((p.x - a.x) * dx + (p.y - a.y) * dy) / length
    }
    .clamp(0.0, 1.0);
    (p.x - a.x - t * dx).hypot(p.y - a.y - t * dy)
}
pub fn diagram_svg(machine: &Automaton) -> Result<String, String> {
    let index = RenderIndex::new(machine);
    let b = index.bounds;
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="{} {} {} {}"><rect x="{}" y="{}" width="{}" height="{}" fill="#ffffff"/><defs><marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0 0L10 5L0 10Z" fill="#344158"/></marker></defs><g font-family="Noto Sans" font-size="14" fill="#17233a">"##,
        b.width.ceil(),
        b.height.ceil(),
        b.x,
        b.y,
        b.width,
        b.height,
        b.x,
        b.y,
        b.width,
        b.height
    );
    let esc = |text: &str| jauto_jff::xml::escape_xml(text).map_err(|e| e.to_string());
    for e in index.edges {
        svg.push_str(&format!(r##"<path d="{}" fill="none" stroke="#344158" stroke-width="1.8" marker-end="url(#arrow)"/><text x="{}" y="{}" text-anchor="middle" xml:space="preserve">{}</text>"##,e.path,e.label_at.x,e.label_at.y,esc(&e.label)?));
    }
    for s in index.nodes {
        svg.push_str(&format!(r##"<circle cx="{}" cy="{}" r="28" fill="#eef2ff" stroke="#344158" stroke-width="2"/>"##,s.x,s.y));
        if s.is_final {
            svg.push_str(&format!(
                r##"<circle cx="{}" cy="{}" r="23" fill="none" stroke="#344158"/>"##,
                s.x, s.y
            ));
        }
        if s.is_initial {
            svg.push_str(&format!(
                r##"<path d="M {} {} H {}" stroke="#344158" marker-end="url(#arrow)"/>"##,
                s.x - 65.0,
                s.y,
                s.x - 31.0
            ));
        }
        svg.push_str(&format!(r##"<text x="{}" y="{}" text-anchor="middle" dominant-baseline="central" xml:space="preserve">{}</text>"##,s.x,s.y,esc(&s.name)?));
    }
    for (text, point) in index.notes {
        svg.push_str(&format!(
            r##"<text x="{}" y="{}" xml:space="preserve">{}</text>"##,
            point.x,
            point.y,
            esc(&text)?
        ));
    }
    svg.push_str("</g></svg>");
    Ok(svg)
}
pub fn diagram_png(machine: &Automaton) -> Result<Vec<u8>, String> {
    let options = resvg::usvg::Options::default();
    let mut fonts = resvg::usvg::fontdb::Database::new();
    fonts.load_font_data(include_bytes!("../assets/fonts/NotoSans.ttf").to_vec());
    let fonts = resvg::usvg::FontdbResolver::new(move || fonts);
    let resolvers = resvg::usvg::Resolvers {
        font: &fonts,
        ..Default::default()
    };
    let tree = resvg::usvg::Tree::from_str(&diagram_svg(machine)?, &options, &resolvers)
        .map_err(|e| e.to_string())?;
    let size = tree.size().to_int_size();
    if size.width() > 8192
        || size.height() > 8192
        || u64::from(size.width()) * u64::from(size.height()) > 32_000_000
    {
        return Err("Diagram is too large to export as PNG. Reduce its bounds first.".into());
    }
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or("Could not allocate PNG image")?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::identity(),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::DocumentState;
    #[test]
    fn drag_preview_matches_committed_geometry_for_every_machine_family() {
        for kind in [
            jauto_core::AutomatonKind::Fa,
            jauto_core::AutomatonKind::Pda,
            jauto_core::AutomatonKind::Turing,
        ] {
            let mut d = DocumentState::default();
            d.new_document(kind);
            if kind == jauto_core::AutomatonKind::Turing {
                d.set_tapes(3).unwrap();
            }
            let a = d.add_state(-100.0, 30.0).unwrap();
            let b = d.add_state(200.0, 40.0).unwrap();
            let c = d.add_state(500.0, 60.0).unwrap();
            d.add_transition(&a, &b).unwrap();
            d.draft.as_mut().unwrap().props["controlX"] = serde_json::json!(120.0);
            d.draft.as_mut().unwrap().props["controlY"] = serde_json::json!(-200.0);
            d.add_transition(&b, &a).unwrap();
            d.add_transition(&a, &a).unwrap();
            d.add_transition(&b, &c).unwrap();
            let original = RenderIndex::new(&d.automaton);
            let preview = original.preview_move(&a, Point { x: 70.0, y: 250.0 });
            d.move_state(&a, 70.0, 250.0).unwrap();
            let committed = RenderIndex::new(&d.automaton);
            assert_eq!(preview.nodes, committed.nodes);
            assert_eq!(preview.edges, committed.edges);
            assert!(Arc::ptr_eq(&original.edges[3], &preview.edges[3]));
            assert_eq!(original.nodes[0].x, -100.0);
        }
    }
    #[test]
    fn parallel_edges_loops_and_control_points_have_distinct_paths() {
        let mut d = DocumentState::default();
        let a = d.add_state(-70.0, -30.0).unwrap();
        let b = d.add_state(150.0, 50.0).unwrap();
        d.add_transition(&a, &b).unwrap();
        d.add_transition(&b, &a).unwrap();
        d.add_transition(&a, &a).unwrap();
        let i = RenderIndex::new(&d.automaton);
        assert_ne!(i.edges[0].path, i.edges[1].path);
        assert!(i.edges[2].path.contains('C'));
        assert!(i.bounds.x < -100.0);
        assert!(i.hit_state(Point { x: -70.0, y: -30.0 }).is_some());
        let p = i.edges[0].samples[8];
        assert!(i.hit_edge(p).is_some());
    }
    #[test]
    fn export_is_valid_xml_with_embedded_font_rasterization() {
        let mut d = DocumentState::default();
        d.add_state(100.0, 100.0).unwrap();
        d.draft.as_mut().unwrap().props["name"] = serde_json::json!("q & <😀>");
        d.flush_inspector().unwrap();
        let svg = diagram_svg(&d.automaton).unwrap();
        assert!(svg.contains("&amp;"));
        let png = diagram_png(&d.automaton).unwrap();
        assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
        assert!(png.len() > 1000);
    }
    #[test]
    fn zoom_keeps_anchor_and_bounds_culling_is_geometric() {
        let mut v = Viewport::default();
        let before = v.world(300.0, 200.0);
        v.zoom_at(1.7, 300.0, 200.0);
        let after = v.world(300.0, 200.0);
        assert!((before.x - after.x).abs() < 1e-9);
        assert!(
            !Bounds {
                x: 0.0,
                y: 0.0,
                width: 10.0,
                height: 10.0
            }
            .intersects(Bounds {
                x: 20.0,
                y: 0.0,
                width: 5.0,
                height: 5.0
            })
        );
    }
}
