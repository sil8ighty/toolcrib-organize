//! Gridfinity-compatible and plain bins, and the base shared by every organizer.
//!
//! Dimensions follow the values the community sources agree on; see
//! docs/research/gridfinity.md section 1.2.

use crate::recipe::*;
use crate::rim::Rim;
use crate::text;
use crate::units::both;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const FOOT: f64 = 4.75;
pub const LIP: f64 = 4.4;
const R_OUT: f64 = 3.75;
const LIP_LAND: f64 = 2.6;

fn deg(a: f64) -> f64 {
    a * PI / 180.0
}

/// Feet along a side of `n` cells: centre and width, both in cells.
pub fn cells(n: f64, half: bool) -> Vec<(f64, f64)> {
    let step = if half { 0.5 } else { 1.0 };
    let (mut out, mut at) = (vec![], 0.0);
    while at < n - 1e-6 {
        let w = f64::min(step, n - at);
        out.push((at + w / 2.0 - n / 2.0, w));
        at += w;
    }
    out
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Base {
    /// "grid" or "flat"
    pub kind: String,
    pub pitch: f64,
    /// Total gap between neighbours, so a one-cell bin is pitch - clearance.
    pub clearance: f64,
    /// Split every foot in four so the bin can sit on half steps.
    pub half: bool,
    /// Hollow feet, to save material.
    pub light: bool,
    pub magnets: bool,
    pub magnet_d: f64,
    pub magnet_h: f64,
    pub screws: bool,
    pub screw_d: f64,
    /// How far the body reaches past its cells: left, front, right, back.
    /// It lets something on a baseplate go all the way to the drawer wall.
    pub over: [f64; 4],
}

impl Default for Base {
    fn default() -> Self {
        Base {
            kind: "grid".into(),
            pitch: 42.0,
            clearance: 0.5,
            half: false,
            light: false,
            magnets: false,
            magnet_d: 6.5,
            magnet_h: 2.4,
            screws: false,
            screw_d: 3.0,
            over: [0.0; 4],
        }
    }
}

impl Base {
    /// How much wider and deeper the body is than its cells.
    pub fn extra(&self) -> (f64, f64) {
        let [l, f, r, b] = self.reach();
        (l + r, f + b)
    }
    fn reach(&self) -> [f64; 4] {
        if self.grid() {
            self.over.map(|v| if v.is_finite() { v.clamp(0.0, 500.0) } else { 0.0 })
        } else {
            [0.0; 4]
        }
    }
    pub fn grid(&self) -> bool {
        self.kind == "grid"
    }
    /// Height where the body starts.
    pub fn z0(&self) -> f64 {
        if self.grid() { FOOT } else { 0.0 }
    }
    /// (centre, width) of each foot along one side, in cells of the pitch.
    fn cells(&self, n: f64) -> Vec<(f64, f64)> {
        cells(n, self.half).into_iter().map(|(x, w)| (x * self.pitch, w)).collect()
    }

    /// Feet, and the holes to cut out of them after everything is joined.
    pub fn build(&self, nx: f64, ny: f64, notes: &mut Vec<Note>) -> (Vec<Node>, Vec<Node>) {
        if !self.grid() {
            return (vec![], vec![]);
        }
        // The body stays centred, so the feet move over instead.
        let [l, f, r, b] = self.reach();
        let shift = |v: Vec<(f64, f64)>, by: f64| v.into_iter().map(|(x, w)| (x + by, w)).collect::<Vec<_>>();
        let (xs, ys) = (shift(self.cells(nx), (l - r) / 2.0), shift(self.cells(ny), (f - b) / 2.0));
        if l + f + r + b > 0.05 {
            notes.push(info(
                "The part that reaches past the grid hangs over the edge of the baseplate. Print it with supports there.",
            ));
        }
        type Group = ((f64, f64), Vec<[f64; 3]>);
        let mut groups: Vec<Group> = vec![];
        for &(x, w) in &xs {
            for &(y, d) in &ys {
                match groups.iter_mut().find(|g| g.0 == (w, d)) {
                    Some(g) => g.1.push([x, y, 0.0]),
                    None => groups.push(((w, d), vec![[x, y, 0.0]])),
                }
            }
        }
        let feet = groups
            .iter()
            .map(|((w, d), at)| {
                let (w, d) = (w * self.pitch - self.clearance, d * self.pitch - self.clearance);
                let secs = vec![
                    sec(w - 5.9, d - 5.9, 0.8, 0.0),
                    sec(w - 4.3, d - 4.3, 1.6, 0.8),
                    sec(w - 4.3, d - 4.3, 1.6, 2.6),
                    sec(w, d, R_OUT, FOOT),
                ];
                Node::At {
                    item: Box::new(Node::Stack { x: 0.0, y: 0.0, secs }),
                    at: at.clone(),
                }
            })
            .collect();
        let mut holes = vec![];
        if self.magnets || self.screws {
            let full: Vec<[f64; 3]> = groups.iter().filter(|g| g.0 == (1.0, 1.0)).flat_map(|g| g.1.clone()).collect();
            let o = self.pitch / 2.0 - 8.0;
            let at: Vec<[f64; 3]> = full
                .iter()
                .flat_map(|c| [(-o, -o), (o, -o), (-o, o), (o, o)].map(|p| [c[0] + p.0, c[1] + p.1, 0.0]))
                .collect();
            if at.is_empty() {
                notes.push(warn("Magnets and screws need full-size feet, so none were added."));
            } else {
                if full.len() < groups.iter().map(|g| g.1.len()).sum() {
                    notes.push(info("Magnets and screws go in the full-size feet only."));
                }
                if self.magnets {
                    holes.push(Node::At {
                        item: Box::new(cyl(0.0, 0.0, -0.01, self.magnet_d / 2.0, self.magnet_h + 0.01)),
                        at: at.clone(),
                    });
                }
                if self.screws {
                    holes.push(Node::At {
                        item: Box::new(cyl(0.0, 0.0, -0.01, self.screw_d / 2.0, 6.0)),
                        at,
                    });
                }
            }
        }
        (feet, holes)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Bin {
    pub base: Base,
    /// Cells, in steps of a half. Flat bins use width and depth instead.
    pub nx: f64,
    pub ny: f64,
    pub width: f64,
    pub depth: f64,
    /// Height in 7 mm units, or `height` in mm when `custom_height` is on.
    pub units: f64,
    pub custom_height: bool,
    pub height: f64,

    pub wall: f64,
    pub floor: f64,
    pub corner: f64,
    pub fillet: f64,
    /// "stack" or "none"
    pub lip: String,

    /// Relative widths of the compartments, for example [1, 1, 2].
    pub cols: Vec<f64>,
    pub rows: Vec<f64>,
    /// Compartments joined into one: first column and row, then last. Columns
    /// count from the left and rows from the front, both from 0.
    pub merge: Vec<[usize; 4]>,
    pub divider: f64,
    /// How far the dividers stop below the rim.
    pub divider_drop: f64,
    /// Print the left-to-right dividers as separate slide-in plates.
    pub removable: bool,
    pub divider_fit: f64,

    pub scoop: bool,
    /// 0 picks a radius that suits the compartment.
    pub scoop_r: f64,
    /// Bring the scoop out level with the stacking lip.
    pub scoop_flush: bool,
    /// Floor angle in degrees, low at the front.
    pub slope: f64,

    /// "none", "full", "left", "center", "right"
    pub tab: String,
    pub tab_depth: f64,
    pub tab_width: f64,
    pub tab_angle: f64,
    pub labels: Vec<String>,
    /// "raised", "top", "inlay" or "engraved", as on a rack
    pub label_style: String,
    pub label_size: f64,

    /// Text cut into the outside of the front wall.
    pub front: String,
    pub front_size: f64,

    /// Finger cutouts: front, back, left, right.
    pub cutouts: [bool; 4],
    /// Share of the wall, 0 to 1.
    pub cutout_width: f64,
    pub cutout_depth: f64,

    /// Hexagon holes in the outer walls.
    pub vents: bool,
    pub vent_size: f64,

    /// "none", "flat" or "stack"
    pub lid: String,
    pub lid_fit: f64,

    /// "sharp", "chamfer" or "round"
    pub edge: String,
    pub edge_size: f64,

    #[serde(flatten)]
    pub rim: Rim,
}

impl Default for Bin {
    fn default() -> Self {
        Bin {
            base: Base::default(),
            nx: 2.0,
            ny: 1.0,
            width: 100.0,
            depth: 60.0,
            units: 6.0,
            custom_height: false,
            height: 40.0,
            wall: 1.2,
            floor: 2.25,
            corner: 2.5,
            fillet: 1.6,
            lip: "stack".into(),
            cols: vec![1.0],
            rows: vec![1.0],
            merge: vec![],
            divider: 1.2,
            divider_drop: 0.0,
            removable: false,
            divider_fit: 0.3,
            scoop: true,
            scoop_r: 0.0,
            scoop_flush: true,
            slope: 0.0,
            tab: "full".into(),
            tab_depth: 12.0,
            tab_width: 30.0,
            tab_angle: 45.0,
            labels: vec![],
            label_style: "raised".into(),
            label_size: 6.0,
            front: String::new(),
            front_size: 10.0,
            cutouts: [false; 4],
            cutout_width: 0.5,
            cutout_depth: 15.0,
            vents: false,
            vent_size: 8.0,
            lid: "none".into(),
            lid_fit: 0.25,
            edge: "chamfer".into(),
            edge_size: 1.0,
            rim: Rim::default(),
        }
    }
}

/// Start and end of each compartment along one side.
fn split(size: f64, shares: &[f64], gap: f64) -> Vec<(f64, f64)> {
    let shares: Vec<f64> = shares.iter().copied().filter(|s| *s > 0.0 && s.is_finite()).collect();
    let shares = if shares.is_empty() { vec![1.0] } else { shares };
    let free = size - gap * (shares.len() - 1) as f64;
    let total: f64 = shares.iter().sum();
    let mut at = -size / 2.0;
    shares
        .iter()
        .map(|s| {
            let (a, b) = (at, at + free * s / total);
            at = b + gap;
            (a, b)
        })
        .collect()
}

/// How deep the front text is cut.
const FRONT: f64 = 0.4;

pub struct Built {
    pub parts: Vec<Part>,
    pub size: [f64; 3],
    pub notes: Vec<Note>,
    pub swap: Option<f64>,
    /// Where a colored rim can start at the lowest, and its top.
    pub body: (f64, f64),
}

impl Bin {
    pub fn build(&self) -> Result<Built, String> {
        let mut notes = vec![];
        let b = &self.base;
        let c = b.clearance;
        let half = |v: f64| (v * 2.0).round() / 2.0;
        let (nx, ny) = (half(self.nx).clamp(0.5, 20.0), half(self.ny).clamp(0.5, 20.0));
        let (w, d) = if b.grid() {
            (nx * b.pitch - c + b.extra().0, ny * b.pitch - c + b.extra().1)
        } else {
            (self.width, self.depth)
        };
        // The body height H is where the next bin rests. The lip stands above it.
        let h = if self.custom_height { self.height } else { self.units * 7.0 };
        let t = self.wall;
        let lip = self.lip == "stack";
        let rim = if lip { LIP } else { 0.0 };
        let z0 = b.z0();
        let floor = z0 + self.floor;
        if !(w >= 15.0 && d >= 15.0 && w <= 1000.0 && d <= 1000.0) {
            return Err("The bin must be between 15 and 1000 mm on each side.".into());
        }
        if !(0.4..=2.6).contains(&t) {
            return Err("Walls must be 0.4 to 2.6 mm thick.".into());
        }
        if !(0.4..=20.0).contains(&self.floor) {
            return Err("The floor must be 0.4 to 20 mm thick.".into());
        }
        // Room the lip and its 45 degree support take from the top.
        let land = if lip { LIP_LAND - t } else { 0.0 };
        let top = if lip { h - 1.2 - land } else { h };
        if !(h <= 500.0 && top - floor >= 4.0) {
            return Err(format!(
                "This bin is too short. Make it at least {} tall.",
                both((h + 4.0 - (top - floor)).ceil())
            ));
        }
        if t < 0.8 {
            notes.push(warn("Walls under 0.8 mm are one line wide on a 0.4 mm nozzle."));
        }

        let (iw, id) = (w - 2.0 * t, d - 2.0 * t);
        let removable = self.removable && self.cols.len() > 1;
        let cols = if removable {
            vec![(-iw / 2.0, iw / 2.0)]
        } else {
            split(iw, &self.cols, self.divider)
        };
        let rows = split(id, &self.rows, self.divider);
        let least = cols.iter().chain(&rows).map(|c| c.1 - c.0).fold(f64::MAX, f64::min);
        if least < 4.0 {
            return Err("Some compartments are under 4 mm (0.157 in) wide. Use fewer dividers.".into());
        }
        let rc = self.corner.clamp(0.3, least / 2.0 - 0.3).min(R_OUT);
        let rb = self.fillet.clamp(0.0, (rc - 0.05).min((top - floor) / 2.0));
        if rb + 0.01 < self.fillet {
            notes.push(info(format!(
                "Floor rounding was held to {}, just under the corner radius.",
                both(rb)
            )));
        }

        // One cavity per compartment, already shaped by its scoop, slope and tab.
        let depth = rows.iter().map(|r| r.1 - r.0).fold(f64::MAX, f64::min);
        let slope = if self.slope > 0.0 { self.slope.min(45.0) } else { 0.0 };
        let scoop = self.scoop && !removable;
        if self.scoop && removable {
            notes.push(info(
                "Scoops are off because slide-in dividers need a square corner to reach the front.",
            ));
        }
        let max_r = ((depth - 2.0) * 0.6).min(top - floor - 1.0);
        let auto_r = max_r.min(((top - floor) * 0.5).max(8.0));
        let sr = if self.scoop_r > 0.0 { self.scoop_r.min(max_r) } else { auto_r };
        if scoop && self.scoop_r > sr + 0.01 {
            notes.push(info(format!("Scoop radius was held to {} to fit the compartment.", both(sr))));
        }
        let tab_on = self.tab != "none";
        let raise = 0.6;
        // Keep raised text below the bin stacked above.
        // With a plain rim the tab is level with it, so labels print last.
        let zt = if lip { h - 0.8 - raise } else { h };
        // Lowered dividers take the tabs down with them.
        let drop = if cols.len() > 1 || rows.len() > 1 {
            self.divider_drop.clamp(0.0, h - floor - 3.0)
        } else {
            0.0
        };
        let zt = if drop > 0.0 { zt.min(h - drop - 0.2) } else { zt };
        // A back cutout takes away the wall behind the back row of tabs, so
        // those tabs must reach the dividers or side walls to hold on.
        let open_back = self.cutouts[1];
        if tab_on && open_back && removable {
            notes.push(info(
                "The back row has no label tabs, because the back cutout leaves nothing to hold them.",
            ));
        } else if tab_on && open_back && self.tab == "center" {
            notes.push(info(
                "The back row of label tabs runs full width, because the back cutout takes away the wall behind it.",
            ));
        }
        let tan = deg(self.tab_angle.clamp(30.0, 70.0)).tan();
        let edge = Edge::parse(&self.edge, self.edge_size);
        let many = !removable && (cols.len() > 1 || rows.len() > 1);
        // Finish the rim and the dividers together when they end at one height.
        let level = !lip && drop == 0.0;
        let thin = if !many {
            t
        } else if level {
            t.min(self.divider)
        } else {
            self.divider
        };
        let inner = edge.most((thin * 0.4).min(0.9));
        let q = 0.5 + inner.size();
        let lap = edge.most(0.6);
        let mut tab_reach = 0.0;
        let mut cavities = vec![];
        let mut texts = vec![];
        let joined = if removable { vec![] } else { self.joined(cols.len(), rows.len()) };
        if removable && !self.merge.is_empty() {
            notes.push(info("Compartments are not joined, because slide-in dividers run the whole width."));
        }
        // Compartments are numbered from the back left, the way a person reads them.
        // A joined one keeps the number of its back left corner.
        for j in (0..rows.len()).rev() {
            for i in 0..cols.len() {
                let [i0, j0, i1, j1] = joined
                    .iter()
                    .copied()
                    .find(|m| (m[0]..=m[2]).contains(&i) && (m[1]..=m[3]).contains(&j))
                    .unwrap_or([i, j, i, j]);
                if (i, j) != (i0, j1) {
                    continue;
                }
                let k = (rows.len() - 1 - j) * if removable { self.cols.len() } else { cols.len() } + i;
                let (x0, x1, y0, y1) = (cols[i0].0, cols[i1].1, rows[j0].0, rows[j1].1);
                let (cw, cd) = (x1 - x0, y1 - y0);
                let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
                let cavity = Node::Pocket {
                    x: cx,
                    y: cy,
                    z: floor,
                    w: cw,
                    d: cd,
                    h: h + rim + 1.0 - floor,
                    r: rc,
                    rb,
                };
                let mut fill = vec![];
                let (xa, xl) = (x0 - q, cw + 2.0 * q);
                // Ease the edges of this opening, except where the lip or a
                // taller outer wall carries on above them.
                let mut cavity = vec![cavity];
                if inner != Edge::Sharp && (level || many) {
                    let hold = |outer: bool| if outer && !level { inner.size() + 0.3 } else { 0.0 };
                    let (l, r) = (x0 + hold(x0 < 0.05 - iw / 2.0), x1 - hold(x1 > iw / 2.0 - 0.05));
                    let (f, b) = (y0 + hold(j0 == 0), y1 - hold(j == rows.len() - 1));
                    cavity.push(flare((l + r) / 2.0, (f + b) / 2.0, r - l, b - f, rc, h - drop, inner));
                }
                let front = if j0 == 0 { land } else { 0.0 };
                if slope > 0.0 {
                    let rise = (cd * deg(slope).tan()).min(top - floor - 2.0);
                    fill.push(prism(
                        Axis::X,
                        xa,
                        xl,
                        Loop::poly(&[
                            [y0 - q, floor - 1.0],
                            [y1 + q, floor - 1.0],
                            [y1 + q, floor + rise],
                            [y0 + 0.01, floor],
                            [y0 - q, floor],
                        ]),
                    ));
                }
                if scoop && sr >= 2.0 {
                    let off = if self.scoop_flush { front } else { 0.0 };
                    // The arc dips 0.03 mm into the floor so the surfaces cross
                    // instead of just touching, which CAD engines handle badly.
                    let (cy_, cz) = (y0 + off + sr, floor + sr - 0.03);
                    let a = (1.0 - 0.03 / sr).acos();
                    let p = |ang: f64| [cy_ - sr * ang.cos(), cz - sr * ang.sin()];
                    let (e, m) = (p(PI / 2.0 - a), p((PI / 2.0 - a) / 2.0));
                    let s = p(0.0);
                    let l = Loop {
                        start: s,
                        segs: vec![
                            Seg::Arc(m, e),
                            Seg::Line([e[0], floor - 1.0]),
                            Seg::Line([y0 - q, floor - 1.0]),
                            Seg::Line([y0 - q, h + rim + 2.0]),
                            Seg::Line([s[0], h + rim + 2.0]),
                        ],
                    };
                    if off > 0.0 {
                        fill.push(prism(Axis::X, xa, xl, l));
                    } else {
                        let l = Loop {
                            start: s,
                            segs: vec![
                                Seg::Arc(m, e),
                                Seg::Line([e[0], floor - 1.0]),
                                Seg::Line([y0 - q, floor - 1.0]),
                                Seg::Line([y0 - q, s[1]]),
                            ],
                        };
                        fill.push(prism(Axis::X, xa, xl, l));
                    }
                }
                let back = if j == rows.len() - 1 { land } else { 0.0 };
                if tab_on {
                    let td = (self.tab_depth + back).min(cd - 6.0).min((zt - 1.2 - floor - 1.0) / tan);
                    if td < 4.0 {
                        if k == 0 {
                            notes.push(warn("There is no room for label tabs. Make the bin taller or deeper."));
                        }
                    } else {
                        if td + 0.01 < self.tab_depth + back && k == 0 {
                            notes.push(info(format!("Label tabs were held to {} deep to fit.", both(td - back))));
                        }
                        tab_reach = f64::max(tab_reach, 1.2 + td * tan);
                        // Slide-in dividers drop in from above, so tabs leave a
                        // gap for each one and every compartment gets its own.
                        let spans: Vec<(f64, f64)> = if removable {
                            let s = split(iw, &self.cols, self.divider);
                            let (last, gap) = (s.len() - 1, self.divider_fit / 2.0);
                            s.iter()
                                .enumerate()
                                .map(|(i, s)| (if i > 0 { s.0 + gap } else { s.0 }, if i < last { s.1 - gap } else { s.1 }))
                                .collect()
                        } else {
                            vec![(x0, x1)]
                        };
                        let bare = open_back && j == rows.len() - 1;
                        for (n, &(x0, x1)) in spans.iter().enumerate() {
                            let label = self.labels.get(k + n).filter(|s| !s.trim().is_empty());
                            if bare && removable {
                                continue;
                            }
                            let (cw, cx) = (x1 - x0, (x0 + x1) / 2.0);
                            let tw = self.tab_width.min(cw);
                            // Run into a fixed wall, but stop at a slide-in divider.
                            let into = |edge: f64| {
                                if (edge.abs() - iw / 2.0).abs() < 0.01 || !removable {
                                    q
                                } else {
                                    0.0
                                }
                            };
                            let (tx0, tx1) = match self.tab.as_str() {
                                "left" => (x0 - into(x0), x0 + tw),
                                "right" => (x1 - tw, x1 + into(x1)),
                                "center" if tw < cw - 0.5 && !bare => (cx - tw / 2.0, cx + tw / 2.0),
                                _ => (x0 - into(x0), x1 + into(x1)),
                            };
                            let (nose, e) = (y1 - td, lap.size());
                            let mut segs = match lap {
                                Edge::Sharp => vec![Seg::Line([nose, zt])],
                                Edge::Chamfer(_) => vec![Seg::Line([nose + e, zt]), Seg::Line([nose, zt - e])],
                                Edge::Round(_) => {
                                    let k = e * (1.0 - 0.5f64.sqrt());
                                    vec![Seg::Line([nose + e, zt]), Seg::Arc([nose + k, zt - k], [nose, zt - e])]
                                }
                            };
                            segs.extend([Seg::Line([nose, zt - 1.2]), Seg::Line([y1 + q, zt - 1.2 - (td + q) * tan])]);
                            let l = Loop { start: [y1 + q, zt], segs };
                            fill.push(prism(Axis::X, tx0, tx1 - tx0, l));
                            if let Some(s) = label {
                                let (vx0, vx1) = (tx0.max(x0), tx1.min(x1));
                                let room = td - back - 1.6;
                                let mut cap = self.label_size.min(room);
                                if let Some(t0) = text::layout(s, cap) {
                                    let fit = vx1 - vx0 - 3.0;
                                    if t0.width > fit {
                                        cap *= fit / t0.width;
                                    }
                                    if cap < 1.5 {
                                        notes.push(warn(format!("There is no room for the label \"{s}\", so it was left off.")));
                                        continue;
                                    }
                                    if cap < 3.0 {
                                        notes.push(warn(format!(
                                            "The label \"{s}\" is only {} tall. Under 3 mm rarely prints cleanly.",
                                            both(cap)
                                        )));
                                    }
                                    if let Some(tx) = text::layout(s, cap) {
                                        texts.push((tx, (vx0 + vx1) / 2.0, y1 - back - (td - back) / 2.0));
                                    }
                                }
                            }
                        }
                    }
                }
                if removable {
                    let deep = |outer: bool| 1.6 + if outer { land } else { 0.0 };
                    fill.extend(self.guides(iw, y0, y1, floor, top, (deep(j == 0), deep(j == rows.len() - 1))));
                }
                cavities.push(cut(fuse(cavity), fill));
            }
        }

        // Dividers can stop short of the rim.
        if drop > 0.0 {
            let r = (R_OUT - t).max(0.3);
            cavities.push(slab(0.0, 0.0, iw, id, r, h - drop, rim + 2.0 + drop));
            let rim = edge.most((t * 0.4).min(0.9).min(drop - 0.2));
            if !lip && rim != Edge::Sharp {
                cavities.push(flare(0.0, 0.0, iw, id, r, h, rim));
            }
            if scoop {
                notes.push(info("Lowered dividers also trim scoops above that height."));
            }
        }

        let light = b.light && b.grid() && {
            let ok = slope == 0.0
                && self.dividers_on_grid(&cols, w, nx)
                && self.dividers_on_grid(&rows, d, ny)
                && !b.half
                && b.extra() == (0.0, 0.0);
            if !ok {
                notes.push(warn(
                    "Light feet need a level floor, full-size feet and dividers on the grid lines, so solid feet were used.",
                ));
            }
            ok
        };
        let (mut solids, holes) = b.build(nx, ny, &mut notes);
        // The stacking lip keeps its standard shape.
        let outer = if lip { Edge::Sharp } else { edge.most(t * 0.4) };
        solids.push(if b.grid() {
            capped(0.0, 0.0, w, d, R_OUT, z0, h + rim, outer)
        } else if edge == Edge::Sharp {
            slab(0.0, 0.0, w, d, R_OUT, 0.0, h + rim)
        } else {
            let foot = self.floor.min(t) * 0.45;
            let c = edge.most(0.6).size().min(foot);
            fuse(vec![
                Node::Stack {
                    x: 0.0,
                    y: 0.0,
                    secs: vec![
                        sec(w - 2.0 * c, d - 2.0 * c, R_OUT - c, 0.0),
                        sec(w, d, R_OUT, c),
                        sec(w, d, R_OUT, h / 2.0),
                    ],
                },
                capped(0.0, 0.0, w, d, R_OUT, h / 2.0, h + rim, outer),
            ])
        });
        let mut tools = vec![];
        if lip {
            // Keep the 45 degree support ring under the lip.
            let env = Node::Stack {
                x: 0.0,
                y: 0.0,
                secs: vec![
                    sec(w - 2.0 * t + 0.002, d - 2.0 * t + 0.002, (R_OUT - t).max(0.4) + 0.001, z0 - 1.0),
                    sec(w - 2.0 * t + 0.002, d - 2.0 * t + 0.002, (R_OUT - t).max(0.4) + 0.001, top),
                    sec(w - 2.0 * LIP_LAND, d - 2.0 * LIP_LAND, 1.15, top + land.max(0.01)),
                    sec(w - 2.0 * LIP_LAND, d - 2.0 * LIP_LAND, 1.15, h + LIP + 3.0),
                ],
            };
            tools.push(Node::Common {
                a: Box::new(fuse(cavities)),
                b: Box::new(env),
            });
            tools.push(lip_cut(w, d, h));
        } else {
            tools.extend(cavities);
        }
        if light {
            tools.extend(self.light_feet(nx, ny, floor, scoop.then_some(-d / 2.0 + t + sr + land)));
        }
        tools.extend(holes);
        let body_top = h + rim;
        self.cutouts(w, d, floor, body_top, tab_on, &mut tools, &mut notes);
        if self.vents {
            let hi = top - 2.0;
            self.vents(
                w,
                d,
                &cols,
                &rows,
                floor + rb + 1.5,
                hi,
                if tab_on { hi - tab_reach } else { hi },
                scoop,
                &mut tools,
                &mut notes,
            );
        }

        if let Some(t) = self.front_text(w, d, z0.max(1.0) + 0.8, h - 1.0, body_top, &mut notes) {
            tools.push(t);
        }

        let mut body = Node::Cut {
            base: Box::new(fuse(solids)),
            tools,
        };
        let mut parts = vec![];
        let last = !lip && drop == 0.0;
        let heights: Vec<f64> = texts.iter().map(|_| zt).collect();
        let swap = if last {
            crate::tools::swaps(&self.label_style, &heights, h, &mut notes)
        } else {
            None
        };
        let proud = if swap.is_some() { raise } else { 0.0 };
        if self.label_style == "top" && !texts.is_empty() && swap.is_none() {
            notes.push(info(
                "These labels sit below the rim, so the printer changes color in each of their layers. A plain rim with full-height dividers makes it one change.",
            ));
        }
        if !texts.is_empty() {
            let place = |z: f64, h: f64| texts.iter().map(|(t, x, y)| t.solid(*x, *y, z, h)).collect::<Vec<_>>();
            match self.label_style.as_str() {
                "engraved" => body = cut(body, place(zt - raise, raise + 0.5)),
                "inlay" => {
                    body = cut(body, place(zt - raise, raise + 0.5));
                    parts.push(Part {
                        name: "Labels".into(),
                        role: "label",
                        count: 1,
                        copies: vec![],
                        node: fuse(place(zt - raise, raise)),
                        color: None,
                    });
                }
                "top" => parts.push(Part {
                    name: "Labels".into(),
                    role: "label",
                    count: 1,
                    copies: vec![],
                    node: fuse(place(zt, raise)),
                    color: None,
                }),
                _ => {
                    let mut all = vec![body];
                    all.extend(place(zt - 0.3, raise + 0.3));
                    body = fuse(all);
                }
            }
        }
        parts.insert(
            0,
            Part {
                name: "Bin".into(),
                role: "print",
                count: 1,
                copies: vec![],
                node: body,
                color: None,
            },
        );
        if removable {
            let ch = (top - floor).min(h - self.divider_drop - floor);
            for (i, &(y0, y1)) in rows.iter().enumerate() {
                let n = self.cols.len() - 1;
                let name = if rows.len() == 1 {
                    "Divider".to_string()
                } else {
                    format!("Divider, row {}", rows.len() - i)
                };
                // The lip overhangs the walls, so a divider must be short enough
                // to drop straight past it.
                let past = land + 0.2;
                let end = |outer: bool| self.divider_fit.max(if lip && outer { past } else { 0.0 });
                let (ya, yb) = (y0 + end(i == 0), y1 - end(i == rows.len() - 1));
                // The bottom edge follows a sloped floor.
                let rise = if slope > 0.0 {
                    ((y1 - y0) * deg(slope).tan()).min(top - floor - 2.0)
                } else {
                    0.0
                };
                let bottom = |y: f64| {
                    if rise > 0.0 { rise * (y - y0) / (y1 - y0) + 0.15 } else { 0.0 }
                };
                let c = (rb.max(0.6) + 0.2).min((yb - ya) * 0.4);
                let c1 = if rise > rb { 0.3 } else { c };
                let ch = ch.max(bottom(yb) + c1 + 1.0).min(top - floor);
                let l = Loop::poly(&[
                    [ya + c, bottom(ya + c)],
                    [yb - c1, bottom(yb - c1)],
                    [yb, bottom(yb) + c1],
                    [yb, ch],
                    [ya, ch],
                    [ya, bottom(ya) + c],
                ]);
                let xs = self.guide_x(iw);
                let node = Node::At {
                    item: Box::new(prism(Axis::X, -self.divider / 2.0, self.divider, l)),
                    at: vec![[xs[0], 0.0, floor + 0.01]],
                };
                parts.push(Part {
                    name,
                    role: "divider",
                    count: n,
                    copies: xs[1..].iter().map(|x| [x - xs[0], 0.0, 0.0]).collect(),
                    node,
                    color: None,
                });
            }
        }
        if self.lid != "none" {
            if lip {
                parts.push(Part {
                    name: "Lid".into(),
                    role: "lid",
                    count: 1,
                    copies: vec![],
                    node: self.lid_node(w, d, h),
                    color: None,
                });
            } else {
                notes.push(warn("A lid needs the stacking lip to sit in. Turn the lip on."));
            }
        }
        Ok(Built {
            parts,
            size: [w, d, body_top + proud],
            notes,
            swap,
            body: (floor + 1.0, body_top),
        })
    }

    /// The joined compartments that make sense: inside the bin, and clear of each other.
    fn joined(&self, nx: usize, ny: usize) -> Vec<[usize; 4]> {
        let mut out: Vec<[usize; 4]> = vec![];
        for &[a, b, c, d] in &self.merge {
            let m = [a, b, c.min(nx - 1), d.min(ny - 1)];
            let clear = |o: &[usize; 4]| m[2] < o[0] || o[2] < m[0] || m[3] < o[1] || o[3] < m[1];
            if m[0] <= m[2] && m[1] <= m[3] && (m[0], m[1]) != (m[2], m[3]) && out.iter().all(clear) {
                out.push(m);
            }
        }
        out
    }

    /// Text to cut into the front wall, held to the height between lo and hi.
    fn front_text(&self, w: f64, d: f64, lo: f64, hi: f64, top: f64, notes: &mut Vec<Note>) -> Option<Node> {
        let s = self.front.trim();
        if s.is_empty() {
            return None;
        }
        if self.wall < FRONT + 0.4 {
            notes.push(warn("The front text needs walls at least 0.8 mm thick, so it was left off."));
            return None;
        }
        let hi = if self.cutouts[0] {
            hi.min(top - self.cutout_depth.max(3.0) - 1.0)
        } else {
            hi
        };
        let first = text::layout(s, 10.0)?;
        // Marks such as "/" stand taller than the letters.
        let cap = self
            .front_size
            .clamp(2.0, 60.0)
            .min((hi - lo) * 10.0 / first.tall)
            .min((w - 2.0 * R_OUT - 2.0) * 10.0 / first.width);
        if cap < 2.0 {
            notes.push(warn("There is no room for the front text, so it was left off."));
            return None;
        }
        if cap < 3.0 {
            notes.push(warn(format!("The front text is only {} tall. Under 3 mm rarely prints cleanly.", both(cap))));
        } else if cap + 0.05 < self.front_size {
            notes.push(info(format!("The front text was held to {} tall to fit.", both(cap))));
        }
        let t = text::layout(s, cap)?;
        Some(Node::Place {
            item: Box::new(t.solid(0.0, 0.0, 0.0, FRONT + 1.0)),
            // Read from the front: across, then up, cutting inwards from outside.
            m: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, FRONT - d / 2.0, 0.0, 1.0, 0.0, (lo + hi) / 2.0],
        })
    }

    fn dividers_on_grid(&self, spans: &[(f64, f64)], size: f64, n: f64) -> bool {
        n.fract() == 0.0
            && spans.windows(2).all(|s| {
                let at = ((s[0].1 + s[1].0) / 2.0 + (size + self.base.clearance) / 2.0) / self.base.pitch;
                ((at - at.round()) * self.base.pitch).abs() + self.divider / 2.0 < 2.6
            })
    }

    fn light_feet(&self, nx: f64, ny: f64, floor: f64, scoop_end: Option<f64>) -> Vec<Node> {
        let b = &self.base;
        let side = b.pitch - b.clearance - 4.3 - 2.0 * self.wall.max(1.2);
        let mut at = vec![];
        for (x, _) in b.cells(nx) {
            for (y, _) in b.cells(ny) {
                at.push([x, y, 0.0]);
            }
        }
        let mut keep = vec![];
        let o = b.pitch / 2.0 - 8.0;
        let hole = if b.magnets {
            (b.magnet_d / 2.0, b.magnet_h)
        } else {
            (b.screw_d / 2.0, 6.0)
        };
        if b.magnets || b.screws {
            let hz = if b.screws { 6.0 } else { hole.1 } + 1.0;
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                keep.push(cyl(sx * o, sy * o, 0.0, hole.0 + 1.5, hz));
            }
        }
        // Reaches 0.3 mm into the cavity above so no skin is left between them.
        let pocket = cut(slab(0.0, 0.0, side, side, 1.2, 1.2, floor + 0.3 - 1.2), keep);
        let all = Node::At {
            item: Box::new(pocket),
            at,
        };
        match scoop_end {
            // Stay solid under the scoop, which would otherwise hang in the air.
            Some(y) => vec![cut(all, vec![bar(-1000.0, -1000.0, -1.0, 1000.0, y, floor + 5.0)])],
            None => vec![all],
        }
    }

    fn guide_x(&self, iw: f64) -> Vec<f64> {
        split(iw, &self.cols, self.divider)
            .windows(2)
            .map(|s| (s[0].1 + s[1].0) / 2.0)
            .collect()
    }

    /// Pairs of ribs that hold a slide-in divider. They reach out past the lip.
    fn guides(&self, iw: f64, y0: f64, y1: f64, floor: f64, top: f64, ends: (f64, f64)) -> Vec<Node> {
        let rib = 1.2;
        let gap = self.divider / 2.0 + self.divider_fit / 2.0;
        let mut out = vec![];
        for x in self.guide_x(iw) {
            for (a, b) in [(x - gap - rib, x - gap), (x + gap, x + gap + rib)] {
                out.push(bar(a, y0 - 0.5, floor - 1.0, b, y0 + ends.0, top - 0.5));
                out.push(bar(a, y1 - ends.1, floor - 1.0, b, y1 + 0.5, top - 0.5));
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn cutouts(&self, w: f64, d: f64, floor: f64, top: f64, tab: bool, tools: &mut Vec<Node>, notes: &mut Vec<Note>) {
        for (i, on) in self.cutouts.iter().enumerate() {
            if !on {
                continue;
            }
            let side = if i < 2 { w } else { d };
            let half = (side * self.cutout_width.clamp(0.1, 0.9) / 2.0).min(side / 2.0 - R_OUT - 2.0);
            let deep = self.cutout_depth.clamp(3.0, top - floor - 2.0);
            if half < 4.0 {
                notes.push(warn("One wall is too short for a finger cutout."));
                continue;
            }
            let r = (half * 0.5).min(deep * 0.6).min(10.0);
            let (z0, k) = (top - deep, r * (1.0 - 0.5f64.sqrt()));
            let l = Loop {
                start: [-half, top + 1.0],
                segs: vec![
                    Seg::Line([-half, z0 + r]),
                    Seg::Arc([-half + k, z0 + k], [-half + r, z0]),
                    Seg::Line([half - r, z0]),
                    Seg::Arc([half - k, z0 + k], [half, z0 + r]),
                    Seg::Line([half, top + 1.0]),
                ],
            };
            let reach = LIP_LAND + 0.6;
            tools.push(match i {
                0 => prism(Axis::Y, -d / 2.0 - 1.0, reach + 1.0, l),
                1 => prism(Axis::Y, d / 2.0 - reach, reach + 1.0, l),
                2 => prism(Axis::X, -w / 2.0 - 1.0, reach + 1.0, l),
                _ => prism(Axis::X, w / 2.0 - reach, reach + 1.0, l),
            });
            if i == 1 && tab {
                notes.push(info("The back cutout goes through the label tab."));
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn vents(
        &self,
        w: f64,
        d: f64,
        cols: &[(f64, f64)],
        rows: &[(f64, f64)],
        lo: f64,
        hi: f64,
        hi_back: f64,
        scoop: bool,
        tools: &mut Vec<Node>,
        notes: &mut Vec<Note>,
    ) {
        let s = self.vent_size.clamp(3.0, 30.0); // across the flats
        let (web, r) = (2.4, s / 3f64.sqrt());
        let (px, pz) = (s + web, (s + web) * 0.75f64.sqrt());
        let before = tools.len();
        for side in 0..4 {
            if side == 0 && (scoop || !self.front.trim().is_empty()) {
                continue;
            }
            let hi = if side == 1 { hi_back } else { hi };
            let (len, spans) = if side < 2 { (w, cols) } else { (d, rows) };
            let nz = ((hi - lo - 2.0 * r) / pz).floor();
            if nz < 0.0 {
                continue;
            }
            let edges: Vec<f64> = spans.windows(2).map(|e| (e[0].1 + e[1].0) / 2.0).collect();
            let cut = self.cutouts[side].then(|| (len * self.cutout_width / 2.0 + 1.5, hi + 10.0 - self.cutout_depth));
            let mut at = vec![];
            for iz in 0..=(nz as i64) {
                let z = lo + r + iz as f64 * pz + (hi - lo - 2.0 * r - nz * pz) / 2.0;
                let n = ((len - 2.0 * (R_OUT + 2.0) - s) / px).floor();
                let odd = if iz % 2 == 1 { 0.5 } else { 0.0 };
                let mut i = -(n / 2.0) + odd;
                while i <= n / 2.0 + 1e-6 {
                    let u = i * px;
                    let clear = edges.iter().all(|e| (u - e).abs() > s / 2.0 + self.divider / 2.0 + 0.8)
                        && cut.is_none_or(|(cu, cz)| u.abs() > cu + s / 2.0 || z + r + 7.0 < cz)
                        && u.abs() + s / 2.0 <= len / 2.0 - R_OUT - 1.0;
                    if clear {
                        at.push(if side < 2 { [u, 0.0, z] } else { [0.0, u, z] });
                    }
                    i += 1.0;
                }
            }
            if at.is_empty() {
                continue;
            }
            let hex: Vec<P2> = (0..6)
                .map(|k| deg(30.0 + 60.0 * k as f64))
                .map(|a| [r * a.cos(), r * a.sin()])
                .collect();
            let t = self.wall + 0.6;
            let (axis, from) = match side {
                0 => (Axis::Y, -d / 2.0 - 1.0),
                1 => (Axis::Y, d / 2.0 - t),
                2 => (Axis::X, -w / 2.0 - 1.0),
                _ => (Axis::X, w / 2.0 - t),
            };
            tools.push(Node::At {
                item: Box::new(prism(axis, from, t + 1.0, Loop::poly(&hex))),
                at,
            });
        }
        if tools.len() == before {
            notes.push(warn("The walls are too small for this hole size."));
        } else if scoop {
            notes.push(info("The front wall stays solid behind the scoop."));
        }
    }

    fn lid_node(&self, w: f64, d: f64, h: f64) -> Node {
        let f = 2.0 * self.lid_fit.clamp(0.05, 1.0);
        let z = h + 0.01; // rests where a stacked bin would
        let plug = Node::Stack {
            x: 0.0,
            y: 0.0,
            secs: vec![
                sec(w - 5.4 - f, d - 5.4 - f, 0.9, z),
                sec(w - 3.8 - f, d - 3.8 - f, 1.7, z + 0.8),
                sec(w - 3.8 - f, d - 3.8 - f, 1.7, z + 2.6),
                sec(w, d, R_OUT, z + 2.6 + (3.8 + f) / 2.0),
            ],
        };
        let zp = z + 2.6 + (3.8 + f) / 2.0;
        if self.lid == "stack" {
            let plate = slab(0.0, 0.0, w, d, R_OUT, zp, 1.2 + LIP);
            return cut(fuse(vec![plug, plate]), vec![lip_cut(w, d, zp + 1.2)]);
        }
        // Printed top down, so this edge sits on the bed.
        let edge = Edge::Chamfer(Edge::parse(&self.edge, self.edge_size).size().min(0.5));
        fuse(vec![plug, capped(0.0, 0.0, w, d, R_OUT, zp, zp + 1.2, edge)])
    }
}

/// Eases the inside edge of an opening whose walls end at height z.
pub fn flare(x: f64, y: f64, w: f64, d: f64, r: f64, z: f64, edge: Edge) -> Node {
    let e = edge.size();
    let r = r.min(w.min(d) / 2.0 - 0.05);
    if let Edge::Round(_) = edge {
        return Node::Flare { x, y, z, w, d, r, e };
    }
    let at = |o: f64| sec(w + 2.0 * o, d + 2.0 * o, r + o, z - e + o);
    Node::Stack {
        x,
        y,
        secs: vec![at(0.0), at(e + 0.5)],
    }
}

/// The space a stacked bin drops into, from the resting height h up.
pub fn lip_cut(w: f64, d: f64, h: f64) -> Node {
    let s = |inset: f64, r: f64, z: f64| sec(w - 2.0 * inset, d - 2.0 * inset, r, z);
    Node::Stack {
        x: 0.0,
        y: 0.0,
        secs: vec![
            s(LIP_LAND, 1.15, h),
            s(1.9, 1.85, h + 0.7),
            s(1.9, 1.85, h + 2.5),
            s(0.0, R_OUT, h + 4.4),
            s(0.0, R_OUT, h + 5.0),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joined_compartments_stay_inside_and_apart() {
        let b = Bin {
            merge: vec![[0, 0, 1, 0], [1, 0, 2, 1], [2, 1, 9, 9], [5, 5, 6, 6], [0, 1, 0, 1]],
            ..Bin::default()
        };
        // The second cuts into the first, the fourth is outside, and the last is one cell.
        assert_eq!(b.joined(4, 2), [[0, 0, 1, 0], [2, 1, 3, 1]]);
    }

    #[test]
    fn front_text_shrinks_to_fit_or_says_why_not() {
        let say = |b: Bin| b.build().unwrap().notes.iter().map(|n| n.text.clone()).collect::<Vec<_>>().join(" ");
        let b = Bin {
            front: "M4 BOLTS".into(),
            front_size: 60.0,
            ..Bin::default()
        };
        assert!(say(b.clone()).contains("held to"));
        assert!(say(Bin { wall: 0.6, ..b }).contains("at least 0.8 mm"));
    }
}
