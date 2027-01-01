//! Organizers built from a size table: sockets, wrenches, collets and, in
//! cutter.rs, end mills and drills.
//!
//! Every reference tool is drawn from the same resolved table that sizes its
//! place, so what is shown is what is held.

use crate::bin::Base;
use crate::colors::{Colors, mark};
use crate::magnets;
use crate::rails::channel;
use crate::recipe::*;
use crate::rim::Rim;
use crate::sizing::{Cell, Row, Source, nominal, resolve};
use crate::split::{self, PAD};
use crate::text;
use crate::units::{INCH, Unit, both, trim};
use crate::wall::Hang;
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
    /// Which of the fonts in text.rs its letters use.
    pub font: String,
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
    /// Print the length after the size on every cutter label that has one.
    pub label_len: bool,

    /// Smallest outside size asked for, or 0 to suit the tools. With a width,
    /// the tools take as few rows as fit in it and spread out to fill it.
    pub width: f64,
    pub depth: f64,
    /// A hole through the floor under each upright tool, for chips and coolant.
    pub drain: bool,
    pub drain_d: f64,
    /// Share of a collet that sits in its pocket.
    pub sit: f64,

    /// What wrenches have at each end: "combo", "open" or "box".
    pub ends: String,
    /// Print the wrench sizes on the back rail too.
    pub label_back: bool,
    /// Least length of a rail along the wrenches. 0 suits the labels.
    pub rail: f64,

    /// Print a holder longer than `bed` in pieces.
    pub split: bool,
    /// The printer's width and depth.
    pub bed: [f64; 2],
    /// Tools in "blocks": the most in one block. 0 takes as many as fit.
    pub each: usize,
    /// Hand tools: turn every other one round, so handles lie beside shafts.
    pub nest: bool,
    /// Hand tools: a channel across the tray to get fingers under them.
    pub trough: bool,

    /// Slanted racks: thickness, height and depth of each divider, and
    /// whether it has a round notch to reach in through.
    pub fin: f64,
    pub fin_h: f64,
    pub fin_d: f64,
    pub notch: bool,

    /// The group each tool belongs to, once quantities are written out.
    #[serde(skip)]
    pub(crate) group: Vec<usize>,
    /// Stop once the outer size is known, for trying many layouts quickly.
    #[serde(skip)]
    pub(crate) sizing: bool,

    #[serde(flatten)]
    pub rim: Rim,
    #[serde(flatten)]
    pub paint: Colors,
    #[serde(flatten)]
    pub wall: Hang,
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
            label_style: "raised".into(),
            font: "plex".into(),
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
            label_len: false,
            width: 0.0,
            depth: 0.0,
            drain: false,
            drain_d: 5.0,
            sit: 0.6,
            ends: "combo".into(),
            label_back: false,
            rail: 0.0,
            split: false,
            bed: [256.0, 256.0],
            each: 0,
            nest: true,
            trough: true,
            fin: 3.0,
            fin_h: 60.0,
            fin_d: 90.0,
            notch: true,
            group: vec![],
            sizing: false,
            rim: Rim::default(),
            paint: Colors { colors: BTreeMap::from([("text".into(), "#457b9d".into())]), base_h: 0.0 },
            wall: Hang::default(),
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
    /// Height of the block without its labels.
    pub top: f64,
    pub notes: Vec<Note>,
    pub swap: Option<f64>,
    /// Top of the tools, when known better than their outside boxes tell.
    pub tall: Option<f64>,
}

impl Out {
    /// Only the outer size, with nothing built.
    pub(crate) fn sized(w: f64, d: f64) -> Out {
        Out {
            parts: vec![],
            refs: vec![],
            rows: vec![],
            size: [w, d, 0.0],
            top: 0.0,
            notes: vec![],
            swap: None,
            tall: None,
        }
    }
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

/// Whole cells this much over the size asked for still count as that size.
const SLACK: f64 = 0.5;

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

    /// Measurements of tools that go by name, not size. Each is what the user
    /// typed, or what is typical for its kind.
    pub(crate) fn named_table(&self, dims: &[(&'static str, Guess)]) -> Result<(Vec<f64>, Columns), String> {
        if self.sizes.is_empty() {
            return Err("Add at least one tool.".into());
        }
        if self.sizes.len() > 200 {
            return Err("One organizer holds up to 200 tools.".into());
        }
        let mut cols = Columns::new();
        for (dim, guess) in dims {
            let col: Vec<Cell> = (0..self.sizes.len())
                .map(|i| match self.sizes[i].pins.get(*dim) {
                    Some(p) => Cell {
                        v: p.v,
                        s: if p.published { Source::Published } else { Source::Measured },
                    },
                    None => Cell {
                        v: guess(i, &cols),
                        s: Source::Estimated,
                    },
                })
                .collect();
            if let Some(i) = col.iter().position(|c| !(c.v > 0.0 && c.v < 2000.0)) {
                return Err(format!(
                    "{} has a measurement of {} mm, which can't be right.",
                    self.sizes[i].text(),
                    trim(col[i].v, 2)
                ));
            }
            cols.insert(dim, col);
        }
        Ok(((0..self.sizes.len()).map(|i| i as f64).collect(), cols))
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

    /// Writes out quantities, so each tool gets a place of its own, and
    /// reports back by row.
    pub(crate) fn counted(&self, make: fn(&Rack) -> Result<Out, String>) -> Result<Out, String> {
        let total: usize = self.sizes.iter().map(|r| r.count()).sum();
        if total > 200 {
            return Err(format!("That is {total} tools. One organizer holds up to 200."));
        }
        let mut all = Rack {
            sizes: vec![],
            group: vec![],
            ..self.clone()
        };
        for (g, r) in self.sizes.iter().enumerate() {
            let one = Row { qty: 1, ..r.clone() };
            all.sizes.extend(std::iter::repeat_n(one, r.count()));
            all.group.extend(std::iter::repeat_n(g, r.count()));
        }
        let mut o = make(&all)?;
        for r in &mut o.refs {
            r.row = all.group[r.row];
        }
        for n in &mut o.notes {
            n.rows.iter_mut().for_each(|i| *i = all.group[*i]);
            n.rows.dedup();
        }
        let mut k = 0;
        o.rows.retain(|_| {
            k += 1;
            k == 1 || all.group[k - 1] != all.group[k - 2]
        });
        Ok(o)
    }

    /// The same for tools that are usually kept one of each.
    pub(crate) fn several(&self, make: fn(&Rack) -> Result<Out, String>) -> Result<Out, String> {
        if self.sizes.iter().all(|r| r.count() < 2) {
            return make(self);
        }
        let plain = Rack {
            by_group: false,
            ..self.clone()
        };
        plain.counted(make)
    }

    /// Keeps to the width asked for with as few rows as will do.
    pub fn within(&self, make: fn(&Rack) -> Result<Out, String>) -> Result<Out, String> {
        let asked = |v: f64| v.is_finite() && v > 0.0;
        // What reaches past the grid is left out of the size.
        let (ex, ey) = self.base.extra();
        let mut o = if asked(self.width) {
            let most = self.sizes.iter().map(|r| r.count()).sum::<usize>().clamp(1, 200);
            // More rows, or fewer tools in each, make it narrower.
            let at = |k: usize, sizing: bool| {
                make(&Rack {
                    sizing,
                    lines: k,
                    wrap: if self.by_group { most + 1 - k } else { self.wrap },
                    ..self.clone()
                })
            };
            let slack = if self.base.grid() { SLACK } else { 0.01 };
            let (mut lo, mut hi) = (1, most);
            while lo < hi {
                let mid = (lo + hi) / 2;
                if at(mid, true)?.size[0] - ex <= self.width + slack {
                    hi = mid
                } else {
                    lo = mid + 1
                }
            }
            let o = at(lo, self.sizing)?;
            if o.size[1] > 1000.0 {
                return Err("That is too narrow for this many tools. Make the holder wider.".into());
            }
            o
        } else {
            make(self)?
        };
        for (k, ask, over, what) in [(0, self.width, ex, "wide"), (1, self.depth, ey, "deep")] {
            if asked(ask) && o.size[k] - over > ask + 0.5 {
                o.notes.push(info(format!(
                    "These tools need a holder {} {what}, more than you asked for.",
                    both(o.size[k])
                )));
            }
        }
        Ok(o)
    }

    /// Outer size of the block, and whole or half cells when it has feet.
    pub(crate) fn outline(&self, w: f64, d: f64) -> (f64, f64, f64, f64) {
        let b = &self.base;
        let ask = |v: f64| if v.is_finite() { v.clamp(0.0, 1000.0) } else { 0.0 };
        let (aw, ad) = (ask(self.width), ask(self.depth));
        if !b.grid() {
            return (w.max(aw), d.max(ad), 0.0, 0.0);
        }
        let step = if b.half { 0.5 } else { 1.0 };
        let (ex, ey) = b.extra();
        let n = |v: f64, a: f64| {
            let need = (((v + b.clearance) / b.pitch / step) - 1e-9).ceil() * step;
            need.max(((a + SLACK + b.clearance) / b.pitch / step + 1e-6).floor() * step)
        };
        let (nx, ny) = (n(w, aw), n(d, ad));
        (nx * b.pitch - b.clearance + ex, ny * b.pitch - b.clearance + ey, nx, ny)
    }

    /// Shrinks labels to their room and to a top this wide, and leaves out those
    /// too small to print.
    pub(crate) fn fitting(&self, tags: Vec<Tag>, flat: f64, notes: &mut Vec<Note>) -> Vec<Tag> {
        let (mut kept, mut left_off) = (vec![], false);
        for mut g in tags {
            let Some(t) = text::layout(&self.font, &g.text, g.size) else {
                continue;
            };
            if t.width > g.room {
                g.size *= g.room / t.width;
            }
            // Big letters at the narrow last tool of a line would pass the side.
            let across = if g.turn == 0.0 { t.width } else { t.tall } / 2.0 * g.size / t.height;
            let most = flat / 2.0 - 0.2 - g.x.abs();
            if across > most {
                g.size *= (most / across).max(0.0);
            }
            if g.size < 1.5 {
                left_off = true;
            } else {
                kept.push(g);
            }
        }
        if left_off && self.label_style != "none" {
            notes.push(warn("Some labels had no room and were left off. Shorten them or widen the gap."));
        }
        kept
    }

    pub(crate) fn finish(&self, body: Node, tags: Vec<Tag>, notes: &mut Vec<Note>) -> Vec<Part> {
        let mut parts = vec![];
        let (mut up, mut down) = (vec![], vec![]);
        let mut small = false;
        for g in tags {
            small |= g.size < 3.0;
            let Some(t) = text::layout(&self.font, &g.text, g.size) else {
                continue;
            };
            let at = |z: f64, h: f64| t.turned(g.x, g.y, z, h, g.turn);
            match self.label_style.as_str() {
                "engraved" => down.push(mark("text", at(g.z - RAISE, 1.1))),
                "inlay" => {
                    down.push(at(g.z - RAISE, 1.1));
                    up.push(at(g.z - RAISE, RAISE));
                }
                "top" => up.push(at(g.z, RAISE)),
                "none" => {}
                _ => up.push(mark("text", at(g.z - 0.3, RAISE + 0.3))),
            }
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
                    zone: "",
                    color: None,
                    bed: None,
                    motion: None,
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
                zone: "",
                color: None,
                bed: None,
                motion: None,
            },
        );
        parts
    }

    pub(crate) fn edges(&self) -> Edge {
        Edge::parse(&self.edge, self.edge_size)
    }

    /// The height with raised labels, given where each label stands.
    pub(crate) fn height(&self, top: f64, heights: &[f64]) -> f64 {
        if matches!(self.label_style.as_str(), "raised" | "top") {
            heights.iter().fold(top, |a, z| a.max(z + RAISE))
        } else {
            top
        }
    }

    /// The solid block every pocket is cut from: one level, or stairs.
    /// Height of the floor: over the feet, or at least `flat` without them and
    /// enough for the magnets underneath.
    pub(crate) fn ground(&self, flat: f64) -> f64 {
        if self.base.grid() { 7.0 } else { self.base.glue().floor(flat) }
    }

    /// Pockets for magnets under a flat piece, clear of what is in `keep`.
    pub(crate) fn glued(&self, w: f64, d: f64, keep: &[[f64; 3]], notes: &mut Vec<Note>) -> Vec<Node> {
        self.base.glue().under(w, d, 2.5, &|p, r| magnets::clear_of(keep, p, r), notes)
    }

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
        let turns = self.label_turn == "along" || !matches!(name, "Socket" | "Collet");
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
        let (head, title) = self.heading();
        let d0 = lines.iter().map(|l| line_d(l) + strip).sum::<f64>() + gap * (lines.len() - 1) as f64 + 2.0 * edge + head;
        let need = |k: usize, a: usize, b: usize| (line_w(&lines[k][a..b]) + 2.0 * edge).max(20.0);
        let all = self.pieces(&lines, &need, d0.max(20.0), PAD);
        let (w, d) = (all.w, all.d);
        if self.sizing {
            return Out::sized(w, d);
        }
        let deep = (0..n).map(seat).fold(0.0, f64::max);
        let under = if self.hold_magnet { self.base.magnet_h + 0.8 } else { 0.0 };
        let floor = self.ground(1.6) + under;
        let z0 = self.base.z0();
        // Spread any spare depth evenly between the lines.
        let spare = (d - d0) / (lines.len() + 1) as f64;
        let (ys, link) = (split::spots(d), ((floor + deep) * 0.6).clamp(2.4, 6.0));
        let at = if self.base.grid() { vec![] } else { split::joints(&all, &ys) };
        self.say_split(&all, at.len(), &mut notes);
        let (mut made, mut refs, mut heights) = (vec![], vec![], vec![]);
        let drain = self.drain && !self.hold_magnet;
        if self.drain && self.hold_magnet {
            notes.push(info("There are no drain holes, because the magnets take their place."));
        }
        for (p, piece) in all.list.iter().enumerate() {
            let w = piece.w;
            let (mut feet, mut holes) = piece.base.build(piece.nx, all.ny, &mut notes);
            let (mut y, mut tools, mut labels) = (-d / 2.0 + edge + spare + head, vec![], vec![]);
            let mut keep = split::doors(&all, p, &ys);
            if head > 0.0 && p == 0 {
                labels.push(Tag {
                    text: title.clone(),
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
                let l = &l[piece.runs[k].0..piece.runs[k].1];
                if l.is_empty() {
                    y += strip + ld + gap + spare;
                    continue;
                }
                // Share spare width between the tools of a full line.
                let spread = if self.width > 0.0 {
                    ((w - 2.0 * edge - 2.0 * piece.shift.abs() - line_w(l)) / l.len() as f64).max(0.0)
                } else {
                    0.0
                };
                let mut x = piece.shift - (line_w(l) + spread * (l.len() - 1) as f64) / 2.0;
                let mut at = vec![];
                for &i in l {
                    let cx = x + cell(i) / 2.0;
                    let z = top - seat(i);
                    tools.push(opening(cx, cy, z, top, &|h| pocket(i, h), mouth));
                    if drain {
                        let r = (self.drain_d.clamp(1.0, 20.0) / 2.0).min(pocket(i, 0.0) * 0.7);
                        tools.push(cyl(cx, cy, -1.0, r, z + 1.3));
                        keep.push([cx, cy, r]);
                    }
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
                        node: tool(i, piece.x + cx, cy, z + EPS),
                    });
                    at.push(cx);
                    x += cell(i) + gap + spread;
                }
                labels.extend(self.numbers(l, &at, y + nose + 1.2 + tall / 2.0, top, along, tall, &|i| cell(i) + gap));
                y += strip + ld + gap + spare;
            }
            if !self.base.grid() {
                holes.extend(split::sockets(&all, p, &ys, link + 0.3));
            }
            holes.extend(self.glued(w, d, &keep, &mut notes));
            feet.extend(self.block(w, d, &stairs, z0));
            tools.extend(holes);
            let labels = self.fitting(labels, w - 2.0 * e.size(), &mut notes);
            heights.extend(labels.iter().map(|t| t.z));
            made.push((piece.x, format!("Piece {}", p + 1), cut(fuse(feet), tools), labels));
        }
        if self.hold_magnet && (0..n).any(|i| hole(i) <= self.base.magnet_d) {
            notes.push(info("The smallest pockets are too narrow for a magnet."));
        }
        let top = floor + deep + self.step * (lines.len() - 1) as f64;
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        if swap.is_none() && self.height(0.0, &heights) > 0.0 && lines.len() > 1 {
            notes.push(info(format!(
                "Each row's labels are at their own height, so coloring them takes {} filament changes. Set the step to 0 for one.",
                lines.len()
            )));
        }
        let mut parts = self.pieced(made, &mut notes);
        parts.extend(split::links(&at, link));
        let rows = self.resolved(&nom, &cols);
        Out {
            parts,
            refs,
            rows,
            size: [w, d, self.height(top, &heights)],
            top,
            notes,
            swap,
            tall: None,
        }
    }

    pub fn sockets(&self) -> Result<Out, String> {
        self.several(Rack::socket_block)
    }

    fn socket_block(&self) -> Result<Out, String> {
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
        // Past the last known drive end, sockets are straight.
        for (i, od) in cols["od"].clone().into_iter().enumerate() {
            let c = &mut cols.get_mut("drive_od").unwrap()[i];
            if c.s == Source::Held && c.v < od.v {
                *c = od;
            }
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
        if self.hold == "down" {
            return Ok(self.laid(nom, cols, notes));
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
    pub(crate) fn socket(&self, x: f64, y: f64, z: f64, size: f64, od: f64, dod: f64, len: f64, bolt: f64) -> Node {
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
        self.several(Rack::collet_block)
    }

    fn collet_block(&self) -> Result<Out, String> {
        // Sizes are what each collet grips. Older designs named the series.
        let er = |t: &str| t.trim().to_ascii_uppercase().strip_prefix("ER").and_then(|n| n.parse::<f64>().ok());
        let body = |i: usize| er(&self.sizes[i].size).or(er(&self.series)).unwrap_or(20.0);
        let (nom, cols) = self.table(&[("od", &|i, _| body(i) * 1.02 + 0.6), ("length", &|i, _| body(i) * 1.05 + 10.0)])?;
        let v = |k: &str, i: usize| cols[k][i].v;
        // ER collets taper 8 degrees a side. The widest point sits about 0.8 of
        // the way up; the pocket meets the taper below it.
        let tan = 8f64.to_radians().tan();
        let across = |i: usize| v("od", i);
        let sit = if self.sit.is_finite() { self.sit.clamp(0.3, 0.75) } else { 0.6 };
        let seat = |i: usize| v("length", i) * sit;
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
        self.several(Rack::wrench_rails)
    }

    fn wrench_rails(&self) -> Result<Out, String> {
        // What is known about one kind of end is a guide to the other.
        let (open, boxed) = (self.ends == "open", self.ends == "box");
        let nom0: Vec<f64> = self.sizes.iter().map(|r| nominal(&r.size, self.unit()).unwrap_or(0.0)).collect();
        let (nom, cols) = self.table(&[
            ("length", &|i, _| nom0[i] * 11.0 + 45.0),
            ("head_w", &|i, _| if boxed { nom0[i] * 1.5 + 0.5 } else { nom0[i] * 2.06 + 1.0 }),
            ("head_t", &|i, _| (nom0[i] * 0.36 + 2.2) * if boxed { 1.25 } else { 1.0 }),
            ("box_t", &|i, c: &Columns| c["head_t"][i].v * if open || boxed { 1.0 } else { 1.25 }),
            ("box_od", &|i, c: &Columns| {
                if open || boxed { c["head_w"][i].v } else { nom0[i] * 1.5 + 0.5 }
            }),
            ("shank_w", &|i, c: &Columns| c["head_w"][i].v * 0.42),
        ])?;
        let v = |k: &str, i: usize| cols[k][i].v;
        let mut notes = vec![];
        let odd = open || boxed;
        if odd && cols.values().flatten().any(|c| c.s == Source::Estimated) {
            notes.push(info(
                "Sizes shown as estimates are rules of thumb. Measure the first and last wrench to replace them.",
            ));
        }
        for (k, what) in [("box_od", "box-end diameter"), ("shank_w", "shank width")] {
            if !odd && cols[k].iter().any(|c| c.s == Source::Estimated) {
                notes.push(info(format!(
                    "The {what} is an estimate because the maker doesn't publish it. Measure one or two wrenches to replace it."
                )));
            }
        }
        let plate = self.ground(2.4);
        if self.hold == "blocks" {
            return self.wrench_blocks(nom, cols, plate, notes);
        }
        let lay = self.lay_wrenches(&nom, &v, plate, &mut notes)?;
        let (all, top) = (&lay.all, lay.top);
        let (w, d) = (all.w, all.d);
        if self.sizing {
            return Ok(Out::sized(w, d));
        }
        let (z0, e) = (self.base.z0(), self.edges());
        let tooth = self.tooth_edge();
        // Links lie between the rails, level with the plate.
        let ys: Vec<f64> = lay.lines[0]
            .iter()
            .flat_map(|l| {
                let free = l.out - lay.rail / 2.0 - 6.0;
                if free > 6.0 { vec![l.y - free, l.y + free] } else { vec![l.y] }
            })
            .collect();
        let at = if self.base.grid() { vec![] } else { split::joints(all, &ys) };
        self.say_split(all, at.len(), &mut notes);
        let (mut made, mut refs, mut heights) = (vec![], vec![], vec![]);
        for (p, piece) in all.list.iter().enumerate() {
            let w = piece.w;
            let (mut feet, mut cuts) = piece.base.build(piece.nx, all.ny, &mut notes);
            feet.push(if self.base.grid() {
                capped(0.0, 0.0, w, d, 3.75, z0, plate, e.most(1.2))
            } else {
                cuts.extend(split::sockets(all, p, &ys, plate + 1.0));
                standing(w, d, 3.75, plate, e.most(1.2), 0.6)
            });
            cuts.extend(self.glued(w, d, &split::doors(all, p, &ys), &mut notes));
            let mut labels = vec![];
            for l in &lay.lines[p] {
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
                    refs.push(self.wrench_at(s, piece.x, l.y, nom[s.i], &|k| v(k, s.i)));
                    for on in if self.label_back { vec![-1.0, 1.0] } else { vec![-1.0] } {
                        labels.push(Tag {
                            text: self.sizes[s.i].text().to_string(),
                            x: s.tag,
                            y: l.y + on * l.out,
                            z: top,
                            room: lay.room,
                            turn: if lay.along { std::f64::consts::FRAC_PI_2 } else { 0.0 },
                            size: self.label_size,
                        });
                    }
                }
            }
            let labels = self.fitting(labels, w - 2.0 * e.size(), &mut notes);
            heights.extend(labels.iter().map(|t| t.z));
            made.push((piece.x, format!("Piece {}", p + 1), cut(fuse(feet), cuts), labels));
        }
        let long = |i: &crate::rails::Seat| v("length", i.i) / 2.0;
        let reach = |on: f64| {
            lay.lines
                .iter()
                .flatten()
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
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        let mut parts = self.pieced(made, &mut notes);
        parts.extend(split::links(&at, plate));
        let rows = self.resolved(&nom, &cols);
        Ok(Out {
            parts,
            refs,
            rows,
            size: [w, d, self.height(top, &heights)],
            top,
            notes,
            swap,
            tall: Some(lay.tall),
        })
    }

    /// Wrench `s` in its place on a piece whose middle is at `x`.
    pub(crate) fn wrench_at(&self, s: &crate::rails::Seat, x: f64, y: f64, size: f64, v: &dyn Fn(&str) -> f64) -> Reference {
        let (sin, cos) = s.a.sin_cos();
        Reference {
            name: format!("Wrench {}", self.sizes[s.i].size),
            row: s.i,
            node: Node::Place {
                item: Box::new(self.wrench(0.0, 0.0, 0.0, size, v)),
                m: [cos, 0.0, sin, x + s.x, 0.0, 1.0, 0.0, y, -sin, 0.0, cos, s.z],
            },
        }
    }

    /// Wrench on edge along Y. A combination wrench has its open end at the front. Length, open
    /// end and both thicknesses come from the table. The 15 degree box offset
    /// is left out, so check long-offset wrenches by hand.
    fn wrench(&self, x: f64, y: f64, z: f64, size: f64, v: &dyn Fn(&str) -> f64) -> Node {
        let (len, hw, ht, bt, bo, sw) = (v("length"), v("head_w"), v("head_t"), v("box_t"), v("box_od"), v("shank_w"));
        // Drawn flat: u along the wrench, v across it, thickness up.
        let (u0, u1) = (-len / 2.0 + hw / 2.0, len / 2.0 - bo / 2.0);
        let disc = |cx: f64, r: f64, t: f64| cyl(cx, 0.0, -t / 2.0, r, t);
        let st = ht * 0.8;
        let body = fuse(vec![
            disc(u0, hw / 2.0, ht),
            disc(u1, bo / 2.0, bt),
            bar(u0, -sw / 2.0, -st / 2.0, u1, sw / 2.0, st / 2.0),
        ]);
        let (c, s) = (15f64.to_radians().cos(), 15f64.to_radians().sin());
        // An open end points away from the middle: -1 at the front, 1 at the back.
        let mouth = |u: f64, wide: f64, on: f64| {
            let (far, near) = (on * wide, -on * (wide * 0.5).min(size) * 0.35);
            let t = ht.max(bt);
            Node::Place {
                item: Box::new(bar(far.min(near), -size / 2.0, -t, far.max(near), size / 2.0, t)),
                m: [c, -s, 0.0, u, s, c, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            }
        };
        let ring = |u: f64| {
            let hex: Vec<P2> = (0..12)
                .map(|k| {
                    let a = k as f64 * std::f64::consts::PI / 6.0;
                    let r = if k % 2 == 0 { size / 3f64.sqrt() } else { size * 0.5176 };
                    [u + r * a.cos(), r * a.sin()]
                })
                .collect();
            let t = ht.max(bt);
            prism(Axis::Z, -t, 2.0 * t, Loop::poly(&hex))
        };
        let flat = cut(
            body,
            vec![
                if self.ends == "box" { ring(u0) } else { mouth(u0, hw, -1.0) },
                if self.ends == "open" { mouth(u1, bo, 1.0) } else { ring(u1) },
            ],
        );
        // u -> Y, v -> Z, thickness -> X
        Node::Place {
            item: Box::new(flat),
            m: [0.0, 0.0, 1.0, x, 1.0, 0.0, 0.0, y, 0.0, 1.0, 0.0, z],
        }
    }
}

/// A round opening from z up through the surface at `top`, `r(h)` wide at a
/// height h above its floor, with its rim finished.
pub(crate) fn opening(x: f64, y: f64, z: f64, top: f64, r: &dyn Fn(f64) -> f64, rim: Edge) -> Node {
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

impl Node {
    pub(crate) fn across(self, x: f64) -> Node {
        Node::At {
            item: Box::new(self),
            at: vec![[x, 0.0, 0.0]],
        }
    }
    fn raise(self, z: f64) -> Node {
        Node::At {
            item: Box::new(self),
            at: vec![[0.0, 0.0, z]],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sizing::{Pin, expand};
    use crate::{Design, build};

    fn set(sizes: &str) -> Rack {
        let sizes = expand(sizes, Unit::Mm).unwrap();
        Rack {
            sizes: sizes.into_iter().map(|size| Row { size, ..Row::default() }).collect(),
            ..Rack::default()
        }
    }

    #[test]
    fn a_holder_keeps_to_the_width_asked_for() {
        for grid in [false, true] {
            let mut r = set("6-24");
            r.base.kind = if grid { "grid" } else { "flat" }.into();
            let mut deep = f64::MAX;
            for width in [100.0, 180.0, 300.0] {
                r.width = width;
                let o = build(&Design::Socket(r.clone())).unwrap();
                assert!(o.size[0] <= width + 0.5, "{grid} {width}: {:?}", o.size);
                assert!(grid || (o.size[0] - width).abs() < 0.01);
                assert!(o.size[1] <= deep, "wider takes no more depth");
                deep = o.size[1];
            }
            r.width = 20.0;
            let o = build(&Design::Socket(r));
            assert!(o.map_or(true, |o| o.notes.iter().any(|n| n.text.contains("more than you asked for"))));
        }
    }

    #[test]
    fn several_of_a_size_get_a_place_each() {
        for make in [Design::Socket, Design::Wrench, Design::Collet] {
            let mut r = set("10, 13");
            r.sizes[1].qty = 3;
            let o = build(&make(r)).unwrap();
            assert_eq!((o.refs.len(), o.rows.len()), (4, 2));
            assert_eq!(o.refs.iter().filter(|x| x.row == 1).count(), 3);
        }
    }

    /// Scaling the diameter takes the drive end along once it is the wider one.
    #[test]
    fn straight_sockets_follow_their_diameter() {
        let mut r = set("6-10");
        for (i, k, v) in [(0, "od", 10.0), (4, "od", 20.0), (0, "drive_od", 15.0)] {
            r.sizes[i].pins.insert(k.into(), Pin { v, published: false });
        }
        let o = build(&Design::Socket(r)).unwrap();
        let ends: Vec<f64> = o.rows.iter().map(|r| r.dims["drive_od"].v).collect();
        assert_eq!(ends, [15.0, 15.0, 15.0, 17.5, 20.0]);
    }

    /// Labels that are left off add nothing to the height.
    #[test]
    fn the_height_counts_only_labels_that_are_there() {
        for style in ["raised", "top", "engraved"] {
            let mut r = set("10-13");
            r.label_style = style.into();
            let tag = |z: f64, room: f64| Tag {
                text: "10".into(),
                x: 0.0,
                y: 0.0,
                z,
                size: 5.0,
                room,
                turn: 0.0,
            };
            let z = |tags| {
                let kept = r.fitting(tags, 200.0, &mut vec![]);
                r.height(20.0, &kept.iter().map(|t| t.z).collect::<Vec<_>>())
            };
            let up = if style == "engraved" { 0.0 } else { RAISE };
            assert_eq!(z(vec![tag(20.0, 50.0)]), 20.0 + up);
            assert_eq!(z(vec![tag(20.0, 0.5), tag(10.0, 50.0)]), 20.0);
        }
    }
}
