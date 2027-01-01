//! Gridfinity-compatible and plain bins, and the base shared by every organizer.
//!
//! Dimensions follow the values the community sources agree on; see
//! docs/research/gridfinity.md section 1.2.

use crate::colors::{Colors, mark};
use crate::magnets::{self, Glue};
use crate::recipe::*;
use crate::rim::Rim;
use crate::shape::Face;
use crate::text;
use crate::texture::{Patch, Texture, left};
use crate::units::both;
use crate::wall::Hang;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub const FOOT: f64 = 4.75;
pub const LIP: f64 = 4.4;
pub const R_OUT: f64 = 3.75;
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
    /// How far up a colored base goes, unless asked.
    pub fn foot(&self) -> f64 {
        if self.grid() { FOOT } else { 3.0 }
    }
    /// Pockets for magnets, when the bottom is flat.
    pub fn glue(&self) -> Glue {
        Glue {
            magnets: self.magnets && !self.grid(),
            magnet_d: self.magnet_d,
            magnet_h: self.magnet_h,
        }
    }
    /// Size of a magnet hole in a foot, which has little room.
    fn hole(&self) -> (f64, f64) {
        let (d, h) = magnets::size(self.magnet_d, self.magnet_h);
        (d.min(10.0), h.min(4.0))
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
                    let (d, h) = self.hole();
                    holes.push(Node::At {
                        item: Box::new(cyl(0.0, 0.0, -0.01, d / 2.0, h + 0.01)),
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
    /// Round cups in a solid block, with their labels cut into the bottoms.
    /// Joined ones become long slots.
    pub cups: bool,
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
    /// Which of the fonts in text.rs its letters use.
    pub font: String,

    /// Text cut into the outside of the front wall.
    pub front: String,
    pub front_size: f64,

    /// A low front with sloped sides, to reach in while another bin sits on top.
    pub open_front: bool,
    /// Height of the low front, and how far back the sides reach full height.
    /// 0 picks a size that suits the bin.
    pub front_h: f64,
    pub front_run: f64,
    /// A slot in the low front for a label card that slides in from above.
    pub card: bool,
    pub card_text: String,
    /// Ribs around the outside, as files from before textures asked for them.
    pub grip: bool,
    pub texture: Texture,
    /// Sides that get the texture: front, back, left, right.
    pub textured: [bool; 4],
    /// Text cut into the other three walls: back, left, right.
    pub sides: [String; 3],
    pub lid_text: String,
    pub lid_text_size: f64,

    /// Lanes from front to back, with slots for plates that can be moved.
    /// The lanes are the columns.
    pub slots: bool,
    /// From one slot to the next.
    pub slot_step: f64,
    /// Round floors, so tools roll to the middle.
    pub cradle: bool,
    /// Plates in each lane from the front, as text with commas between them.
    pub plates: Vec<String>,
    pub plate_fit: f64,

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
    #[serde(flatten)]
    pub paint: Colors,
    #[serde(flatten)]
    pub wall_back: Hang,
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
            cups: false,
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
            font: "plex".into(),
            label_size: 6.0,
            front: String::new(),
            front_size: 10.0,
            open_front: false,
            front_h: 0.0,
            front_run: 0.0,
            card: false,
            card_text: String::new(),
            grip: false,
            texture: Texture::default(),
            textured: [true; 4],
            sides: Default::default(),
            lid_text: String::new(),
            lid_text_size: 12.0,
            slots: false,
            slot_step: 15.0,
            cradle: true,
            plates: vec![],
            plate_fit: 0.15,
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
            paint: Colors::default(),
            wall_back: Hang::default(),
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

/// The label slot, from the outside in: a thin frame, the slot, a wall behind.
const FRAME: f64 = 0.8;
const SLOT: f64 = 1.6;
const CARD: f64 = 1.2;
const HOLDER: f64 = FRAME + SLOT + 1.0;

/// Movable plates lean back this far, so their labels face up out of a drawer.
/// The page turns them flat for printing by the same angle.
const LEAN: f64 = 25.0;
const PLATE: f64 = 1.6;
/// How far the plates reach into the walls.
const BITE: f64 = 0.9;

/// The low front of a bin, seen from the side.
struct Front {
    /// Top of the front wall.
    h: f64,
    /// Where the sides start to rise, and where they reach full height.
    from: f64,
    to: f64,
    top: f64,
}

impl Front {
    /// Height of the side walls this far back.
    fn at(&self, y: f64) -> f64 {
        if y <= self.from {
            self.h
        } else {
            self.h + (y - self.from) / (self.to - self.from) * (self.top - self.h)
        }
    }
    /// Everything above the low front.
    fn cut(&self, w: f64, d: f64) -> Node {
        let slope = (self.top - self.h) / (self.to - self.from);
        let (y, z) = (self.to + 2.0 / slope, self.top + 2.0);
        // The bend is rounded, so it neither cracks nor catches a sleeve.
        let turn = slope.atan();
        let r = 6.0f64.min((self.from + d / 2.0 - 0.5) / (turn / 2.0).tan());
        let back = r * (turn / 2.0).tan();
        let on = |a: f64| [self.from - back + r * a.sin(), self.h + r * (1.0 - a.cos())];
        prism(
            Axis::X,
            -w / 2.0 - 1.0,
            w + 2.0,
            Loop {
                start: [-d / 2.0 - 1.0, self.h],
                segs: vec![
                    Seg::Line(on(0.0)),
                    Seg::Arc(on(turn / 2.0), on(turn)),
                    Seg::Line([y, z]),
                    Seg::Line([-d / 2.0 - 1.0, z]),
                ],
            },
        )
    }
}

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
        // Magnets need a floor over them, and letters in cups are cut into it.
        let least = self.base.glue().floor(0.0) + if self.cups && self.base.glue().magnets { 0.6 } else { 0.0 };
        if self.floor < least {
            notes.push(info(format!("The floor is {} thick, to cover the magnets.", both(least))));
            return Bin { floor: least, ..self.clone() }.shaped(notes);
        }
        self.shaped(notes)
    }

    fn shaped(&self, mut notes: Vec<Note>) -> Result<Built, String> {
        if self.slots {
            return self.lanes(&mut notes).make(notes);
        }
        self.make(notes)
    }

    /// The same bin with everything a slotted tray needs, and nothing it can't have.
    fn lanes(&self, notes: &mut Vec<Note>) -> Bin {
        let least = if self.lip == "stack" { LIP_LAND } else { 2.2 };
        if self.wall + 0.01 < least {
            notes.push(info(format!("The walls are {} thick, to hold the slots.", both(least))));
        }
        let mut off = vec![];
        for (on, name) in [
            (self.rows.len() > 1, "front-to-back compartments"),
            (self.scoop, "scoops"),
            (self.slope > 0.0, "a sloped floor"),
            (self.tab != "none", "label tabs"),
            (self.open_front, "the open front"),
            (self.vents, "vents"),
        ] {
            if on {
                off.push(name);
            }
        }
        if !off.is_empty() {
            notes.push(info(format!("A slotted tray leaves out {}.", off.join(", "))));
        }
        Bin {
            wall: self.wall.max(least),
            divider: self.divider.max(2.0 * BITE + 0.8),
            rows: vec![1.0],
            merge: vec![],
            removable: false,
            divider_drop: 0.0,
            scoop: false,
            slope: 0.0,
            tab: "none".into(),
            open_front: false,
            vents: false,
            fillet: 0.0,
            base: Base { light: false, ..self.base.clone() },
            ..self.clone()
        }
    }

    /// Slots across every lane, and the plates that stand in them.
    fn slotted(&self, cols: &[(f64, f64)], y0: f64, y1: f64, floor: f64, h: f64, notes: &mut Vec<Note>) -> Result<(Vec<Node>, Vec<Part>), String> {
        let (tan, cos) = (deg(LEAN).tan(), deg(LEAN).cos());
        let fit = self.plate_fit.clamp(0.0, 0.5);
        // Thickness as a level cut sees it.
        let gap = (PLATE + 2.0 * fit) / cos;
        let top = h + LIP + 3.0;
        let (first, last) = (y0 + 1.0, y1 - 1.0 - gap - (h + LIP - floor) * tan);
        let step = self.slot_step.clamp(6.0, 200.0);
        let n = ((last - first) / step + 1e-6).floor();
        if n < 0.0 {
            return Err("This tray is too tall for its depth, so no slots fit. Make it deeper or lower.".into());
        }
        let n = n as usize + 1;
        let at = |i: usize| first + i as f64 * step;
        let lean = |y: f64, z: f64| y + (z - floor) * tan;
        let cuts = cols
            .iter()
            .map(|&(a, b)| Node::At {
                item: Box::new(prism(
                    Axis::X,
                    a - BITE,
                    b - a + 2.0 * BITE,
                    Loop::poly(&[[0.0, floor], [gap, floor], [lean(gap, top), top], [lean(0.0, top), top]]),
                )),
                at: (0..n).map(|i| [0.0, at(i), 0.0]).collect(),
            })
            .collect();
        let mut parts = vec![];
        // Along the plate, from the floor to just under whatever stacks on top.
        let long = (h - floor - 0.6) / cos;
        for (lane, &(a, b)) in cols.iter().enumerate() {
            let names: Vec<&str> = self.plates.get(lane).map(|s| s.split(',').map(str::trim).collect()).unwrap_or_default();
            let names = if names.iter().all(|s| s.is_empty()) && names.len() < 2 { vec![] } else { names };
            if names.len() > n {
                notes.push(warn(format!("Lane {} has {} plates but only {n} slots. The last ones were left off.", lane + 1, names.len())));
            }
            let count = names.len().min(n);
            for (k, name) in names.iter().take(n).enumerate() {
                let wide = b - a + 2.0 * (BITE - fit);
                let c = 0.6;
                // Drawn flat, with its lower edge at y = 0 and its face up.
                let (l, r) = (-wide / 2.0, wide / 2.0);
                let mut all = vec![prism(
                    Axis::Z,
                    0.0,
                    PLATE,
                    Loop::poly(&[[l + c, 0.0], [r - c, 0.0], [r, c], [r, long - c], [r - c, long], [l + c, long], [l, long - c], [l, c]]),
                )];
                if let Some(t) = text::layout(&self.font, name, 10.0).filter(|_| !name.is_empty()) {
                    let cap = self.label_size.min(10.0 * (b - a - 2.0) / t.width).min(10.0 * (long - 3.0) / t.tall);
                    if cap < 3.0 {
                        notes.push(warn(format!("The label \"{name}\" is only {} tall. Under 3 mm rarely prints cleanly.", both(cap))));
                    }
                    if let Some(t) = text::layout(&self.font, name, cap).filter(|_| cap > 1.5) {
                        all.push(mark("text", t.solid(0.0, long - 1.5 - t.tall / 2.0, PLATE - 0.3, 0.9)));
                    }
                }
                let (s, y) = (deg(LEAN).sin(), at(k * n / count) + gap);
                // Up along the lean, with the face to the front. Its back lower
                // edge stands on the floor, clear of the slot by the fit.
                let lift = 0.02;
                parts.push(Part {
                    name: if name.is_empty() { format!("Plate {}-{}", lane + 1, k + 1) } else { format!("Plate {name}") },
                    role: "plate",
                    count: 1,
                    copies: vec![],
                    node: Node::Place {
                        item: Box::new(fuse(all)),
                        m: [
                            1.0, 0.0, 0.0, (a + b) / 2.0, //
                            0.0, s, -cos, y - fit / cos + lift * tan, //
                            0.0, cos, s, floor + lift,
                        ],
                    },
                    zone: "",
                    color: None,
                    bed: None,
                    motion: None,
                });
            }
        }
        if parts.iter().any(|p| matches!(&p.node, Node::Place { item, .. } if matches!(**item, Node::Fuse { .. }))) {
            notes.push(info(format!("Plates print flat, labels up. For labels in a second color, change filament at {}.", both(PLATE))));
        }
        Ok((cuts, parts))
    }

    fn make(&self, mut notes: Vec<Note>) -> Result<Built, String> {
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
        let cups = self.cups && !self.slots;
        let removable = self.removable && self.cols.len() > 1 && !cups;
        // Cups stay clear of the lip, which leans in over the outer ones.
        let inset = if cups && lip { land + 1.2 } else { 0.0 };
        let apart = if cups { self.divider.max(1.2) } else { self.divider };
        let cols = if removable {
            vec![(-iw / 2.0, iw / 2.0)]
        } else {
            split(iw - 2.0 * inset, &self.cols, apart)
        };
        let rows = split(id - 2.0 * inset, &self.rows, apart);
        let least = cols.iter().chain(&rows).map(|c| c.1 - c.0).fold(f64::MAX, f64::min);
        if least < 4.0 {
            return Err("Some compartments are under 4 mm (0.157 in) wide. Use fewer dividers.".into());
        }
        let rc = self.corner.clamp(0.3, least / 2.0 - 0.3).min(R_OUT);
        let rb = self.fillet.clamp(0.0, (rc - 0.05).min((top - floor) / 2.0));
        if rb + 0.01 < self.fillet && !cups {
            notes.push(info(format!(
                "Floor rounding was held to {}, just under the corner radius.",
                both(rb)
            )));
        }

        let low = self.open_front.then(|| self.low_front(d, h, rim, floor, land, &mut notes)).transpose()?;
        let card = match &low {
            Some(f) if self.card => self.card_size(w, f, b.glue().floor(z0), &mut notes),
            None if self.card => {
                notes.push(info("A label card needs the open front, so its slot was left off."));
                None
            }
            _ => None,
        };

        // One cavity per compartment, already shaped by its scoop, slope and tab.
        let depth = rows.iter().map(|r| r.1 - r.0).fold(f64::MAX, f64::min);
        let slope = if self.slope > 0.0 && !cups { self.slope.min(45.0) } else { 0.0 };
        let scoop = self.scoop && !removable && !cups;
        if self.scoop && removable && !cups {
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
        let tab_on = self.tab != "none" && !cups;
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
                // A cup is as round as its cell allows, with a dished bottom.
                let (rc, rb) = if cups {
                    let r = cw.min(cd) / 2.0 - 0.02;
                    (r, (r * 0.35).min((top - floor) / 2.0))
                } else {
                    (rc, rb)
                };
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
                if let Some(s) = self.labels.get(k).filter(|s| cups && !s.trim().is_empty()) {
                    let (fw, fd) = (cw - 2.0 * rb - 1.0, cd - 2.0 * rb - 1.0);
                    // Inside the ends of the flat part, which are round.
                    let size = text::layout(&self.font, s, 10.0).map_or(0.0, |t| {
                        let k = fw.min(fd) / t.width.hypot(t.tall).max(0.1);
                        let long = if fw > fd { (fw / t.width).min(fd * 0.7 / t.tall) } else { 0.0 };
                        (10.0 * k.max(long)).min(self.label_size)
                    });
                    if size < 2.0 {
                        notes.push(warn(format!("There is no room for the label \"{s}\", so it was left off.")));
                    } else if let Some(t) = text::layout(&self.font, s, size) {
                        let deep = (self.floor * 0.5).min(0.6);
                        cavity.push(t.solid(cx, cy, floor - deep, deep + 0.3));
                    }
                }
                let front = if j0 == 0 { land } else { 0.0 };
                if let (Some(_), 0) = (card, j0) {
                    fill.push(bar(xa, y0 - q, floor - 1.0, xa + xl, HOLDER - d / 2.0, h));
                }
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
                    let off = if card.is_some() && j0 == 0 { off.max(HOLDER - t) } else { off };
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
                if self.slots && self.cradle {
                    // A shallow round, a little under the floor so the two cross.
                    let (sag, dip) = ((cw * 0.2).min((top - floor) * 0.35), floor - 0.03);
                    fill.push(prism(
                        Axis::Y,
                        y0 - q,
                        cd + 2.0 * q,
                        Loop {
                            start: [x0, floor + sag],
                            segs: vec![
                                Seg::Arc([cx, dip], [x1, floor + sag]),
                                Seg::Line([x1 + q, floor + sag]),
                                Seg::Line([x1 + q, floor - 1.0]),
                                Seg::Line([x0 - q, floor - 1.0]),
                                Seg::Line([x0 - q, floor + sag]),
                            ],
                        },
                    ));
                }
                let back = if j == rows.len() - 1 { land } else { 0.0 };
                if tab_on {
                    let td = (self.tab_depth + back).min(cd - 6.0).min((zt - 1.2 - floor - 1.0) / tan);
                    if low.as_ref().is_some_and(|f| f.at(y1 - td) < zt + 1.0) {
                        if i == 0 {
                            notes.push(info("Rows under the open front have no label tabs."));
                        }
                    } else if td < 4.0 {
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
                                if let Some(t0) = text::layout(&self.font, s, cap) {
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
                                    if let Some(tx) = text::layout(&self.font, s, cap) {
                                        texts.push((tx, (vx0 + vx1) / 2.0, y1 - back - (td - back) / 2.0));
                                    }
                                }
                            }
                        }
                    }
                }
                if removable {
                    let deep = |outer: bool| 1.6 + if outer { land } else { 0.0 };
                    let near = if card.is_some() && j == 0 { HOLDER - t + 1.6 } else { deep(j == 0) };
                    fill.extend(self.guides(iw, y0, y1, floor, top, (near, deep(j == rows.len() - 1))));
                }
                cavities.push(cut(fuse(cavity), fill));
            }
        }

        // Dividers can stop short of the rim.
        if drop > 0.0 {
            // The same corners as the compartments below. Any other radius leaves a
            // ledge, and a nearly equal one a sliver that CAD engines get wrong.
            cavities.push(slab(0.0, 0.0, iw, id, rc, h - drop, rim + 2.0 + drop));
            let rim = edge.most((t * 0.4).min(0.9).min(drop - 0.2));
            if !lip && rim != Edge::Sharp {
                cavities.push(flare(0.0, 0.0, iw, id, rc, h, rim));
            }
            if scoop {
                notes.push(info("Lowered dividers also trim scoops above that height."));
            }
        }

        let light = b.light && b.grid() && {
            let ok = slope == 0.0 && !cups
                && self.dividers_on_grid(&cols, w, nx)
                && self.dividers_on_grid(&rows, d, ny)
                && !b.half
                && b.extra() == (0.0, 0.0);
            if !ok {
                notes.push(warn(
                    "Light feet need a level floor, full-size feet, no cups and dividers on the grid lines, so solid feet were used.",
                ));
            }
            ok
        };
        let (mut solids, mut holes) = b.build(nx, ny, &mut notes);
        holes.extend(b.glue().under(w, d, (t + 0.6).max(2.5), &|_, _| true, &mut notes));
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
        } else if drop > 0.0 {
            // The opening shares walls with the compartments. Cutting them out
            // before the feet, cutouts and front keeps CAD engines from mixing
            // those shared faces up with the rest.
            solids = vec![cut(fuse(solids), cavities)];
        } else {
            tools.extend(cavities);
        }
        if light {
            tools.extend(self.light_feet(nx, ny, floor, scoop.then_some(-d / 2.0 + t + sr + land)));
        }
        tools.extend(holes);
        let body_top = h + rim;
        let mut loose = vec![];
        if self.slots {
            let (cuts, plates) = self.slotted(&cols, rows[0].0, rows[0].1, floor, h, &mut notes)?;
            tools.extend(cuts);
            loose = plates;
        }
        if let Some(f) = &low {
            tools.push(f.cut(w, d));
        }
        if let Some((cw, zs)) = card {
            let (y, hi) = (FRAME - d / 2.0, h + rim + 3.0);
            tools.push(bar(-cw / 2.0 - 0.25, y, zs, cw / 2.0 + 0.25, y + SLOT, hi));
            // The frame is open at the top, so raised letters slide past it.
            tools.push(bar(-cw / 2.0 + 2.0, -d / 2.0 - 1.0, zs + 1.6, cw / 2.0 - 2.0, y + 0.1, hi));
        }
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
                low.as_ref(),
                &mut tools,
                &mut notes,
            );
        }
        self.decorate(w, d, [z0, h, body_top], low.as_ref(), card.is_some(), &mut tools, &mut notes);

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
                "engraved" => body = cut(body, place(zt - raise, raise + 0.5).into_iter().map(|n| mark("text", n)).collect()),
                "inlay" => {
                    body = cut(body, place(zt - raise, raise + 0.5));
                    parts.push(Part {
                        name: "Labels".into(),
                        role: "label",
                        count: 1,
                        copies: vec![],
                        node: fuse(place(zt - raise, raise)),
                        zone: "",
                        color: None,
                        bed: None,
                        motion: None,
                    });
                }
                "top" => parts.push(Part {
                    name: "Labels".into(),
                    role: "label",
                    count: 1,
                    copies: vec![],
                    node: fuse(place(zt, raise)),
                    zone: "",
                    color: None,
                    bed: None,
                    motion: None,
                }),
                _ => {
                    let mut all = vec![body];
                    all.extend(place(zt - 0.3, raise + 0.3).into_iter().map(|n| mark("text", n)));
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
                zone: "",
                color: None,
                bed: None,
                motion: None,
            },
        );
        parts.append(&mut loose);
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
                let near = if card.is_some() && i == 0 { HOLDER - t + 0.2 } else { end(i == 0) };
                let (ya, yb) = (y0 + near, y1 - end(i == rows.len() - 1));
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
                let plate = prism(Axis::X, -self.divider / 2.0, self.divider, l);
                let node = Node::At {
                    item: Box::new(match &low {
                        // The plate is drawn from the floor up, so the cut comes down to it.
                        Some(f) => cut(
                            plate,
                            vec![Node::At {
                                item: Box::new(f.cut(w, d)),
                                at: vec![[0.0, 0.0, -floor - 0.01]],
                            }],
                        ),
                        None => plate,
                    }),
                    at: vec![[xs[0], 0.0, floor + 0.01]],
                };
                parts.push(Part {
                    name,
                    role: "divider",
                    count: n,
                    copies: xs[1..].iter().map(|x| [x - xs[0], 0.0, 0.0]).collect(),
                    node,
                    zone: "",
                    color: None,
                    bed: None,
                    motion: None,
                });
            }
        }
        if let Some((cw, zs)) = card {
            let (y, tall) = (FRAME - d / 2.0 + (SLOT - CARD) / 2.0, low.as_ref().map_or(h, |f| f.h) - zs - 0.3);
            let mut all = vec![bar(-cw / 2.0, y, zs + 0.1, cw / 2.0, y + CARD, zs + tall)];
            let s = self.card_text.trim();
            if let Some(first) = text::layout(&self.font, s, 10.0).filter(|_| !s.is_empty()) {
                let cap = (10.0 * (tall - 3.4) / first.tall).min(10.0 * (cw - 7.0) / first.width).min(10.0);
                if cap < 2.0 {
                    notes.push(warn("The label card’s text is too long to fit, so the card is blank."));
                } else if let Some(t) = text::layout(&self.font, s, cap) {
                    if cap < 3.0 {
                        notes.push(warn(format!("The label card’s text is only {} tall. Under 3 mm rarely prints cleanly.", both(cap))));
                    }
                    let letters = Node::Place {
                        item: Box::new(t.solid(0.0, 0.0, 0.0, 1.0)),
                        // Stands 0.7 mm proud of the card, still inside the front.
                        m: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, y + 0.3, 0.0, 1.0, 0.0, zs + (tall + 1.6) / 2.0],
                    };
                    all.push(mark("text", letters));
                }
            }
            parts.push(Part {
                name: "Label card".into(),
                role: "card",
                count: 1,
                copies: vec![],
                node: fuse(all),
                zone: "",
                color: None,
                bed: None,
                motion: None,
            });
        }
        if self.lid != "none" {
            if self.open_front {
                notes.push(warn("A bin with an open front can’t take a lid."));
            } else if lip {
                parts.push(Part {
                    name: "Lid".into(),
                    role: "lid",
                    count: 1,
                    copies: vec![],
                    node: self.lid_node(w, d, h, &mut notes),
                    zone: "",
                    color: None,
                    bed: None,
                    motion: None,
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

    /// Sizes of the open front.
    #[allow(clippy::too_many_arguments)]
    fn low_front(&self, d: f64, h: f64, rim: f64, floor: f64, land: f64, notes: &mut Vec<Note>) -> Result<Front, String> {
        let lowest = floor + 3.0;
        let most = h - land - 6.0;
        if most < lowest + 1.0 || d < 40.0 {
            return Err("An open front needs a taller or deeper bin.".into());
        }
        let auto = floor + (h - floor) * 0.35;
        let auto = if self.card { auto.max(self.base.z0() + 15.0) } else { auto };
        let fh = if self.front_h > 0.0 { self.front_h } else { auto }.clamp(lowest, most);
        if self.front_h > 0.0 && (fh - self.front_h).abs() > 0.05 {
            notes.push(info(format!("The front height was held to {}.", both(fh))));
        }
        let from = 4.0f64.max(R_OUT + 0.5) - d / 2.0;
        // One cell, so a bin one row shallower sits fully on the rim behind.
        let auto = if self.base.grid() { self.base.pitch } else { 45.0 }.min(d * 0.55);
        let run = if self.front_run > 0.0 { self.front_run } else { auto }.clamp(10.0, d - 12.0);
        if self.front_run > 0.0 && (run - self.front_run).abs() > 0.05 {
            notes.push(info(format!("The opening was held to {} deep.", both(run))));
        }
        if self.base.grid() && rim > 0.0 {
            let cells = ((d - run) / self.base.pitch + 0.05).floor();
            if cells >= 1.0 {
                notes.push(info(format!(
                    "Stack bins as wide as this one and up to {cells} {} deep on it, lined up at the back.",
                    if cells > 1.0 { "cells" } else { "cell" }
                )));
            }
        }
        Ok(Front {
            h: fh,
            from,
            to: run - d / 2.0,
            top: h + rim,
        })
    }

    /// Width of the label card, and where it stands.
    fn card_size(&self, w: f64, f: &Front, z0: f64, notes: &mut Vec<Note>) -> Option<(f64, f64)> {
        let (cw, tall) = ((w - 2.0 * R_OUT - 4.0).min(80.0), (f.h - z0 - 1.2).min(14.0));
        if cw < 20.0 || tall < 7.5 {
            notes.push(warn("There is no room for the label card. Make the front higher or the bin wider."));
            return None;
        }
        Some((cw, f.h - tall))
    }

    /// Text and texture on the four outside walls. `z` is where the body
    /// starts, its height, and the top of its lip.
    #[allow(clippy::too_many_arguments)]
    fn decorate(&self, w: f64, d: f64, z: [f64; 3], low: Option<&Front>, card: bool, tools: &mut Vec<Node>, notes: &mut Vec<Note>) {
        let texture = if self.grip && !self.texture.on() { Texture { kind: "ribs".into(), size: 5.0, depth: 0.5 } } else { self.texture.clone() };
        let [z0, h, top] = z;
        let (x, y) = (w / 2.0, d / 2.0);
        let (a, b) = (x - R_OUT, y - R_OUT);
        let flat = |from: P2, to: P2| Face::Flat { from, to };
        let faces = [flat([-a, -y], [a, -y]), flat([a, y], [-a, y]), flat([-x, b], [-x, -b]), flat([x, -b], [x, b])];
        let words = [&self.front, &self.sides[0], &self.sides[1], &self.sides[2]];
        let names = ["front", "back", "left", "right"];
        let mut patches = vec![];
        for side in 0..4 {
            let (f, s) = (faces[side], words[side].trim());
            let long = f.long();
            // An open front takes the place of cutouts in front and at the sides.
            let dip = self.cutouts[side] && (low.is_none() || side == 1);
            let under = |z: f64| if dip { z.min(top - self.cutout_depth.max(3.0) - 1.0) } else { z };
            if side == 0 && card {
                if !s.is_empty() {
                    notes.push(info("The label card takes the place of the front text."));
                }
                continue;
            }
            let mut plate = None;
            if !s.is_empty() {
                let lo = z0.max(1.0) + 0.8;
                let full = [1.0, long - 1.0, lo, under(h - 1.0)];
                let rooms = match (low, side) {
                    (Some(l), 0) => vec![[1.0, long - 1.0, lo, l.h - 1.0]],
                    // Beside an open front there is a low strip and a tall end.
                    (Some(l), 2 | 3) => {
                        let tall = (y - l.to - R_OUT - 2.0).max(0.0);
                        vec![[1.0, long - 1.0, lo, l.h - 1.0], if side == 2 { [1.0, tall, lo, h - 1.0] } else { [long - tall, long - 1.0, lo, h - 1.0] }]
                    }
                    _ => vec![full],
                };
                let (cuts, at) = self.wall_text(s, names[side], f, &rooms, notes);
                tools.extend(cuts);
                plate = at;
            }
            if self.vents || !self.textured[side] {
                continue;
            }
            let (lo, hi) = (z0 + 2.0, under(h - 2.5));
            let hi = if side == 0 { low.map_or(hi, |l| l.h - 2.0) } else { hi };
            let mut area = vec![[0.5, lo], [long - 0.5, lo], [long - 0.5, hi], [0.5, hi]];
            if let (Some(l), 2 | 3) = (low, side) {
                // Stops short of the slope, and runs along it.
                let ends = if side == 2 { [b - l.from, b - l.to] } else { [l.to + b, l.from + b] };
                let zs = if side == 2 { [l.h, l.top] } else { [l.top, l.h] };
                area = left(area, [ends[0], zs[0]], [ends[1], zs[1]], 2.5);
                if area.len() < 3 {
                    continue;
                }
            }
            let p = Patch::new(f, area);
            patches.extend(match plate {
                Some((at, size)) => p.around(at, size),
                None => Some(p),
            });
        }
        if self.vents && texture.on() {
            notes.push(info("The vents take the place of the texture."));
        } else if texture.on() && patches.is_empty() {
            notes.push(info("Every side with the texture has text or a label card, so none was added."));
        } else {
            tools.extend(texture.cut(&patches, self.wall, notes));
        }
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

    /// Text to cut into a wall, in whichever of these areas it can be biggest.
    /// Each area is its start and end along the wall, then its bottom and top.
    fn wall_text(&self, s: &str, name: &str, f: Face, rooms: &[[f64; 4]], notes: &mut Vec<Note>) -> (Vec<Node>, Option<(P2, P2)>) {
        if self.wall < FRONT + 0.4 {
            notes.push(warn(format!("The text on the {name} needs walls at least 0.8 mm thick, so it was left off.")));
            return (vec![], None);
        }
        let Some(first) = text::layout(&self.font, s, 10.0) else {
            return (vec![], None);
        };
        // Marks such as "/" stand taller than the letters.
        let most = |r: &[f64; 4]| ((r[3] - r[2]) * 10.0 / first.tall).min((r[1] - r[0]) * 10.0 / first.width);
        let Some(room) = rooms.iter().max_by(|a, b| most(a).total_cmp(&most(b))) else {
            return (vec![], None);
        };
        let cap = self.front_size.clamp(2.0, 60.0).min(most(room));
        if cap < 2.0 {
            notes.push(warn(format!("There is no room for the text on the {name}, so it was left off.")));
            return (vec![], None);
        }
        if cap < 3.0 {
            notes.push(warn(format!("The text on the {name} is only {} tall. Under 3 mm rarely prints cleanly.", both(cap))));
        } else if cap + 0.05 < self.front_size {
            notes.push(info(format!("The text on the {name} was held to {} tall to fit.", both(cap))));
        }
        let at = [(room[0] + room[1]) / 2.0, (room[2] + room[3]) / 2.0];
        text::layout(&self.font, s, cap).map_or((vec![], None), |t| (f.engrave(&t, at[0], at[1], FRONT), Some((at, [t.width, t.tall]))))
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
            (b.hole().0 / 2.0, b.hole().1)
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
            if !on || (i == 0 && self.open_front) {
                continue;
            }
            if i > 1 && self.open_front {
                notes.push(info("Side cutouts are off, because the open front already lowers the sides."));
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
        low: Option<&Front>,
        tools: &mut Vec<Node>,
        notes: &mut Vec<Note>,
    ) {
        let s = self.vent_size.clamp(3.0, 30.0); // across the flats
        let (web, r) = (2.4, s / 3f64.sqrt());
        let (px, pz) = (s + web, (s + web) * 0.75f64.sqrt());
        let before = tools.len();
        for side in 0..4 {
            if side == 0 && (scoop || low.is_some() || !self.front.trim().is_empty()) || (side > 0 && !self.sides[side - 1].trim().is_empty()) {
                continue;
            }
            let hi = if side == 1 { hi_back } else { hi };
            let (len, spans) = if side < 2 { (w, cols) } else { (d, rows) };
            let nz = ((hi - lo - 2.0 * r) / pz).floor();
            if nz < 0.0 {
                continue;
            }
            let edges: Vec<f64> = spans.windows(2).map(|e| (e[0].1 + e[1].0) / 2.0).collect();
            let cut = (self.cutouts[side] && (side < 2 || low.is_none())).then(|| (len * self.cutout_width / 2.0 + 1.5, hi + 10.0 - self.cutout_depth));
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
                        && (side < 2 || low.is_none_or(|f| f.at(u - s / 2.0) > z + r + 3.0))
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

    fn lid_node(&self, w: f64, d: f64, h: f64, notes: &mut Vec<Note>) -> Node {
        let lid = self.bare_lid(w, d, h);
        let s = self.lid_text.trim();
        let Some(first) = text::layout(&self.font, s, 10.0) else {
            return lid;
        };
        let edge = if self.lid == "stack" { LIP_LAND + 1.5 } else { 3.0 };
        let cap = self.lid_text_size.clamp(2.0, 100.0).min(10.0 * (w - 2.0 * edge) / first.width).min(10.0 * (d - 2.0 * edge) / first.tall);
        if cap < 3.0 {
            notes.push(warn(format!("The text on the lid is only {} tall. Under 3 mm rarely prints cleanly.", both(cap))));
        } else if cap + 0.05 < self.lid_text_size {
            notes.push(info(format!("The text on the lid was held to {} tall to fit.", both(cap))));
        }
        let top = h + 0.01 + 2.6 + (3.8 + 2.0 * self.lid_fit.clamp(0.05, 1.0)) / 2.0 + 1.2;
        match text::layout(&self.font, s, cap) {
            Some(t) if cap > 1.5 => cut(lid, vec![mark("text", t.solid(0.0, 0.0, top - 0.6, 1.1))]),
            _ => lid,
        }
    }

    fn bare_lid(&self, w: f64, d: f64, h: f64) -> Node {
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
    fn a_bin_one_row_shallower_rests_on_an_open_front() {
        let b = Bin { open_front: true, card: true, card_text: "M4 NUTS".into(), nx: 2.0, ny: 3.0, units: 9.0, tab: "none".into(), ..Bin::default() };
        let o = b.build().unwrap();
        assert!(o.parts.iter().any(|p| p.role == "card"));
        assert!(o.notes.iter().any(|n| n.text.contains("up to 2 cells deep")), "{:?}", o.notes);
        // Its height is still the full height, measured at the back.
        assert_eq!(o.size[2], 63.0 + LIP);
    }

    #[test]
    fn a_slotted_tray_holds_the_plates_it_is_given() {
        let b = Bin { slots: true, nx: 2.0, ny: 4.0, cols: vec![1.0, 1.0], plates: vec!["1/4, 5/16, 3/8".into(), ",,".into()], ..Bin::default() };
        let o = b.build().unwrap();
        assert_eq!(o.parts.iter().filter(|p| p.role == "plate").count(), 6);
        // 80 of them can't all have a slot, and the app must say so.
        let many = Bin { plates: vec![",".repeat(79)], ..b };
        assert!(many.build().unwrap().notes.iter().any(|n| n.text.contains("80 plates")));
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

    #[test]
    fn cups_fit_the_lip_and_say_when_a_number_does_not() {
        let mut b = Bin { cups: true, labels: vec!["12".into()], ..Bin::default() };
        assert!(b.build().unwrap().notes.iter().all(|n| !n.text.contains("no room")));
        b.cols = vec![1.0; 12];
        b.labels = vec!["A very long name".into()];
        assert!(b.build().unwrap().notes.iter().any(|n| n.text.contains("no room")));
    }
}
