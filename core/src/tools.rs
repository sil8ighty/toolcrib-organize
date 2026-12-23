//! Organizers built from a size table: sockets, wrenches, collets and, in
//! cutter.rs, end mills and drills.
//!
//! Every reference tool is drawn from the same resolved table that sizes its
//! place, so what is shown is what is held.

use crate::bin::Base;
use crate::rails::channel;
use crate::recipe::*;
use crate::rim::Rim;
use crate::sizing::{Cell, Row, Source, nominal, resolve};
use crate::text;
use crate::units::{INCH, Unit, both, trim};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(crate) const EPS: f64 = 0.01;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Rack {
    pub base: Base,
    /// "mm" or "in": how the sizes themselves are named.
    pub system: String,
    pub sizes: Vec<Row>,
    /// Rows of tools, front to back.
    pub lines: usize,
    /// Put the smallest at the left.
    pub small_first: bool,
    /// Added to the tool diameter or thickness.
    pub fit: f64,
    /// Space left between neighbouring tools for fingers.
    pub gap: f64,
    /// How deep each tool sits.
    pub seat: f64,
    /// Rise of each row over the one in front.
    pub step: f64,
    /// "up" stands the socket with its hex end up, and a cutter with its
    /// cutting end up. A lying cutter then has its shank at the front.
    pub hex: String,
    pub points: u32,
    pub drive: f64,
    /// Magnet under each pocket.
    pub hold_magnet: bool,
    /// "raised", "top" (raised, printed in a second color), "inlay" (flush,
    /// second color), "engraved" or "none"
    pub label_style: String,
    pub label_size: f64,
    /// Which way wrench numbers read: "auto", "across" or "along" the wrench.
    pub label_turn: String,

    /// "sharp", "chamfer" or "round"
    pub edge: String,
    pub edge_size: f64,

    /// Wrenches leaned back from upright: "none", "all" or "long".
    pub lean: String,
    pub lean_deg: f64,
    /// With "long", lean those longer than this. 0 takes the longer half.
    pub lean_over: f64,
    /// Height to fit under, tools included. 0 uses `lean_deg` as given.
    pub lean_fit: f64,

    /// Which collets these are, such as "ER20". Empty for anything else.
    pub series: String,

    /// How cutters are kept: "lay" in a tray, in a "case" each, or "stand".
    pub hold: String,
    /// "mill", "ball", "chamfer" or "drill"
    pub cutter: String,
    /// Share of a lying cutter that sits below the dividers.
    pub sunk: f64,
    /// Leave a trough at the front, so pressing one end lifts the other.
    pub tip_up: bool,
    /// How long that trough is. 0 suits it to the cutters.
    pub finger: f64,
    /// Printed large along the front.
    pub title: String,
    /// Cutters: start a new row for each group of the same size, ignoring `lines`.
    pub by_group: bool,
    /// With `by_group`, the most in one row before it wraps. 0 for no limit.
    pub wrap: usize,
    /// Print the size at every cutter instead of once for each group.
    pub label_each: bool,
    /// The group each tool belongs to, once quantities are written out.
    #[serde(skip)]
    pub(crate) group: Vec<usize>,

    #[serde(flatten)]
    pub rim: Rim,
}

impl Default for Rack {
    fn default() -> Self {
        Rack {
            base: Base {
                kind: "flat".into(),
                ..Base::default()
            },
            system: "mm".into(),
            sizes: vec![],
            lines: 1,
            small_first: true,
            fit: 0.6,
            gap: 3.0,
            seat: 14.0,
            step: 0.0,
            hex: "up".into(),
            points: 6,
            drive: 9.525,
            hold_magnet: false,
            label_style: "top".into(),
            label_size: 5.0,
            label_turn: "auto".into(),
            edge: "chamfer".into(),
            edge_size: 1.0,
            lean: "none".into(),
            lean_deg: 45.0,
            lean_over: 0.0,
            lean_fit: 0.0,
            series: String::new(),
            hold: "lay".into(),
            cutter: "mill".into(),
            sunk: 0.5,
            tip_up: true,
            finger: 0.0,
            title: String::new(),
            by_group: false,
            wrap: 0,
            label_each: false,
            group: vec![],
            rim: Rim::default(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Resolved {
    pub size: String,
    pub label: String,
    pub nominal: f64,
    pub dims: BTreeMap<String, Cell>,
}

pub struct Out {
    pub parts: Vec<Part>,
    pub refs: Vec<Reference>,
    pub rows: Vec<Resolved>,
    pub size: [f64; 3],
    pub notes: Vec<Note>,
    pub swap: Option<f64>,
    /// Top of the tools, when known better than their outside boxes tell.
    pub tall: Option<f64>,
}

/// One label: its text, centre, height, longest length, turn and letter size.
pub(crate) struct Tag {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub room: f64,
    pub turn: f64,
    pub size: f64,
}

/// How far raised text stands up.
pub const RAISE: f64 = 0.6;

/// Tells the user how many filament changes colored labels need.
pub fn swaps(style: &str, heights: &[f64], top: f64, notes: &mut Vec<Note>) -> Option<f64> {
    if !matches!(style, "raised" | "top") || heights.is_empty() {
        return None;
    }
    if heights.iter().all(|z| (z - top).abs() < EPS) {
        notes.push(info(format!(
            "The labels are the last layers printed. To color them all, change filament once, at {}.",
            both(top)
        )));
        return Some(top);
    }
    None
}

pub(crate) type Columns = BTreeMap<&'static str, Vec<Cell>>;

/// A rule of thumb used only where nothing is known: given a row number and
/// what is already resolved, return a value.
pub(crate) type Guess<'a> = &'a dyn Fn(usize, &Columns) -> f64;

fn named(rows: &[Row], what: &str, bad: impl Fn(usize) -> bool) -> (String, Vec<usize>) {
    let hit: Vec<usize> = (0..rows.len()).filter(|i| bad(*i)).collect();
    let mut names: Vec<&str> = hit.iter().take(6).map(|i| rows[*i].size.as_str()).collect();
    if hit.len() > 6 {
        names.push("more");
    }
    (format!("{what}{}", names.join(", ")), hit)
}

/// Tools shared out over lines, and how their numbers are printed.
pub(crate) struct Lanes {
    /// Numbers run front to back.
    pub along: bool,
    /// Depth of the strip the numbers take.
    pub strip: f64,
    /// Width each tool takes.
    pub wide: Vec<f64>,
    pub lines: Vec<Vec<usize>>,
}

impl Rack {
    fn unit(&self) -> Unit {
        Unit::parse(&self.system)
    }

    pub(crate) fn nominal(&self, r: &Row) -> Option<f64> {
        nominal(&r.size, self.unit())
    }

    pub(crate) fn table(&self, dims: &[(&'static str, Guess)]) -> Result<(Vec<f64>, Columns), String> {
        if self.sizes.is_empty() {
            return Err("Add at least one size.".into());
        }
        if self.sizes.len() > 200 {
            return Err("One organizer holds up to 200 tools.".into());
        }
        let nom = self
            .sizes
            .iter()
            .map(|r| nominal(&r.size, self.unit()).ok_or(format!("\"{}\" is not a size.", r.size)))
            .collect::<Result<Vec<_>, _>>()?;
        let mut cols = Columns::new();
        for (dim, guess) in dims {
            let col = resolve(&self.sizes, &nom, dim);
            let col = col
                .into_iter()
                .enumerate()
                .map(|(i, c)| {
                    c.unwrap_or_else(|| Cell {
                        v: guess(i, &cols),
                        s: Source::Estimated,
                    })
                })
                .collect::<Vec<_>>();
            if let Some(i) = col.iter().position(|c| !(c.v > 0.0 && c.v < 2000.0)) {
                return Err(format!(
                    "Size {} has a measurement of {} mm, which can't be right.",
                    self.sizes[i].size,
                    trim(col[i].v, 2)
                ));
            }
            cols.insert(dim, col);
        }
        Ok((nom, cols))
    }

    pub(crate) fn resolved(&self, nom: &[f64], cols: &Columns) -> Vec<Resolved> {
        (0..nom.len())
            .map(|i| Resolved {
                size: self.sizes[i].size.clone(),
                label: self.sizes[i].text().into(),
                nominal: nom[i],
                dims: cols.iter().map(|(k, v)| (k.to_string(), v[i])).collect(),
            })
            .collect()
    }

    /// Tool numbers in display order, split into lines of similar length.
    pub(crate) fn arrange(&self, nom: &[f64], width: &dyn Fn(usize) -> f64) -> Vec<Vec<usize>> {
        let mut order: Vec<usize> = (0..nom.len()).collect();
        order.sort_by(|a, b| nom[*a].total_cmp(&nom[*b]));
        if self.by_group && !self.group.is_empty() {
            let most = if self.wrap == 0 { usize::MAX } else { self.wrap };
            return order
                .chunk_by(|a, b| self.group[*a] == self.group[*b])
                .flat_map(|g| g.chunks(most))
                .map(<[usize]>::to_vec)
                .collect();
        }
        let lines = self.lines.clamp(1, order.len());
        // Smallest longest line, found by trying limits.
        let total: f64 = order.iter().map(|i| width(*i)).sum();
        let widest = order.iter().map(|i| width(*i)).fold(0.0, f64::max);
        let pack = |limit: f64| {
            let mut out: Vec<Vec<usize>> = vec![vec![]];
            let mut used = 0.0;
            for &i in &order {
                if used + width(i) > limit && !out.last().unwrap().is_empty() {
                    out.push(vec![]);
                    used = 0.0;
                }
                used += width(i);
                out.last_mut().unwrap().push(i);
            }
            out
        };
        let (mut lo, mut hi) = (widest, total + EPS);
        for _ in 0..40 {
            let mid = (lo + hi) / 2.0;
            if pack(mid).len() <= lines { hi = mid } else { lo = mid }
        }
        let mut out = pack(hi);
        if !self.small_first {
            out.iter_mut().for_each(|l| l.reverse());
        }
        out
    }

    /// Outer size of the block, and whole or half cells when it has feet.
    pub(crate) fn outline(&self, w: f64, d: f64) -> (f64, f64, f64, f64) {
        let b = &self.base;
        if !b.grid() {
            return (w, d, 0.0, 0.0);
        }
        let step = if b.half { 0.5 } else { 1.0 };
        let n = |v: f64| (((v + b.clearance) / b.pitch / step) - 1e-9).ceil() * step;
        let (nx, ny) = (n(w), n(d));
        let (ex, ey) = b.extra();
        (nx * b.pitch - b.clearance + ex, ny * b.pitch - b.clearance + ey, nx, ny)
    }

    pub(crate) fn finish(&self, body: Node, tags: Vec<Tag>, notes: &mut Vec<Note>) -> Vec<Part> {
        let mut parts = vec![];
        let (mut up, mut down) = (vec![], vec![]);
        let (mut small, mut left_off) = (false, false);
        for g in tags {
            let mut cap = g.size;
            let Some(t) = text::layout(&g.text, cap) else {
                continue;
            };
            if t.width > g.room {
                cap *= g.room / t.width;
            }
            if cap < 1.5 {
                left_off = true;
                continue;
            }
            small |= cap < 3.0;
            let Some(t) = text::layout(&g.text, cap) else {
                continue;
            };
            let at = |z: f64, h: f64| t.turned(g.x, g.y, z, h, g.turn);
            match self.label_style.as_str() {
                "engraved" => down.push(at(g.z - RAISE, 1.1)),
                "inlay" => {
                    down.push(at(g.z - RAISE, 1.1));
                    up.push(at(g.z - RAISE, RAISE));
                }
                "top" => up.push(at(g.z, RAISE)),
                "none" => {}
                _ => up.push(at(g.z - 0.3, RAISE + 0.3)),
            }
        }
        if left_off && self.label_style != "none" {
            notes.push(warn("Some labels had no room and were left off. Shorten them or widen the gap."));
        }
        if small && self.label_style != "none" {
            notes.push(warn(
                "Some labels are under 3 mm tall, which rarely prints cleanly. Widen the gap or shorten the text.",
            ));
        }
        if self.label_style == "inlay" {
            notes.push(info(
                "Flush labels share their layers with the body, so the printer changes color in every one. Raised labels need one change.",
            ));
        }
        let mut body = cut(body, down);
        let apart = matches!(self.label_style.as_str(), "inlay" | "top");
        if !up.is_empty() {
            if apart {
                parts.push(Part {
                    name: "Labels".into(),
                    role: "label",
                    count: 1,
                    copies: vec![],
                    node: fuse(up),
                    color: None,
                });
            } else {
                up.insert(0, body);
                body = fuse(up);
            }
        }
        parts.insert(
            0,
            Part {
                name: "Organizer".into(),
                role: "print",
                count: 1,
                copies: vec![],
                node: body,
                color: None,
            },
        );
        parts
    }

    pub(crate) fn edges(&self) -> Edge {
        Edge::parse(&self.edge, self.edge_size)
    }

    /// How much raised labels add to the height.
    pub(crate) fn proud(&self) -> f64 {
        if matches!(self.label_style.as_str(), "raised" | "top") {
            RAISE
        } else {
            0.0
        }
    }

    /// The solid block every pocket is cut from: one level, or stairs.
    pub(crate) fn block(&self, w: f64, d: f64, stairs: &[(f64, f64)], z0: f64) -> Vec<Node> {
        let e = self.edges();
        stairs
            .iter()
            .enumerate()
            .map(|(k, &(front, top))| {
                if k > 0 {
                    let deep = d / 2.0 - front;
                    // Starts inside the step below, so no outside edges are shared.
                    capped(
                        0.0,
                        front + deep / 2.0,
                        w,
                        deep,
                        3.75,
                        stairs[k - 1].1 - 2.0 * e.size() - 0.5,
                        top,
                        e,
                    )
                } else if self.base.grid() {
                    capped(0.0, 0.0, w, d, 3.75, z0, top, e)
                } else {
                    standing(w, d, 3.75, top, e, 0.6)
                }
            })
            .collect()
    }

    /// Round pockets in rows, shared by sockets and collets.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn round_pockets(
        &self,
        nom: Vec<f64>,
        cols: Columns,
        across: &dyn Fn(usize) -> f64,
        seat: &dyn Fn(usize) -> f64,
        pocket: &dyn Fn(usize, f64) -> f64,
        tool: &dyn Fn(usize, f64, f64, f64) -> Node,
        name: &str,
        mut notes: Vec<Note>,
    ) -> Out {
        let n = nom.len();
        let hole = |i: usize| across(i) + self.fit;
        let gap = self.gap.max(0.8); // always leave a printable wall
        // Numbers on small holes read better turned. Sockets and collets have room.
        let turns = self.label_turn == "along" || name.ends_with("mill") || name == "Drill";
        let Lanes {
            along,
            strip: tall,
            wide,
            lines,
        } = self.lanes(&nom, &hole, gap, turns);
        let cell = |i: usize| wide[i];
        let e = self.edges();
        // Neighbouring openings share the wall between them.
        let mouth = e.most((gap - 0.6) / 2.0);
        let nose = if self.step > 0.0 { e.size() } else { 0.0 };
        let strip = if self.label_style == "none" {
            0.0
        } else {
            tall + 2.4 + nose + (mouth.size() - 0.7).max(0.0)
        };
        let edge = 3f64.max(2.0 * e.size() + 0.8);
        let line_w = |l: &[usize]| l.iter().map(|i| cell(*i)).sum::<f64>() + gap * (l.len() - 1) as f64;
        let line_d = |l: &[usize]| l.iter().map(|i| hole(*i)).fold(0.0, f64::max);
        let w0 = lines.iter().map(|l| line_w(l)).fold(0.0, f64::max) + 2.0 * edge;
        let (head, title) = self.heading();
        let d0 = lines.iter().map(|l| line_d(l) + strip).sum::<f64>() + gap * (lines.len() - 1) as f64 + 2.0 * edge + head;
        let (w, d, nx, ny) = self.outline(w0.max(20.0), d0.max(20.0));
        let (mut feet, holes) = self.base.build(nx, ny, &mut notes);
        let deep = (0..n).map(seat).fold(0.0, f64::max);
        let under = if self.hold_magnet { self.base.magnet_h + 0.8 } else { 0.0 };
        let floor = if self.base.grid() { 7.0 } else { 1.6 } + under;
        let z0 = self.base.z0();
        // Spread any spare depth evenly between the lines.
        let spare = (d - d0) / (lines.len() + 1) as f64;
        let (mut y, mut tools, mut refs, mut labels) = (-d / 2.0 + edge + spare + head, vec![], vec![], vec![]);
        if head > 0.0 {
            labels.push(Tag {
                text: title,
                x: 0.0,
                y: (y - edge - head + 2.0 * e.size() + 0.4 + y) / 2.0,
                z: floor + deep,
                room: w - 2.0 * edge,
                turn: 0.0,
                size: self.title_size(),
            });
        }
        let mut stairs = vec![];
        for (k, l) in lines.iter().enumerate() {
            let top = floor + deep + self.step * k as f64;
            let ld = line_d(l);
            if k == 0 || self.step > 0.0 {
                stairs.push((y - gap / 2.0, top));
            }
            let cy = y + strip + ld / 2.0;
            // Share spare width between the tools of a full line.
            let mut x = -line_w(l) / 2.0;
            let mut at = vec![];
            for &i in l {
                let cx = x + cell(i) / 2.0;
                let z = top - seat(i);
                tools.push(opening(cx, cy, z, top, &|h| pocket(i, h), mouth));
                if self.hold_magnet && hole(i) > self.base.magnet_d {
                    tools.push(cyl(
                        cx,
                        cy,
                        z - self.base.magnet_h,
                        self.base.magnet_d / 2.0,
                        self.base.magnet_h + 0.2,
                    ));
                }
                refs.push(Reference {
                    name: format!("{name} {}", self.sizes[i].size),
                    row: i,
                    node: tool(i, cx, cy, z + EPS),
                });
                at.push(cx);
                x += cell(i) + gap;
            }
            labels.extend(self.numbers(l, &at, y + nose + 1.2 + tall / 2.0, top, along, tall, &|i| cell(i) + gap));
            y += strip + ld + gap + spare;
        }
        if self.hold_magnet && (0..n).any(|i| hole(i) <= self.base.magnet_d) {
            notes.push(info("The smallest pockets are too narrow for a magnet."));
        }
        let top = floor + deep + self.step * (lines.len() - 1) as f64;
        feet.extend(self.block(w, d, &stairs, z0));
        tools.extend(holes);
        let body = cut(fuse(feet), tools);
        let heights: Vec<f64> = labels.iter().map(|t| t.z).collect();
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        if swap.is_none() && self.proud() > 0.0 && lines.len() > 1 {
            notes.push(info(format!(
                "Each row's labels are at their own height, so coloring them takes {} filament changes. Set the step to 0 for one.",
                lines.len()
            )));
        }
        let parts = self.finish(body, labels, &mut notes);
        let rows = self.resolved(&nom, &cols);
        Out {
            parts,
            refs,
            rows,
            size: [w, d, top + self.proud()],
            notes,
            swap,
            tall: None,
        }
    }

    pub fn sockets(&self) -> Result<Out, String> {
        let length = |_: usize, _: &Columns| {
            if self.drive < 8.0 {
                22.2
            } else if self.drive < 11.0 {
                25.4
            } else {
                38.1
            }
        };
        let nom0: Vec<f64> = self.sizes.iter().map(|r| nominal(&r.size, self.unit()).unwrap_or(0.0)).collect();
        // Typical chrome socket: wall grows with size. Only used with no data at all.
        let od = |i: usize, _: &Columns| nom0[i] * 1.27 + 1.9;
        let dod = |i: usize, c: &Columns| c["od"][i].v;
        let bolt = |i: usize, _: &Columns| nom0[i] * 0.6;
        let (nom, mut cols) = self.table(&[("od", &od), ("drive_od", &dod), ("length", &length), ("bolt", &bolt)])?;
        let mut notes = vec![];
        if cols["drive_od"].iter().all(|c| c.s == Source::Estimated) {
            // No drive end given: the user means one diameter for the whole socket.
            let same: Vec<Cell> = cols["od"].clone();
            cols.insert("drive_od", same);
        }
        let v = |k: &str, i: usize| cols[k][i].v;
        let corner = |i: usize| nom[i] * 2.0 / 3f64.sqrt();
        let (text, rows) = named(&self.sizes, "Smaller than the hex inside it: ", |i| v("od", i) < corner(i));
        if let Some(&i) = rows.first() {
            let u = |mm: f64| {
                if self.system == "in" {
                    format!("{} in", trim(mm / INCH, 3))
                } else {
                    format!("{} mm ({} in)", trim(mm, 2), trim(mm / INCH, 3))
                }
            };
            let s = if self.system == "in" { "" } else { " mm" };
            let text = format!(
                "{text}. A {}{s} hex is {} across its corners, so a real socket must be wider than that. Check these diameters.",
                self.sizes[i].size,
                u(corner(i))
            );
            notes.push(Note { level: "warn", text, rows });
        }
        let (text, rows) = named(
            &self.sizes,
            "Pocket is deeper than half the socket, so it may be hard to grip: ",
            |i| self.seat > v("length", i) * 0.7,
        );
        if !rows.is_empty() {
            notes.push(Note { level: "info", text, rows });
        }
        let across = |i: usize| v("od", i).max(v("drive_od", i));
        let pocket = |i: usize, _: f64| (across(i) + self.fit) / 2.0;
        let tool =
            |i: usize, x: f64, y: f64, z: f64| self.socket(x, y, z, nom[i], v("od", i), v("drive_od", i), v("length", i), v("bolt", i));
        let seat = |_: usize| self.seat;
        let c = cols.clone();
        Ok(self.round_pockets(nom.clone(), c, &across, &seat, &pocket, &tool, "Socket", notes))
    }

    /// The published ends and length are exact. Where the step sits between the
    /// two ends is not published, so it is drawn at mid-length.
    #[allow(clippy::too_many_arguments)]
    fn socket(&self, x: f64, y: f64, z: f64, size: f64, od: f64, dod: f64, len: f64, bolt: f64) -> Node {
        let (r1, r2) = (dod / 2.0, od / 2.0); // drive end at the bottom
        let ch = 0.5f64.min(r1 * 0.1);
        let mut p: Vec<P2> = vec![[0.0, 0.0], [r1 - ch, 0.0], [r1, ch]];
        if (r1 - r2).abs() > 0.05 {
            let run = ((r1 - r2).abs()).min(len * 0.2);
            p.push([r1, len / 2.0 - run / 2.0]);
            p.push([r2, len / 2.0 + run / 2.0]);
        }
        p.extend([[r2, len - ch], [r2 - ch, len], [0.0, len]]);
        let body = Node::Turn {
            x: 0.0,
            y: 0.0,
            outline: Loop::poly(&p),
        };
        let ring = |n: u32, flat: f64, turn: f64| -> Vec<P2> {
            let r = flat / 2.0 / (std::f64::consts::PI / n as f64).cos();
            (0..n)
                .map(|k| (k as f64 + turn) * 2.0 * std::f64::consts::PI / n as f64)
                .map(|a| [r * a.cos(), r * a.sin()])
                .collect()
        };
        let hex_deep = (bolt + size * 0.5).min(len * 0.6);
        let mut tools = vec![];
        if size * 1.155 < od {
            tools.push(prism(Axis::Z, len - hex_deep, hex_deep + 1.0, Loop::poly(&ring(6, size, 0.0))));
            if self.points == 12 {
                tools.push(prism(Axis::Z, len - hex_deep, hex_deep + 1.0, Loop::poly(&ring(6, size, 0.5))));
            }
        }
        let sq = self.drive / 2.0;
        if self.drive * 1.4143 < dod {
            tools.push(bar(-sq, -sq, -1.0, sq, sq, (self.drive * 1.05).min(len - hex_deep - 0.5).max(1.0)));
        }
        let s = cut(body, tools);
        let m = if self.hex == "up" {
            [1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z]
        } else {
            [1.0, 0.0, 0.0, x, 0.0, -1.0, 0.0, y, 0.0, 0.0, -1.0, z + len]
        };
        Node::Place { item: Box::new(s), m }
    }

    pub fn collets(&self) -> Result<Out, String> {
        // Sizes are what each collet grips. Older designs named the series.
        let er = |t: &str| t.trim().to_ascii_uppercase().strip_prefix("ER").and_then(|n| n.parse::<f64>().ok());
        let body = |i: usize| er(&self.sizes[i].size).or(er(&self.series)).unwrap_or(20.0);
        let (nom, cols) = self.table(&[("od", &|i, _| body(i) * 1.02 + 0.6), ("length", &|i, _| body(i) * 1.05 + 10.0)])?;
        let v = |k: &str, i: usize| cols[k][i].v;
        // ER collets taper 8 degrees a side. The widest point sits about 0.8 of
        // the way up; the pocket meets the taper below it.
        let tan = 8f64.to_radians().tan();
        let across = |i: usize| v("od", i);
        let seat = |i: usize| v("length", i) * 0.6;
        let pocket = |i: usize, h: f64| v("od", i) / 2.0 - (0.8 * v("length", i) - h) * tan + self.fit / 2.0;
        let tool = |i: usize, x: f64, y: f64, z: f64| {
            let (l, r) = (v("length", i), v("od", i) / 2.0);
            let low = r - 0.8 * l * tan;
            let bore = if er(&self.sizes[i].size).is_some() {
                low * 0.35
            } else {
                (nom[i] / 2.0).min(low * 0.97)
            };
            Node::Turn {
                x,
                y,
                outline: Loop::poly(&[
                    [bore, 0.0],
                    [low, 0.0],
                    [r, 0.8 * l],
                    [r, 0.82 * l],
                    [r * 0.9, 0.84 * l],
                    [r * 0.9, 0.9 * l],
                    [r * 0.97, 0.9 * l],
                    [(r * 0.8).max(bore + 0.3), l],
                    [bore, l],
                ]),
            }
            .raise(z)
        };
        Ok(self.round_pockets(nom.clone(), cols.clone(), &across, &seat, &pocket, &tool, "Collet", vec![]))
    }

    /// Wrenches on edge in two slotted rails.
    pub fn wrenches(&self) -> Result<Out, String> {
        let nom0: Vec<f64> = self.sizes.iter().map(|r| nominal(&r.size, self.unit()).unwrap_or(0.0)).collect();
        let (nom, cols) = self.table(&[
            ("length", &|i, _| nom0[i] * 11.0 + 45.0),
            ("head_w", &|i, _| nom0[i] * 2.06 + 1.0),
            ("head_t", &|i, _| nom0[i] * 0.36 + 2.2),
            ("box_t", &|i, c: &Columns| c["head_t"][i].v * 1.25),
            ("box_od", &|i, _| nom0[i] * 1.5 + 0.5),
            ("shank_w", &|i, c: &Columns| c["head_w"][i].v * 0.42),
        ])?;
        let v = |k: &str, i: usize| cols[k][i].v;
        let mut notes = vec![];
        for (k, what) in [("box_od", "box-end diameter"), ("shank_w", "shank width")] {
            if cols[k].iter().any(|c| c.s == Source::Estimated) {
                notes.push(info(format!(
                    "The {what} is an estimate because the maker doesn't publish it. Measure one or two wrenches to replace it."
                )));
            }
        }
        let plate = if self.base.grid() { 7.0 } else { 2.4 };
        let lay = self.lay_wrenches(&nom, &v, plate, &mut notes)?;
        let (w, d, top) = (lay.w, lay.d, lay.top);
        let (mut feet, mut cuts) = self.base.build(lay.nx, lay.ny, &mut notes);
        let (z0, e) = (self.base.z0(), self.edges());
        feet.push(if self.base.grid() {
            capped(0.0, 0.0, w, d, 3.75, z0, plate, e.most(1.2))
        } else {
            standing(w, d, 3.75, plate, e.most(1.2), 0.6)
        });
        let (mut refs, mut labels) = (vec![], vec![]);
        let tooth = self.tooth_edge();
        for l in &lay.lines {
            for on in [-1.0, 1.0] {
                feet.push(capped(
                    (l.left + l.right) / 2.0,
                    l.y + on * l.out,
                    l.right - l.left,
                    lay.rail,
                    tooth.size() + 1.0,
                    plate - 0.5,
                    top,
                    tooth,
                ));
            }
            let run = l.out + lay.rail / 2.0 + 0.5;
            for s in &l.seats {
                cuts.push(prism(Axis::Y, l.y - run, 2.0 * run, channel(s, top, tooth)));
                let item = self.wrench(0.0, 0.0, 0.0, nom[s.i], &|k| v(k, s.i));
                let (sin, cos) = s.a.sin_cos();
                refs.push(Reference {
                    name: format!("Wrench {}", self.sizes[s.i].size),
                    row: s.i,
                    node: Node::Place {
                        item: Box::new(item),
                        m: [cos, 0.0, sin, s.x, 0.0, 1.0, 0.0, l.y, -sin, 0.0, cos, s.z],
                    },
                });
                labels.push(Tag {
                    text: self.sizes[s.i].text().to_string(),
                    x: s.tag,
                    y: l.y - l.out,
                    z: top,
                    room: lay.room,
                    turn: if lay.along { std::f64::consts::FRAC_PI_2 } else { 0.0 },
                    size: self.label_size,
                });
            }
        }
        let long = |i: &crate::rails::Seat| v("length", i.i) / 2.0;
        let reach = |on: f64| {
            lay.lines
                .iter()
                .flat_map(|l| l.seats.iter().map(move |s| on * l.y + long(s)))
                .fold(d / 2.0, f64::max)
        };
        let deep = reach(1.0) + reach(-1.0);
        let ends = if deep > d + 0.5 {
            format!(
                " and {} front to back, because the wrench ends stick out past the rack",
                both((deep * 10.0).ceil() / 10.0)
            )
        } else {
            String::new()
        };
        notes.push(info(format!("Needs {} of height{ends}.", both((lay.tall * 10.0).ceil() / 10.0))));
        let heights: Vec<f64> = labels.iter().map(|t| t.z).collect();
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        let body = cut(fuse(feet), cuts);
        let parts = self.finish(body, labels, &mut notes);
        let rows = self.resolved(&nom, &cols);
        Ok(Out {
            parts,
            refs,
            rows,
            size: [w, d, top + self.proud()],
            notes,
            swap,
            tall: Some(lay.tall),
        })
    }

    /// Combination wrench on edge along Y, open end at the front. Length, open
    /// end and both thicknesses come from the table. The 15 degree box offset
    /// is left out, so check long-offset wrenches by hand.
    fn wrench(&self, x: f64, y: f64, z: f64, size: f64, v: &dyn Fn(&str) -> f64) -> Node {
        let (len, hw, ht, bt, bo, sw) = (v("length"), v("head_w"), v("head_t"), v("box_t"), v("box_od"), v("shank_w"));
        // Drawn flat: u along the wrench, v across it, thickness up.
        let (u0, u1) = (-len / 2.0 + hw / 2.0, len / 2.0 - bo / 2.0);
        let jaw = v_or(v("head_w") * 0.5, size);
        let disc = |cx: f64, r: f64, t: f64| cyl(cx, 0.0, -t / 2.0, r, t);
        let st = ht * 0.8;
        let body = fuse(vec![
            disc(u0, hw / 2.0, ht),
            disc(u1, bo / 2.0, bt),
            bar(u0, -sw / 2.0, -st / 2.0, u1, sw / 2.0, st / 2.0),
        ]);
        let (c, s) = (15f64.to_radians().cos(), 15f64.to_radians().sin());
        let mouth = bar(-hw, -size / 2.0, -ht, jaw * 0.35, size / 2.0, ht);
        let mouth = Node::Place {
            item: Box::new(mouth),
            m: [c, -s, 0.0, u0, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        };
        let hex: Vec<P2> = (0..12)
            .map(|k| {
                let a = k as f64 * std::f64::consts::PI / 6.0;
                let r = if k % 2 == 0 { size / 3f64.sqrt() } else { size * 0.5176 };
                [u1 + r * a.cos(), r * a.sin()]
            })
            .collect();
        let flat = cut(body, vec![mouth, prism(Axis::Z, -bt, 2.0 * bt, Loop::poly(&hex))]);
        // u -> Y, v -> Z, thickness -> X
        Node::Place {
            item: Box::new(flat),
            m: [0.0, 0.0, 1.0, x, 1.0, 0.0, 0.0, y, 0.0, 1.0, 0.0, z],
        }
    }
}

/// A round opening from z up through the surface at `top`, `r(h)` wide at a
/// height h above its floor, with its rim finished.
fn opening(x: f64, y: f64, z: f64, top: f64, r: &dyn Fn(f64) -> f64, rim: Edge) -> Node {
    let deep = top - z;
    let e = rim.size();
    let at = r(deep - e);
    let mut segs = vec![Seg::Line([r(0.0), z])];
    match rim {
        Edge::Sharp => segs.push(Seg::Line([r(deep + 1.0), top + 1.0])),
        Edge::Chamfer(_) => segs.extend([Seg::Line([at, top - e]), Seg::Line([at + e + 1.0, top + 1.0])]),
        Edge::Round(_) => {
            // The curve peaks 0.03 mm above the surface, so the two cross
            // instead of just touching, which CAD engines handle badly.
            let (cx, cz, k) = (at + e, top - e + 0.03, e * 0.5f64.sqrt());
            segs.extend([
                Seg::Line([at, cz]),
                Seg::Arc([cx - k, cz + k], [cx, cz + e]),
                Seg::Line([cx, top + 1.0]),
            ]);
        }
    }
    segs.push(Seg::Line([0.0, top + 1.0]));
    Node::Turn {
        x,
        y,
        outline: Loop { start: [0.0, z], segs },
    }
}

fn v_or(a: f64, b: f64) -> f64 {
    a.min(b)
}

impl Node {
    fn raise(self, z: f64) -> Node {
        Node::At {
            item: Box::new(self),
            at: vec![[0.0, 0.0, z]],
        }
    }
}
