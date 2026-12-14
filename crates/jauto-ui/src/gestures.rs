//! Interpret gestures in screen pixels. Only a completed edit reaches history.
use crate::{
    geometry::{Point, RenderIndex, Viewport},
    state::{DocumentState, Selection, Tool},
};

#[derive(Debug)]
enum Intent {
    Pan,
    Create,
    Delete(Selection),
    Select(Option<Selection>),
    Move(String, Point),
    Link { from: String, second: bool },
    Ignore,
}
#[derive(Debug)]
struct Press {
    id: i32,
    origin: Point,
    last: Point,
    initial: Viewport,
    intent: Intent,
    threshold: f64,
    dragged: bool,
    exited: bool,
}
#[derive(Debug)]
struct Pinch {
    ids: [i32; 2],
    points: [Point; 2],
    anchor: Point,
    distance: f64,
    initial: Viewport,
}
#[derive(Default, Debug)]
pub struct Gestures {
    press: Option<Press>,
    pinch: Option<Pinch>,
    pub source: Option<String>,
}
fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}
fn center([a, b]: [Point; 2]) -> Point {
    Point {
        x: (a.x + b.x) / 2.,
        y: (a.y + b.y) / 2.,
    }
}
#[derive(Default, Debug)]
pub struct Input {
    pub id: i32,
    pub point: Point,
    pub touch: bool,
    pub pan: bool,
    pub right: bool,
    pub remove: bool,
    pub shift: bool,
    pub tool: Tool,
}
impl Gestures {
    pub fn down(&mut self, input: Input, view: Viewport, index: &RenderIndex) {
        let Input {
            id,
            point,
            touch,
            pan,
            right,
            remove,
            shift,
            tool,
        } = input;
        if self.pinch.is_some() {
            return;
        }
        if let Some(first) = self.press.take()
            && first.id != id
            && touch
        {
            self.source = None;
            let points = [first.last, point];
            self.pinch = Some(Pinch {
                ids: [first.id, id],
                points,
                anchor: center(points),
                distance: distance(first.last, point).max(1.),
                initial: view,
            });
            return;
        }
        let world = view.world(point.x, point.y);
        let hit = index.hit_state(world);
        let selected = || {
            hit.map(|s| Selection::State(s.id.clone())).or_else(|| {
                index
                    .hit_edge(world)
                    .map(|e| Selection::Transition(e.id.clone()))
            })
        };
        let intent = if pan {
            Intent::Pan
        } else if right && !remove {
            if hit.is_none() {
                Intent::Create
            } else {
                Intent::Ignore
            }
        } else if remove || (tool == Tool::Delete && !shift) {
            selected().map_or(Intent::Ignore, Intent::Delete)
        } else if shift || tool == Tool::AddTransition {
            let second = self.source.is_some();
            let from = self.source.take().or_else(|| hit.map(|s| s.id.clone()));
            from.map_or(Intent::Ignore, |from| Intent::Link { from, second })
        } else if tool == Tool::AddState {
            if hit.is_none() {
                Intent::Create
            } else {
                Intent::Ignore
            }
        } else if let Some(s) = hit {
            Intent::Move(s.id.clone(), Point { x: s.x, y: s.y })
        } else if let Some(s) = selected() {
            Intent::Select(Some(s))
        } else if touch {
            Intent::Pan
        } else {
            Intent::Select(None)
        };
        self.press = Some(Press {
            id,
            origin: point,
            last: point,
            initial: view,
            intent,
            threshold: if touch { 8. } else { 4. },
            dragged: false,
            exited: false,
        });
    }
    pub fn owns(&self, id: i32) -> bool {
        self.press.as_ref().is_some_and(|p| p.id == id)
            || self.pinch.as_ref().is_some_and(|p| p.ids.contains(&id))
    }
    pub fn active(&self) -> bool {
        self.press.is_some() || self.pinch.is_some()
    }
    pub fn panning(&self) -> bool {
        self.pinch.is_some() || matches!(self.press.as_ref().map(|p| &p.intent), Some(Intent::Pan))
    }
    pub fn motion(&mut self, id: i32, point: Point, index: &RenderIndex) -> Option<Viewport> {
        if let Some(p) = &mut self.pinch {
            let pos = p.ids.iter().position(|i| *i == id)?;
            p.points[pos] = point;
            let mut v = p.initial;
            let mid = center(p.points);
            v.zoom_at(
                distance(p.points[0], p.points[1]) / p.distance,
                p.anchor.x,
                p.anchor.y,
            );
            v.x += mid.x - p.anchor.x;
            v.y += mid.y - p.anchor.y;
            return Some(v);
        }
        let press = self.press.as_mut().filter(|p| p.id == id)?;
        press.last = point;
        press.dragged |= distance(press.origin, point) >= press.threshold;
        let mut v = press.initial;
        if let Intent::Link { from, .. } = &press.intent {
            press.exited |= index
                .hit_state(v.world(point.x, point.y))
                .is_none_or(|s| &s.id != from);
        }
        if matches!(press.intent, Intent::Pan) && press.dragged {
            v.x += point.x - press.origin.x;
            v.y += point.y - press.origin.y;
            return Some(v);
        }
        None
    }
    pub fn preview(&self) -> Option<(&str, Point)> {
        let press = self.press.as_ref()?;
        let Intent::Move(id, start) = &press.intent else {
            return None;
        };
        press.dragged.then(|| {
            (
                id.as_str(),
                Point {
                    x: start.x + (press.last.x - press.origin.x) / press.initial.zoom,
                    y: start.y + (press.last.y - press.origin.y) / press.initial.zoom,
                },
            )
        })
    }
    pub fn link(&self) -> Option<(&str, Point)> {
        let p = self.press.as_ref()?;
        if let Intent::Link { from, .. } = &p.intent {
            Some((from, p.initial.world(p.last.x, p.last.y)))
        } else {
            None
        }
    }
    pub fn release(
        &mut self,
        id: i32,
        index: &RenderIndex,
        doc: &mut DocumentState,
    ) -> Result<(), String> {
        if !self.owns(id) {
            return Ok(());
        }
        if self.pinch.take().is_some() {
            return Ok(());
        }
        let moved = self.preview().map(|(_, p)| p);
        let Some(p) = self.press.take() else {
            return Ok(());
        };
        let world = p.initial.world(p.last.x, p.last.y);
        match p.intent {
            Intent::Move(id, start) => {
                doc.select(Some(Selection::State(id.clone())))?;
                if let Some(end) = moved
                    && distance(end, start) > 0.01
                {
                    doc.move_state(&id, end.x, end.y)?;
                }
            }
            Intent::Create if !p.dragged && index.hit_state(world).is_none() => {
                doc.add_state(world.x, world.y)?;
            }
            Intent::Delete(selected) if !p.dragged => {
                doc.select(Some(selected))?;
                doc.delete_selection()?;
            }
            Intent::Select(selected) if !p.dragged => doc.select(selected)?,
            Intent::Link { from, second } => {
                if !p.dragged && !second {
                    if doc.tool == Tool::AddTransition {
                        self.source = Some(from);
                    }
                } else if let Some(s) = index.hit_state(world)
                    && (second || s.id != from || p.exited)
                {
                    doc.add_transition(&from, &s.id)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pinch_replaces_pending_edit_and_follows_midpoint() {
        let mut doc = DocumentState::default();
        let index = RenderIndex::new(&doc.automaton);
        let mut g = Gestures::default();
        for (id, x) in [(1, 100.), (2, 200.)] {
            g.down(
                Input {
                    id,
                    point: Point { x, y: 100. },
                    tool: Tool::AddState,
                    touch: true,
                    ..Default::default()
                },
                Viewport::default(),
                &index,
            );
        }
        let v = g.motion(2, Point { x: 300., y: 100. }, &index).unwrap();
        assert_eq!(v.zoom, 2.);
        assert_eq!(v.world(200., 100.), Point { x: 150., y: 100. });
        g.release(1, &index, &mut doc).unwrap();
        g.release(2, &index, &mut doc).unwrap();
        assert!(!doc.is_dirty());
    }
}
