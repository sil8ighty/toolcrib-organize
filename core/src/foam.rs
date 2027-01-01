//! A foam board with tools cut into it: outlines and depths in, pockets,
//! warnings and a build recipe out.

use crate::outline::{self as ol, Outline};
use crate::recipe::{Axis, Loop, Node, P2, Part, cut, slab};
use crate::text;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::HashMap;

/// A plain shape with typed sizes. Its outline is worked out from them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Form {
    /// "rect", "round" or "slot"
    pub kind: String,
    pub w: f64,
    pub l: f64,
    #[serde(default)]
    pub r: f64,
}

/// A shape that can be cut, centered on its own zero with its long side
/// running front to back.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tool {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub outline: Outline,
    #[serde(default)]
    pub form: Option<Form>,
    /// How tall the real tool is when it lies down, or 0 if not known.
    #[serde(default)]
    pub thick: f64,
}

impl Tool {
    pub fn shape(&self) -> Outline {
        match &self.form {
            Some(f) if f.kind == "round" => ol::round(f.w.max(1.0)),
            Some(f) if f.kind == "slot" => ol::slot(f.w.max(1.0), f.l.max(1.0)),
            Some(f) => ol::rect(f.w.max(1.0), f.l.max(1.0), f.r),
            None => self.outline.clone(),
        }
    }
    /// The same solid outline, always anticlockwise and with room to spare.
    fn sound(&self) -> Option<Outline> {
        let o = self.shape();
        if o.len() < 2 || o.iter().flatten().any(|v| !v.is_finite()) {
            return None;
        }
        let a = ol::area(&o);
        (a.abs() > 1.0).then(|| if a < 0.0 { ol::reversed(&o) } else { o })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub id: String,
    pub tool: String,
    pub x: f64,
    pub y: f64,
    /// Degrees anticlockwise.
    pub turn: f64,
    pub flip: bool,
    /// 0 cuts all the way through.
    pub depth: f64,
    /// Room left around the tool.
    pub clear: f64,
    /// Finger notch: "none", "both", "left" or "right"
    pub grip: String,
    pub grip_d: f64,
    /// Where along the tool, from 0 at the front to 1 at the back.
    pub grip_at: f64,
}

impl Default for Item {
    fn default() -> Self {
        Item {
            id: String::new(),
            tool: String::new(),
            x: 0.0,
            y: 0.0,
            turn: 0.0,
            flip: false,
            depth: 15.0,
            clear: 1.0,
            grip: "none".into(),
            grip_d: 25.0,
            grip_at: 0.5,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Label {
    pub id: String,
    pub text: String,
    /// The pocket it belongs to. It then stands in front of that pocket, and x
    /// and y move it from there.
    #[serde(default)]
    pub of: Option<String>,
    pub x: f64,
    pub y: f64,
    #[serde(default)]
    pub turn: f64,
    pub size: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Foam {
    pub w: f64,
    pub d: f64,
    pub h: f64,
    pub corner: f64,
    /// Thickness of the top color, or 0 for foam of one color.
    pub top: f64,
    pub top_color: String,
    pub base_color: String,
    /// "foam" or "print". It sets how thin walls and floors may be.
    pub make: String,
    /// Smallest cutter that will clear the pockets, or 0 for a knife.
    pub bit: f64,
    /// Least foam between pockets, or 0 to work it out from their depth.
    pub web: f64,
    pub label_depth: f64,
    /// Which of the fonts in text.rs its letters use.
    pub font: String,
    pub tools: Vec<Tool>,
    pub items: Vec<Item>,
    pub labels: Vec<Label>,
}

impl Default for Foam {
    fn default() -> Self {
        Foam {
            w: 600.0,
            d: 400.0,
            h: 30.0,
            corner: 3.0,
            top: 3.0,
            top_color: "#2a2c30".into(),
            base_color: "#d63a2f".into(),
            make: "foam".into(),
            bit: 0.0,
            web: 0.0,
            label_depth: 1.0,
            font: "plex".into(),
            tools: vec![],
            items: vec![],
            labels: vec![],
        }
    }
}

/// One pocket in its place on the board.
#[derive(Clone, Debug, Serialize)]
pub struct Cut {
    pub id: String,
    pub depth: f64,
    pub through: bool,
    /// What is cut away. More than one when a cutter can't reach a narrow part.
    pub loops: Vec<Outline>,
    /// The tool itself, without room around it.
    pub tool: Outline,
    pub bounds: [f64; 4],
}

/// Everything cut to one depth, with pockets that run together joined.
#[derive(Clone, Debug, Serialize)]
pub struct Level {
    pub depth: f64,
    pub through: bool,
    /// Outer outline first, then any islands left standing.
    pub shapes: Vec<Vec<Outline>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Written {
    pub id: String,
    pub loops: Vec<Outline>,
    /// Center, width, height and turn of the room it takes.
    pub room: [f64; 5],
}

#[derive(Clone, Debug, Serialize)]
pub struct Warning {
    pub level: &'static str,
    pub text: String,
    pub ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Board {
    pub cuts: Vec<Cut>,
    pub levels: Vec<Level>,
    pub labels: Vec<Written>,
    pub notes: Vec<Warning>,
    /// Foam left between two pockets of the deepest depth in use.
    pub web: f64,
}

thread_local! {
    /// Room around a tool only has to be worked out once.
    static POCKETS: RefCell<HashMap<String, Vec<Outline>>> = RefCell::default();
}

/// A length inside a message. The page shows it in the user's own unit.
fn mm(v: f64) -> String {
    format!("‹{v:.2}›")
}

/// Web that foam of this depth needs. Rousseau asks for 1/4 to 3/8 in at
/// 1/2 in deep and 3/8 to 1/2 in at 1 in, Hoffmann for 12 mm or more at 40 mm.
fn foam_web(depth: f64) -> f64 {
    match depth {
        d if d <= 12.7 => 6.4,
        d if d <= 25.4 => 6.4 + (d - 12.7) / 12.7 * 3.1,
        d if d <= 40.0 => 9.5 + (d - 25.4) / 14.6 * 2.5,
        d => 12.0 + (d - 40.0) * 0.3,
    }
}

impl Foam {
    fn print(&self) -> bool {
        self.make == "print"
    }
    pub fn web_at(&self, depth: f64) -> f64 {
        match self.web {
            w if w > 0.0 => w,
            _ if self.print() => 1.6,
            _ => foam_web(depth),
        }
    }
    fn floor(&self) -> f64 {
        if self.print() { 1.0 } else { 5.0 }
    }
    fn tool(&self, id: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| t.id == id)
    }
    fn deep(&self, i: &Item) -> (f64, bool) {
        if i.depth <= 0.0 || i.depth >= self.h - 0.05 { (self.h, true) } else { (i.depth, false) }
    }

    fn sane(&self) -> Result<(), String> {
        let all = [self.w, self.d, self.h, self.corner, self.top, self.bit, self.web, self.label_depth];
        if all.iter().any(|v| !v.is_finite()) || self.w < 20.0 || self.d < 20.0 || self.h < 2.0 {
            return Err("The foam needs a length, width and thickness.".into());
        }
        if self.w.max(self.d) > 5000.0 || self.h > 300.0 {
            return Err("That foam is too big.".into());
        }
        let odd = |i: &Item| [i.x, i.y, i.turn, i.depth, i.clear, i.grip_d, i.grip_at].iter().any(|v| !v.is_finite());
        if self.items.iter().any(odd) {
            return Err("A pocket has a size that is not a number.".into());
        }
        Ok(())
    }

    /// The pocket at its own zero.
    fn pocket(&self, i: &Item, t: &Tool) -> Result<Vec<Outline>, String> {
        let shape = t.sound().ok_or_else(|| format!("{} has no outline to cut.", t.name))?;
        let key = serde_json::to_string(&(&shape, i.clear, &i.grip, i.grip_d, i.grip_at, self.bit)).unwrap_or_default();
        if let Some(l) = POCKETS.with_borrow(|m| m.get(&key).cloned()) {
            return Ok(l);
        }
        let clear = i.clear.clamp(-3.0, 30.0);
        let mut main = ol::grown(&shape, clear).ok_or_else(|| format!("{} is too small to cut with this fit.", t.name))?;
        if i.grip != "none" {
            let r = i.grip_d.clamp(8.0, 80.0) / 2.0;
            let b = ol::bounds(&shape);
            let y = b[1] + (b[3] - b[1]) * i.grip_at.clamp(0.0, 1.0);
            // How wide the tool is where the fingers go.
            let line = ol::flat(&main, 0.05);
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            for k in 0..line.len() {
                let (a, c) = (line[k], line[(k + 1) % line.len()]);
                if a[1].max(c[1]) >= y - r * 0.6 && a[1].min(c[1]) <= y + r * 0.6 {
                    lo = lo.min(a[0].min(c[0]));
                    hi = hi.max(a[0].max(c[0]));
                }
            }
            if lo < hi {
                let past = r * 1.3;
                let (l, h) = match i.grip.as_str() {
                    "left" => (lo - past, (lo + hi) / 2.0),
                    "right" => ((lo + hi) / 2.0, hi + past),
                    _ => (lo - past, hi + past),
                };
                let notch = ol::placed(&ol::slot(2.0 * r, (h - l).max(2.0 * r)), false, 90.0, (l + h) / 2.0, y);
                if let Some((o, _)) = ol::joined(&main, &notch) {
                    main = o;
                }
            }
        }
        let mut out = vec![main];
        // A round cutter can't get into corners tighter than itself.
        if self.bit > 0.01 {
            let r = self.bit / 2.0;
            out = ol::offset(&out[0], -r).iter().filter_map(|o| ol::grown(o, r)).collect();
            if out.is_empty() {
                return Err(format!("A {} cutter is too big for {}.", mm(self.bit), t.name));
            }
        }
        POCKETS.with_borrow_mut(|m| {
            if m.len() > 400 {
                m.clear();
            }
            m.insert(key, out.clone());
        });
        Ok(out)
    }

    pub fn board(&self) -> Result<Board, String> {
        self.sane()?;
        let mut notes = vec![];
        let mut say = |level, text: String, ids: Vec<String>| notes.push(Warning { level, text, ids });
        let mut cuts: Vec<Cut> = vec![];
        let mut names = vec![];
        let mut traced = vec![];
        for i in &self.items {
            let Some(t) = self.tool(&i.tool) else {
                continue;
            };
            let local = match self.pocket(i, t) {
                Ok(l) => l,
                Err(e) => {
                    say("warn", e, vec![i.id.clone()]);
                    continue;
                }
            };
            let put = |o: &Outline| ol::placed(o, i.flip, i.turn, i.x, i.y);
            let loops: Vec<Outline> = local.iter().map(put).collect();
            let shape = t.sound().unwrap_or_default();
            let b = limits(&loops);
            let (depth, through) = self.deep(i);
            if self.bit > 0.01 {
                let hole: Vec<Vec<P2>> = local.iter().map(|l| ol::flat(l, 0.02)).collect();
                let stuck = ol::flat(&shape, 0.05).iter().any(|p| !hole.iter().any(|h| ol::inside(*p, h) || (0..h.len()).any(|k| ol::to_line(*p, h[k], h[(k + 1) % h.len()]) < 0.05)));
                if stuck {
                    say("warn", format!("A {} cutter can’t reach every corner of {}, so it won’t go in. Use a smaller cutter or more clearance.", mm(self.bit), t.name), vec![i.id.clone()]);
                }
            }
            names.push(t.name.clone());
            traced.push(t.form.is_none());
            cuts.push(Cut {
                id: i.id.clone(),
                depth,
                through,
                loops,
                tool: put(&shape),
                bounds: b,
            });
        }

        // Walls, floors and edges.
        let flat: Vec<Vec<Vec<P2>>> = cuts.iter().map(|c| c.loops.iter().map(|l| ol::flat(l, 0.05)).collect()).collect();
        for (k, c) in cuts.iter().enumerate() {
            let id = vec![c.id.clone()];
            let edge = c.bounds[0].min(c.bounds[1]).min(self.w - c.bounds[2]).min(self.d - c.bounds[3]);
            let want = self.web_at(c.depth);
            if edge < -0.01 {
                say("warn", format!("{} runs off the edge of the foam", names[k]), id.clone());
            } else if edge < want - 0.05 {
                say("warn", format!("{} is only {} from the edge. Leave {}", names[k], mm(edge), mm(want)), id.clone());
            }
            let left = self.h - c.depth;
            if !c.through && left < self.floor() - 0.01 {
                say("warn", format!("Only {} of foam is left under {}. Leave {}, or cut it through", mm(left), names[k], mm(self.floor())), id.clone());
            }
            if self.top > 0.0 && c.depth < self.top - 0.01 {
                say("info", format!("{} doesn’t reach the second color", names[k]), id);
            }
            for j in 0..k {
                let want = want.max(self.web_at(cuts[j].depth));
                let near = flat[k].iter().flat_map(|a| flat[j].iter().map(move |b| ol::gap(a, b, want))).fold(want, f64::min);
                let ids = vec![cuts[j].id.clone(), c.id.clone()];
                if near <= 0.0 {
                    // A plain shape over a tool is how people cut their own finger room.
                    if traced[k] && traced[j] {
                        say("warn", format!("{} and {} run into each other", names[j], names[k]), ids);
                    }
                } else if near < want - 0.05 {
                    say("warn", format!("Only {} of foam between {} and {}. Leave {}", mm(near), names[j], names[k], mm(want)), ids);
                }
            }
        }

        let mut labels = vec![];
        for l in &self.labels {
            let Some(t) = text::layout(&self.font, &l.text, l.size.clamp(2.0, 100.0)) else {
                continue;
            };
            let [x, y] = match &l.of {
                None => [l.x, l.y],
                Some(id) => match cuts.iter().find(|c| c.id == *id) {
                    Some(c) => under(l, &t, c.bounds),
                    None => continue,
                },
            };
            let loops: Vec<Outline> = t.outlines(x, y, l.turn.to_radians()).iter().flatten().map(from_loop).collect();
            let room = [x, y, t.width, t.tall, l.turn];
            let b = ol::placed(&ol::rect(t.width, t.tall, 0.0), false, l.turn, x, y);
            let f = ol::flat(&b, 0.1);
            if f.iter().any(|p| p[0] < 0.0 || p[1] < 0.0 || p[0] > self.w || p[1] > self.d) {
                say("warn", format!("The label “{}” runs off the foam", l.text), vec![l.id.clone()]);
            } else if let Some(k) = (0..cuts.len()).find(|k| flat[*k].iter().any(|c| ol::gap(c, &f, 0.5) <= 0.0)) {
                say("warn", format!("The label “{}” is over the pocket for {}", l.text, names[k]), vec![l.id.clone()]);
            }
            labels.push(Written {
                id: l.id.clone(),
                loops,
                room,
            });
        }
        let web = cuts.iter().map(|c| self.web_at(c.depth)).fold(self.web_at(0.0), f64::max);
        Ok(Board {
            levels: levels(&cuts),
            cuts,
            labels,
            notes,
            web,
        })
    }

    /// Solid parts, with the front left corner of the foam at zero.
    pub fn parts(&self) -> Result<Vec<Part>, String> {
        let b = self.board()?;
        // The view centers what it shows, so the recipe is centered too.
        let (cx, cy) = (self.w / 2.0, self.d / 2.0);
        let shift = |o: &Outline| -> Outline { o.iter().map(|v| [v[0] - cx, v[1] - cy, v[2]]).collect() };
        let hole = |l: &Level, z0: f64, z1: f64| -> Vec<Node> {
            let floor = if l.through { -1.0 } else { self.h - l.depth };
            if floor >= z1 - 1e-6 {
                return vec![];
            }
            let at = if floor <= z0 { z0 - 1.0 } else { floor };
            l.shapes
                .iter()
                .map(|s| Node::Prism {
                    axis: Axis::Z,
                    at,
                    h: z1 + 1.0 - at,
                    loops: s.iter().map(|o| ol::to_loop(&shift(o))).collect(),
                })
                .collect()
        };
        let deep = self.label_depth.clamp(0.2, self.h / 2.0);
        let words: Vec<Node> = if self.labels.is_empty() {
            vec![]
        } else {
            self.labels
                .iter()
                .filter(|l| b.labels.iter().any(|w| w.id == l.id))
                .filter_map(|l| {
                    let w = b.labels.iter().find(|w| w.id == l.id)?;
                    Some(text::layout(&self.font, &l.text, l.size.clamp(2.0, 100.0))?.turned(w.room[0] - cx, w.room[1] - cy, self.h - deep, deep + 1.0, l.turn.to_radians()))
                })
                .collect()
        };
        let sheet = |z0: f64, z1: f64, top: bool| {
            let mut tools: Vec<Node> = b.levels.iter().flat_map(|l| hole(l, z0, z1)).collect();
            if top {
                tools.extend(words.clone());
            }
            cut(slab(0.0, 0.0, self.w, self.d, self.corner.clamp(0.02, self.w.min(self.d) / 2.0 - 0.1), z0, z1 - z0), tools)
        };
        let part = |name: &str, node, color: &String| Part {
            name: name.into(),
            role: "foam",
            count: 1,
            copies: vec![],
            node,
            zone: "body",
            color: Some(color.clone()),
            bed: None,
            motion: None,
        };
        Ok(if self.top > 0.05 && self.top < self.h - 0.05 && deep <= self.top {
            let seam = self.h - self.top;
            vec![part("Base color", sheet(0.0, seam, false), &self.base_color), part("Top color", sheet(seam, self.h, true), &self.top_color)]
        } else {
            vec![part("Foam", sheet(0.0, self.h, true), &self.top_color)]
        })
    }

    /// The board as one solid piece, or cut into tiles that fit a printer.
    pub fn whole(&self, bed: Option<[f64; 2]>) -> Result<Vec<Part>, String> {
        let plain = Foam { top: 0.0, ..self.clone() };
        let one = plain.parts()?.remove(0);
        let Some(bed) = bed else {
            return Ok(vec![one]);
        };
        let split = |size: f64, bed: f64| ((size - 0.01) / bed.max(20.0)).ceil().max(1.0) as usize;
        // Turned a quarter, a tile may fit where it did not before.
        let (a, t) = ((split(self.w, bed[0]), split(self.d, bed[1])), (split(self.w, bed[1]), split(self.d, bed[0])));
        let (nx, ny) = if t.0 * t.1 < a.0 * a.1 { t } else { a };
        if nx * ny == 1 {
            return Ok(vec![one]);
        }
        let (tw, td) = (self.w / nx as f64, self.d / ny as f64);
        let mut out = vec![];
        for y in 0..ny {
            for x in 0..nx {
                let (l, f) = (x as f64 * tw - self.w / 2.0, y as f64 * td - self.d / 2.0);
                let grow = |v: f64, end: bool| if end { v } else { 0.0 };
                let (l0, l1) = (l - grow(5.0, x == 0), l + tw + grow(5.0, x + 1 == nx));
                let (f0, f1) = (f - grow(5.0, y == 0), f + td + grow(5.0, y + 1 == ny));
                let tile = crate::recipe::bar(l0, f0, -5.0, l1, f1, self.h + 5.0);
                out.push(Part {
                    name: format!("Piece {} of {}", out.len() + 1, nx * ny),
                    node: Node::Common {
                        a: Box::new(one.node.clone()),
                        b: Box::new(tile),
                    },
                    ..one.clone()
                });
            }
        }
        Ok(out)
    }

    /// An open place for one more pocket: x, y and turn. Tries it as it lies,
    /// then a quarter turn on.
    pub fn spot(&self, item: &Item) -> Result<Option<[f64; 3]>, String> {
        self.sane()?;
        let mut grid = Grid::new(self);
        for i in self.items.iter().filter(|i| i.id != item.id) {
            grid.fill(self, i)?;
        }
        Ok(grid.find(self, item)?.map(|(p, _)| p))
    }

    /// New places for everything, biggest first. Says what did not go in.
    pub fn arrange(&self) -> Result<(Vec<Item>, Vec<String>), String> {
        self.sane()?;
        let mut order: Vec<(f64, usize)> = vec![];
        for (k, i) in self.items.iter().enumerate() {
            let size = self.tool(&i.tool).and_then(Tool::sound).map_or(0.0, |o| {
                let b = ol::bounds(&o);
                (b[3] - b[1]).max(b[2] - b[0]) * 3.0 + (b[3] - b[1]).min(b[2] - b[0])
            });
            order.push((size, k));
        }
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let (mut out, mut left) = (self.items.clone(), vec![]);
        let mut grid = Grid::new(self);
        for (_, k) in order {
            // Everything starts square to the board.
            let i = Item { turn: (self.items[k].turn / 90.0).round() * 90.0, ..self.items[k].clone() };
            match grid.find(self, &i)? {
                Some((p, _)) => {
                    out[k] = Item { x: p[0], y: p[1], turn: p[2], ..i };
                    grid.fill(self, &out[k])?;
                }
                None => left.push(i.id.clone()),
            }
        }
        Ok((out, left))
    }

    /// Everything an item takes up, at its own place: pocket and labels.
    fn takes(&self, i: &Item) -> Result<Vec<Outline>, String> {
        let Some(t) = self.tool(&i.tool) else {
            return Ok(vec![]);
        };
        let mut all: Vec<Outline> = self.pocket(i, t)?.iter().map(|o| ol::placed(o, i.flip, i.turn, i.x, i.y)).collect();
        let b = limits(&all);
        for l in self.labels.iter().filter(|l| l.of.as_ref() == Some(&i.id)) {
            if let Some(t) = text::layout(&self.font, &l.text, l.size.clamp(2.0, 100.0)) {
                let [x, y] = under(l, &t, b);
                all.push(ol::placed(&ol::rect(t.width, t.tall, 0.0), false, l.turn, x, y));
            }
        }
        Ok(all)
    }
}

fn limits(all: &[Outline]) -> [f64; 4] {
    let join = |a: [f64; 4], b: [f64; 4]| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
    all.iter().map(|o| ol::bounds(o)).reduce(join).unwrap_or_default()
}

/// Where a label goes in front of its pocket.
fn under(l: &Label, t: &text::Text, b: [f64; 4]) -> [f64; 2] {
    let (s, c) = l.turn.to_radians().sin_cos();
    let half = (t.width * s).abs() / 2.0 + (t.tall * c).abs() / 2.0;
    [(b[0] + b[2]) / 2.0 + l.x, b[1] - 3.0 - half + l.y]
}

fn from_loop(l: &Loop) -> Outline {
    use crate::recipe::Seg;
    let mut out: Outline = vec![];
    let mut at = l.start;
    for s in &l.segs {
        match s {
            Seg::Line(p) => {
                out.push([at[0], at[1], 0.0]);
                at = *p;
            }
            Seg::Arc(m, p) => {
                // The middle stands off the chord by half the bulge times its length.
                let (dx, dy) = (p[0] - at[0], p[1] - at[1]);
                let sq = (dx * dx + dy * dy).max(1e-18);
                let k = 2.0 * ((m[0] - (at[0] + p[0]) / 2.0) * dy - (m[1] - (at[1] + p[1]) / 2.0) * dx) / sq;
                out.push([at[0], at[1], k]);
                at = *p;
            }
        }
    }
    if (at[0] - l.start[0]).hypot(at[1] - l.start[1]) > 1e-6 {
        out.push([at[0], at[1], 0.0]);
    }
    out
}

/// Joins pockets of the same depth that overlap, so nothing is cut twice.
fn levels(cuts: &[Cut]) -> Vec<Level> {
    let mut out: Vec<Level> = vec![];
    for c in cuts {
        let at = match out.iter().position(|l| l.through == c.through && (l.depth - c.depth).abs() < 0.005) {
            Some(k) => k,
            None => {
                out.push(Level {
                    depth: c.depth,
                    through: c.through,
                    shapes: vec![],
                });
                out.len() - 1
            }
        };
        for l in &c.loops {
            let (mut now, mut holes): (Outline, Vec<Outline>) = (l.clone(), vec![]);
            let mut rest = vec![];
            for s in std::mem::take(&mut out[at].shapes) {
                let apart = ol::gap(&ol::flat(&s[0], 0.03), &ol::flat(&now, 0.03), 0.01) > 0.0;
                match if apart { None } else { ol::joined(&s[0], &now) } {
                    None => rest.push(s),
                    Some((o, made)) => {
                        // An island stays only where the other pocket leaves it.
                        let mut kept: Vec<Outline> = s[1..].iter().flat_map(|h| ol::minus(h, &now)).collect();
                        kept.extend(holes.drain(..).flat_map(|h| ol::minus(&h, &s[0])));
                        kept.extend(made);
                        holes = kept.into_iter().filter(|h| ol::area(h).abs() > 0.05).collect();
                        now = o;
                    }
                }
            }
            let ccw = |o: Outline| if ol::area(&o) < 0.0 { ol::reversed(&o) } else { o };
            rest.push(std::iter::once(now).chain(holes).map(ccw).collect());
            out[at].shapes = rest;
        }
    }
    out.sort_by(|a, b| b.through.cmp(&a.through).then(b.depth.total_cmp(&a.depth)));
    out
}

/// The board in small squares, one bit each, for finding open places.
struct Grid {
    step: f64,
    nx: usize,
    ny: usize,
    words: usize,
    bits: Vec<u64>,
}

impl Grid {
    fn new(f: &Foam) -> Grid {
        let step = (f.w.max(f.d) / 500.0).max(2.0);
        let (nx, ny) = ((f.w / step) as usize, (f.d / step) as usize);
        let words = nx.div_ceil(64);
        Grid {
            step,
            nx,
            ny,
            words,
            bits: vec![0; words * ny],
        }
    }

    /// Squares whose center is in an outline, row by row.
    fn rows(&self, all: &[Outline], mut each: impl FnMut(i64, i64, i64)) {
        for o in all {
            let p = ol::flat(o, 0.1);
            let (lo, hi) = p.iter().fold((f64::MAX, f64::MIN), |a, q| (a.0.min(q[1]), a.1.max(q[1])));
            for y in (lo / self.step - 0.5).ceil() as i64..=(hi / self.step - 0.5).floor() as i64 {
                let v = (y as f64 + 0.5) * self.step;
                let mut xs: Vec<f64> = (0..p.len())
                    .map(|i| (p[i], p[(i + 1) % p.len()]))
                    .filter(|(a, b)| (a[1] > v) != (b[1] > v))
                    .map(|(a, b)| a[0] + (v - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
                    .collect();
                xs.sort_by(f64::total_cmp);
                for c in xs.as_chunks::<2>().0 {
                    let (a, b) = ((c[0] / self.step - 0.5).ceil() as i64, (c[1] / self.step - 0.5).floor() as i64);
                    if a <= b {
                        each(y, a, b);
                    }
                }
            }
        }
    }

    fn fill(&mut self, f: &Foam, i: &Item) -> Result<(), String> {
        // Half a square's diagonal, so thin tools can't slip between centers.
        let grown: Vec<Outline> = f.takes(i)?.iter().filter_map(|o| ol::grown(o, self.step * 0.71)).collect();
        let mut on = vec![];
        self.rows(&grown, |y, a, b| on.push((y, a, b)));
        for (y, a, b) in on {
            if y >= 0 && (y as usize) < self.ny {
                for x in a.max(0)..=b.min(self.nx as i64 - 1) {
                    self.bits[y as usize * self.words + x as usize / 64] |= 1 << (x % 64);
                }
            }
        }
        Ok(())
    }

    /// The open place nearest the back left corner, and how far back it is.
    fn find(&self, f: &Foam, i: &Item) -> Result<Option<([f64; 3], f64)>, String> {
        let web = f.web_at(f.deep(i).0);
        let mut best: Option<([f64; 3], f64)> = None;
        for quarter in [0.0, 90.0] {
            // Its label stays under it, so only the pocket turns.
            let at = Item { x: 0.0, y: 0.0, turn: (i.turn + quarter).rem_euclid(360.0), ..i.clone() };
            let own = f.takes(&at)?;
            if own.is_empty() {
                return Ok(None);
            }
            let b = limits(&own);
            let (x0, x1, y0, y1) = (web - b[0], f.w - web - b[2], web - b[1], f.d - web - b[3]);
            if x1 < x0 - 1e-9 || y1 < y0 - 1e-9 {
                continue;
            }
            // Its own squares, with the web already around them.
            let wide: Vec<Outline> = own.iter().filter_map(|o| ol::grown(o, web + self.step * 0.71 + 0.05)).collect();
            let mut rows: Vec<(i64, i64, i64)> = vec![];
            self.rows(&wide, |y, a, b| rows.push((y, a, b)));
            // The middle rows are the likeliest to hit something.
            rows.sort_by_key(|r| r.0.abs());
            let (nx, ny) = (((x1 - x0) / self.step) as i64, ((y1 - y0) / self.step) as i64);
            // Whole squares keep the grid true, so start on one.
            let (sx, sy) = ((x0 / self.step).ceil() as i64, (y1 / self.step).floor() as i64);
            'rows: for j in 0..=ny {
                let oy = sy - j;
                let y = oy as f64 * self.step;
                if y < y0 - 1e-9 {
                    break;
                }
                // Left edge first within a strip, but a place farther back wins.
                let front = y1 - y + (b[3] - b[1]);
                if best.as_ref().is_some_and(|w| front >= w.1) {
                    break;
                }
                for k in 0..=nx {
                    let ox = sx + k;
                    let x = ox as f64 * self.step;
                    if x > x1 + 1e-9 {
                        break;
                    }
                    if !rows.iter().any(|(ry, a, c)| self.hit(ry + oy, a + ox, c + ox)) {
                        best = Some(([x, y, at.turn], front));
                        break 'rows;
                    }
                }
            }
        }
        Ok(best)
    }

    fn hit(&self, y: i64, a: i64, b: i64) -> bool {
        if y < 0 || y >= self.ny as i64 || b < 0 || a >= self.nx as i64 {
            return false;
        }
        let (a, b) = (a.max(0) as usize, b.min(self.nx as i64 - 1) as usize);
        let row = &self.bits[y as usize * self.words..(y as usize + 1) * self.words];
        let (wa, wb) = (a / 64, b / 64);
        let (first, last) = (u64::MAX << (a % 64), u64::MAX >> (63 - b % 64));
        if wa == wb {
            return row[wa] & first & last != 0;
        }
        row[wa] & first != 0 || row[wb] & last != 0 || row[wa + 1..wb].iter().any(|w| *w != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrench() -> Outline {
        // A box end, a shank and an open end, 180 mm long.
        let shank = ol::rect(9.0, 150.0, 1.0);
        let a = ol::joined(&shank, &ol::placed(&ol::round(24.0), false, 0.0, 0.0, 78.0)).unwrap().0;
        let b = ol::joined(&a, &ol::placed(&ol::round(28.0), false, 0.0, 0.0, -76.0)).unwrap().0;
        ol::minus(&b, &ol::placed(&ol::rect(12.0, 20.0, 0.0), false, 15.0, 0.0, -84.0)).remove(0)
    }
    fn tool(id: &str, outline: Outline) -> Tool {
        Tool { id: id.into(), name: id.into(), outline, form: None, thick: 8.0 }
    }
    fn item(id: &str, tool: &str, x: f64, y: f64) -> Item {
        Item { id: id.into(), tool: tool.into(), x, y, ..Default::default() }
    }

    #[test]
    fn pockets_leave_the_room_asked_for() {
        let mut f = Foam { tools: vec![tool("w", wrench())], items: vec![item("a", "w", 100.0, 200.0)], ..Default::default() };
        for clear in [0.0, 0.5, 1.0, 2.5, 6.0] {
            f.items[0].clear = clear;
            let b = f.board().unwrap();
            let (c, t) = (ol::flat(&b.cuts[0].loops[0], 0.01), ol::flat(&b.cuts[0].tool, 0.01));
            let least = t.iter().map(|p| (0..c.len()).map(|i| ol::to_line(*p, c[i], c[(i + 1) % c.len()])).fold(f64::MAX, f64::min)).fold(f64::MAX, f64::min);
            assert!((least - clear).abs() < 0.03, "{least} for {clear}");
        }
    }

    #[test]
    fn a_finger_notch_goes_past_the_tool() {
        let mut f = Foam { tools: vec![tool("w", wrench())], items: vec![item("a", "w", 300.0, 200.0)], ..Default::default() };
        let w = |f: &Foam| { let b = f.board().unwrap().cuts[0].bounds; (300.0 - b[0], b[2] - 300.0) };
        let plain = w(&f);
        f.items[0].grip = "both".into();
        let both = w(&f);
        assert!(both.0 > plain.0 + 5.0 && both.1 > plain.1 + 5.0, "{plain:?} {both:?}");
        f.items[0].grip = "left".into();
        let left = w(&f);
        assert!(left.0 > plain.0 + 5.0 && (left.1 - plain.1).abs() < 0.01);
        assert_eq!(f.board().unwrap().cuts[0].loops.len(), 1);
    }

    #[test]
    fn trouble_is_reported() {
        let mut f = Foam { tools: vec![tool("w", wrench())], items: vec![item("a", "w", 100.0, 200.0), item("b", "w", 134.0, 200.0)], ..Default::default() };
        let texts = |f: &Foam| f.board().unwrap().notes.into_iter().map(|n| n.text).collect::<Vec<_>>();
        assert!(texts(&f)[0].starts_with("Only ‹4.0"), "{:?}", texts(&f));
        f.items[1].x = 120.0;
        assert_eq!(texts(&f), ["w and w run into each other"]);
        f.items[1].x = 595.0;
        assert_eq!(texts(&f), ["w runs off the edge of the foam"]);
        f.items[1].x = 300.0;
        assert!(texts(&f).is_empty());
        f.items[1].depth = 27.0;
        assert!(texts(&f)[0].contains("left under w"));
        f.items[1].depth = 0.0;
        assert!(texts(&f).is_empty() && f.board().unwrap().levels[0].through);
        f.items[1].depth = 15.0;
        f.items[1].clear = 0.5;
        f.bit = 12.0;
        assert!(texts(&f).iter().any(|t| t.contains("can’t reach")), "{:?}", texts(&f));
    }

    #[test]
    fn pockets_of_one_depth_join() {
        let f = Foam {
            tools: vec![
                tool("w", wrench()),
                Tool { form: Some(Form { kind: "round".into(), w: 30.0, l: 30.0, r: 0.0 }), ..tool("r", vec![]) },
            ],
            items: vec![item("a", "w", 100.0, 200.0), item("b", "r", 108.0, 200.0), Item { depth: 9.0, ..item("c", "r", 104.0, 130.0) }],
            ..Default::default()
        };
        let b = f.board().unwrap();
        assert!(b.notes.is_empty(), "{:?}", b.notes);
        assert_eq!(b.levels.iter().map(|l| (l.depth, l.shapes.len())).collect::<Vec<_>>(), [(15.0, 1), (9.0, 1)]);
        let sum = b.cuts[..2].iter().map(|c| ol::area(&c.loops[0])).sum::<f64>();
        let one = ol::area(&b.levels[0].shapes[0][0]);
        assert!(one < sum - 100.0 && one > ol::area(&b.cuts[0].loops[0]));
    }

    #[test]
    fn arranging_leaves_no_trouble() {
        let mut f = Foam { tools: vec![tool("w", wrench()), tool("s", ol::rect(32.0, 210.0, 12.0)), tool("p", ol::rect(55.0, 160.0, 20.0))], ..Default::default() };
        for k in 0..15 {
            f.items.push(Item { turn: 20.0, ..item(&k.to_string(), ["w", "s", "p"][k % 3], 50.0, 50.0) });
        }
        f.labels = f.items.iter().step_by(4).map(|i| Label { id: format!("l{}", i.id), text: "19 mm".into(), of: Some(i.id.clone()), x: 0.0, y: 0.0, turn: 0.0, size: 6.0 }).collect();
        let (items, left) = f.arrange().unwrap();
        f.items = items.into_iter().filter(|i| !left.contains(&i.id)).collect();
        assert!(left.is_empty(), "{left:?}");
        let b = f.board().unwrap();
        assert!(b.notes.is_empty(), "{:?}", b.notes);
        // One more finds a place by itself, or is told there is none.
        let extra = item("x", "w", 0.0, 0.0);
        if let Some(p) = f.spot(&extra).unwrap() {
            f.items.push(Item { x: p[0], y: p[1], turn: p[2], ..extra });
            assert!(f.board().unwrap().notes.is_empty());
        }
    }

    #[test]
    fn labels_stand_in_front_of_their_pocket() {
        let mut f = Foam { tools: vec![tool("w", wrench())], items: vec![item("a", "w", 300.0, 200.0)], ..Default::default() };
        f.labels.push(Label { id: "l".into(), text: "3/4".into(), of: Some("a".into()), x: 0.0, y: 0.0, turn: 0.0, size: 8.0 });
        for turn in [0.0, 45.0, 90.0] {
            f.items[0].turn = turn;
            let b = f.board().unwrap();
            assert!(b.notes.is_empty(), "{:?}", b.notes);
            assert!(b.labels[0].room[1] < b.cuts[0].bounds[1] && b.labels[0].loops.len() >= 4);
        }
    }
}
