//! Boxes that close: a screw-top canister, a tip-out bin, a hinged case and a
//! unit of drawers.
//! Every part is built where it sits when the box is closed.

use crate::bin::{Base, LIP, R_OUT, lip_cut};
use crate::bounds;
use crate::colors::{Colors, mark};
use crate::magnets::{self, Glue};
use crate::recipe::*;
use crate::shape::{Face, Path, Shape};
use crate::text;
use crate::texture::{Keep, Patch, Texture, Wrap, left, wrap};
use crate::units::both;
use crate::wall::{self, Hang};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, SQRT_2};

/// Lid up, bed down.
const OVER: [f64; 9] = [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0];
/// Standing on its back.
const BACK: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0];
/// Lying on its face.
const FACE: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0];
/// Standing on its left end.
const SIDE: [f64; 9] = [0.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Boxed {
    /// "canister", "tipout", "case" or "chest"
    pub shape: String,
    pub canister: Canister,
    pub tipout: TipOut,
    pub case: Case,
    pub chest: Chest,
    #[serde(flatten)]
    pub paint: Colors,
}

impl Default for Boxed {
    fn default() -> Self {
        Boxed {
            shape: "canister".into(),
            canister: Canister::default(),
            tipout: TipOut::default(),
            case: Case::default(),
            chest: Chest::default(),
            paint: Colors::default(),
        }
    }
}

pub struct Made {
    pub parts: Vec<Part>,
    pub size: [f64; 3],
    /// Left, front, right and back limits.
    pub reach: [f64; 4],
    pub notes: Vec<Note>,
    /// Where others like it go beside it.
    pub nest: Vec<Beside>,
}

/// A neighbor: how far over it stands, and whether it is turned half around.
#[derive(Clone, Debug, Serialize)]
pub struct Beside {
    pub at: [f64; 3],
    pub turn: bool,
}

type Done = (Vec<Part>, Vec<Note>, Vec<Beside>);

/// Air left between neighbors.
const APART: f64 = 0.5;

impl Boxed {
    /// How far up a colored base goes, unless asked.
    pub fn foot(&self) -> f64 {
        if self.shape == "chest" && self.chest.feet && !self.chest.hang.on() { crate::bin::FOOT } else { 3.0 }
    }

    pub fn build(&self) -> Result<Made, String> {
        let (parts, notes, nest) = match self.shape.as_str() {
            "tipout" => self.tipout.build()?,
            "case" => self.case.build()?,
            "chest" => self.chest.build()?,
            _ => self.canister.build()?,
        };
        let [lo, hi] = parts.iter().filter(|p| p.name != wall::HOOK).fold(bounds::EMPTY, |b, p| bounds::join(b, bounds::of(&p.node)));
        Ok(Made { parts, size: [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]], reach: [lo[0], lo[1], hi[0], hi[1]], notes, nest })
    }
}

fn part(name: &str, role: &'static str, node: Node, bed: Option<[f64; 9]>, motion: Option<Motion>) -> Part {
    Part {
        name: name.into(),
        role,
        count: 1,
        copies: vec![],
        node,
        zone: match name {
            "Lid" => "lid",
            "Bucket" => "bucket",
            "Latch" => "latch",
            _ if name.starts_with("Drawer ") => "drawer",
            _ => "body",
        },
        color: None,
        bed,
        motion,
    }
}

fn finite(all: &[f64]) -> Result<(), String> {
    if all.iter().all(|v| v.is_finite()) { Ok(()) } else { Err("A size is not a number".into()) }
}

/// Letters no larger than asked that fit in w by h, or nothing.
fn letters(font: &str, s: &str, size: f64, w: f64, h: f64, notes: &mut Vec<Note>) -> Option<text::Text> {
    let t = text::layout(font, s.trim(), 10.0)?;
    let cap = size.min(10.0 * w / t.width).min(10.0 * h / t.tall);
    if cap < 2.0 {
        notes.push(warn(format!("There is no room for the text \"{}\".", s.trim())));
        return None;
    }
    if cap < 3.0 {
        notes.push(warn(format!("The text \"{}\" is only {} tall. Under 3 mm rarely prints cleanly.", s.trim(), both(cap))));
    } else if cap + 0.05 < size {
        notes.push(info(format!("The text \"{}\" is {} tall, the most that fits.", s.trim(), both(cap))));
    }
    text::layout(font, s.trim(), cap)
}

/// Depth of letters cut into a lid. They print against the bed.
const CUT: f64 = 0.6;

/// What is written on a side.
struct Words<'a> {
    font: &'a str,
    text: &'a str,
    size: f64,
}

/// Texture and letters for the outside, between two heights. It stays
/// plain around the letters.
fn dress(faces: &[Face], z: [f64; 2], wall: f64, tex: &Texture, words: Option<Words>, notes: &mut Vec<Note>) -> Vec<Node> {
    let (mut tools, mut patches) = (vec![], vec![]);
    let edge = 1.5;
    let front = faces.iter().position(|f| f.looks()[1] < -0.99);
    let words = words.filter(|w| !w.text.trim().is_empty());
    if words.is_some() && front.is_none() {
        notes.push(warn("The front is too small for text."));
    }
    for (i, f) in faces.iter().enumerate() {
        let Some(w) = words.as_ref().filter(|_| Some(i) == front) else {
            patches.push(Patch::whole(*f, edge, z[0], z[1]));
            continue;
        };
        let long = f.long();
        // Letters read well a third of the way round at most.
        let room = match f {
            Face::Flat { .. } => long - 4.0,
            Face::Round { r, .. } => (long - 4.0).min(2.1 * r),
        };
        let Some(t) = letters(w.font, w.text, w.size, room, z[1] - z[0], notes) else {
            patches.push(Patch::whole(*f, edge, z[0], z[1]));
            continue;
        };
        tools.extend(f.engrave(&t, long / 2.0, (z[0] + z[1]) / 2.0, CUT.min(wall - 0.7)));
        patches.extend(Patch::whole(*f, edge, z[0], z[1]).around([long / 2.0, (z[0] + z[1]) / 2.0], [t.width, t.tall]));
    }
    tools.extend(tex.cut(&patches, wall, notes));
    tools
}

fn nearest(notes: &mut Vec<Note>, s: &Shape, w: f64, d: f64) {
    if (s.w - w).abs() > 0.05 || (s.d - d).abs() > 0.05 {
        notes.push(info(format!("This shape is {} by {}, the nearest it can be.", both(s.w), both(s.d))));
    }
}

/// Whether a circle lies inside a shape.
fn within(s: &Shape, p: P2, r: f64) -> bool {
    (0..24).map(|i| (i as f64 * PI / 12.0).sin_cos()).all(|(sin, cos)| {
        let (x, y) = (p[0] + r * cos, p[1] + r * sin);
        y.abs() <= s.d / 2.0 && x.abs() <= s.half(y, 0.0)
    })
}

// ---------------------------------------------------------------- canister

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Canister {
    /// A shape from shape.rs, seen from above. The thread is always round.
    pub outline: String,
    /// Outside, with the lid on. Round ones only have the first.
    pub across: f64,
    pub depth: f64,
    pub corner: f64,
    pub height: f64,
    pub wall: f64,
    pub floor: f64,
    /// Height of the lid, or 0 for just what the thread needs.
    pub lid: f64,
    pub pitch: f64,
    /// Gap between the threads, all around.
    pub fit: f64,
    /// Thickness of a flat gasket under the lid, or 0 for none.
    pub gasket: f64,
    pub grip: bool,
    #[serde(flatten)]
    pub glue: Glue,
    pub texture: Texture,
    /// Goes on around the lid when the lid has no grip grooves.
    pub lid_texture: bool,
    /// A texture of its own for the side of the lid.
    pub lid_look: Option<Texture>,
    pub font: String,
    pub text: String,
    pub text_size: f64,
    /// Text on the front of the body.
    pub side: String,
    pub side_size: f64,
}

impl Default for Canister {
    fn default() -> Self {
        Canister {
            outline: "round".into(),
            across: 80.0,
            depth: 80.0,
            corner: 6.0,
            height: 90.0,
            wall: 2.0,
            floor: 2.0,
            lid: 0.0,
            pitch: 4.0,
            fit: 0.3,
            gasket: 0.0,
            grip: true,
            glue: Glue::default(),
            texture: Texture { size: 10.0, ..Texture::default() },
            lid_texture: true,
            lid_look: None,
            font: "plex".into(),
            text: String::new(),
            text_size: 9.0,
            side: String::new(),
            side_size: 9.0,
        }
    }
}

/// Plain neck under the thread.
const START: f64 = 1.0;
const TURNS: f64 = 2.5;

impl Canister {
    fn build(&self) -> Result<Done, String> {
        finite(&[self.across, self.depth, self.corner, self.height, self.wall, self.floor, self.lid, self.pitch, self.fit, self.gasket, self.text_size, self.side_size])?;
        let mut notes = vec![];
        let w = self.across.clamp(30.0, 400.0);
        let round = self.outline == "round";
        let d = if round { w } else { self.depth.clamp(30.0, 400.0) };
        let shape = Shape::new(&self.outline, w, d, self.corner);
        nearest(&mut notes, &shape, w, d);
        // The thread goes in the biggest circle that fits the shape.
        let (r, h) = (shape.inner(), self.height.clamp(20.0, 400.0));
        let (wall, roof) = (self.wall.clamp(1.2, 6.0), self.floor.clamp(1.0, 8.0));
        let floor = self.glue.floor(roof);
        let (pitch, fit, gasket) = (self.pitch.clamp(2.5, 6.0), self.fit.clamp(0.1, 0.8), self.gasket.clamp(0.0, 4.0));
        // Flanks at 45 degrees print without support, on the neck and in the lid.
        let deep = 0.3 * pitch;
        let crest = r - wall.max(2.0) - fit;
        let bore = crest - deep - 1.6;
        if bore < 6.0 {
            return Err("This is too small for a screw lid. Make it bigger, or pick a shape closer to round.".into());
        }
        let neck = TURNS * pitch + START;
        // A gasket is squeezed to about four fifths.
        let gap = if gasket > 0.0 { (gasket * 0.8).max(0.3) } else { 0.3 };
        let least = neck + gap + roof.max(1.6);
        let lid = if self.lid <= 0.0 { least } else { self.lid.max(least) };
        if self.lid > 0.0 && self.lid + 0.05 < least {
            notes.push(info(format!("The lid is {} tall, the least this thread needs.", both(least))));
        }
        let (zs, c) = (h - lid, 1.0);
        if zs < floor + 5.0 {
            return Err(format!("With this lid the canister must be at least {} tall.", both(lid + floor + 5.0)));
        }
        let zt = zs + neck;
        let belly = r - wall;
        let (low, high) = (zs - 1.0 - (belly - bore), zs - 1.0);
        let mut line = vec![[0.0, 0.0], [r - c, 0.0], [r, c], [r, zs - 0.4], [r - 0.4, zs], [crest, zs]];
        line.extend([[crest, zt - deep - 0.3], [crest - deep - 0.3, zt], [bore, zt]]);
        // The inside narrows to the neck at 45 degrees where there is height for it.
        let side = if belly - bore > 0.2 && low > floor + 3.0 {
            line.extend([[bore, high], [belly, low]]);
            belly
        } else {
            bore
        };
        line.extend([[side, floor + 1.5], [side - 1.5, floor], [0.0, floor]]);
        let turned = |pts: &[P2]| Node::Turn { x: 0.0, y: 0.0, outline: Loop::poly(pts) };
        let groove = |r: f64, root: f64, narrow: f64, z: f64, top: f64, at: f64| Node::Thread {
            x: 0.0,
            y: 0.0,
            z,
            h: top - z,
            r,
            root,
            wide: narrow + deep,
            narrow,
            pitch,
            at,
        };
        let faces = shape.faces();
        let dip = groove(crest, crest - deep, 0.1 * pitch, zs + START, zt + 1.0, zs);
        let mut tools = vec![];
        let body = if round {
            turned(&line)
        } else {
            // The inside follows the shape, then narrows to the neck at 45 degrees.
            let far = shape.outer() + 1.0;
            let low = floor.max(high - (far - bore));
            let mut cone = vec![[0.0, floor], [far.min(bore + high - floor), floor]];
            if low > floor + 0.01 {
                cone.push([far, low]);
            }
            cone.extend([[bore, high], [bore, zt + 1.0], [0.0, zt + 1.0]]);
            tools.push(Node::Common {
                a: Box::new(turned(&cone)),
                b: Box::new(prism(Axis::Z, floor - 1.0, zt + 3.0 - floor, shape.outline(wall))),
            });
            let neck = [[0.0, zs - 2.0], [crest, zs - 2.0], [crest, zt - deep - 0.3], [crest - deep - 0.3, zt], [0.0, zt]];
            fuse(vec![shape.solid(&[(c, 0.0), (0.0, c), (0.0, zs - 0.4), (0.4, zs)]), turned(&neck)])
        };
        tools.push(dip);
        tools.extend(self.glue.under(shape.w, shape.d, wall + 0.6, &|p, r| within(&shape, p, r + wall + 0.6), &mut notes));
        tools.extend(dress(&faces, [3.0, zs - 3.0], wall, &self.texture, Some(Words { font: &self.font, text: &self.side, size: self.side_size }), &mut notes));
        let body = cut(body, tools);

        let (root, tip, room) = (crest + fit, crest - deep + fit, crest + fit + 0.2);
        let (zc, zr) = (zt + gap, zt + 0.1);
        let (z0, z1) = (zs + START + 0.5, zr - (room - tip));
        let shell = [
            [room, zs],
            [r - 0.4, zs],
            [r, zs + 0.4],
            [r, h - c],
            [r - c, h],
            [0.0, h],
            [0.0, h - roof.max(1.6)],
            [room, h - roof.max(1.6)],
            [room, zr],
            [tip, z1],
            [tip, z0 + room - tip],
            [room, z0],
        ];
        debug_assert!(h - roof.max(1.6) >= zc - 1e-6);
        // Wider by the gap along the axis too, so the flanks stay clear by `fit`.
        let mut tools = vec![];
        let cap = if round {
            turned(&shell)
        } else {
            let top = h - roof.max(1.6);
            tools.push(turned(&[[0.0, zs - 1.0], [room, zs - 1.0], [room, z0], [tip, z0 + room - tip], [tip, z1], [room, zr], [room, top], [0.0, top]]));
            shape.solid(&[(0.4, zs), (0.0, zs + 0.4), (0.0, h - c), (c, h)])
        };
        tools.push(groove(tip, root, 0.1 * pitch + fit * (SQRT_2 - 1.0), zs + 0.5, zr + 0.3, zs + pitch / 2.0));
        if self.grip && round {
            // Fewer and wider on a big lid, all equally deep.
            let n = (2.0 * PI * r / 8.0).round().min(36.0);
            let g = (2.0 * PI * r / n * 0.19).max(1.5);
            let q = r + g - 0.9;
            let at = (0..n as usize).map(|i| 2.0 * PI * i as f64 / n).map(|a| [q * a.cos(), q * a.sin(), 0.0]).collect();
            tools.push(Node::At { item: Box::new(cyl(0.0, 0.0, zs - 1.0, g, lid + 2.0)), at });
        } else if let Some(look) = self.lid_look.as_ref().or(self.lid_texture.then_some(&self.texture)).filter(|t| t.on()) {
            let mut said = vec![];
            if lid > 10.0 {
                tools.extend(dress(&faces, [zs + 2.5, h - 3.0], wall.max(2.0) - 0.2, look, None, &mut said));
            } else {
                notes.push(info("The lid is too low for a texture."));
            }
            // The same texture has said what there is to say on the body.
            if self.lid_look.is_some() {
                notes.extend(said.into_iter().map(|n| Note { text: n.text.replacen("The texture", "The texture on the lid", 1), ..n }));
            }
        }
        if let Some(t) = letters(&self.font, &self.text, self.text_size, 1.5 * r, 0.9 * r, &mut notes) {
            tools.push(mark("text", t.solid(0.0, 0.0, h - CUT, CUT + 1.0)));
        }
        let lift = neck + 2.0;
        let lid_part = part(
            "Lid",
            "part",
            cut(cap, tools),
            Some(OVER),
            Some(Motion { at: [0.0, 0.0, zs], axis: Axis::Z, turn: 360.0 * lift / pitch, rise: lift, span: [0.0, 1.0] }),
        );
        notes.push(info(format!("Opening is {} across. Lids fit every canister with the same shape, size, walls, thread and gap.", both(2.0 * bore))));
        if gasket > 0.0 {
            if h - roof.max(1.6) > zc + 0.05 {
                notes.push(warn("A gasket only seals under a lid of automatic height."));
            } else {
                notes.push(info(format!(
                    "Cut the gasket {} thick, {} outside and {} inside.",
                    both(gasket),
                    both(2.0 * (room - 0.3)),
                    both(2.0 * bore)
                )));
            }
        }
        let nest = shape.nest(APART).into_iter().map(|(p, turn)| Beside { at: [p[0], p[1], 0.0], turn }).collect();
        Ok((vec![part("Canister", "print", body, None, None), lid_part], notes, nest))
    }
}

// ---------------------------------------------------------------- tip-out bin

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct TipOut {
    /// A shape from shape.rs, seen from the front, so they stack on a wall.
    pub outline: String,
    pub corner: f64,
    /// Outside of the housing.
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub wall: f64,
    /// How far the bucket tips before it stops.
    pub tip: f64,
    pub cells: usize,
    /// Rails underneath that slide into the roof of the one below.
    pub join: bool,
    /// Screw holes in the back.
    pub mount: bool,
    /// Pockets for magnets in the back.
    #[serde(flatten)]
    pub glue: Glue,
    /// On the sides, and on the front when nothing is written there.
    pub texture: Texture,
    pub font: String,
    pub text: String,
    pub text_size: f64,
}

impl Default for TipOut {
    fn default() -> Self {
        TipOut {
            outline: "rect".into(),
            corner: 5.0,
            width: 125.5,
            depth: 83.5,
            height: 80.0,
            wall: 1.6,
            tip: 40.0,
            cells: 1,
            join: true,
            mount: false,
            glue: Glue::default(),
            texture: Texture::default(),
            font: "plex".into(),
            text: String::new(),
            text_size: 9.0,
        }
    }
}

const RAIL: f64 = 2.2;
/// Pivot pin, its gap, and how far the pivot is from the bucket's front and bottom.
const PIN: f64 = 4.0;
const PIN_GAP: f64 = 0.3;
const PIVOT: f64 = 7.0;
/// Lifting the bucket this far frees the pins.
const LIFT: f64 = 4.0;
const UNDER: f64 = 0.5;
const BESIDE: f64 = 0.6;
/// Air between the bucket and the ceiling as it swings.
const SWING: f64 = 0.3;
const CHEEK: f64 = 3.2;
/// The shaped plate on a bucket starts this far above the pivot. Its lower back
/// corner then passes in front of the housing as it swings.
const PLATE_LOW: f64 = 7.0;

/// The biggest upright opening in a shape seen from the front: width, floor and
/// ceiling. The seats of the pins need extra wall beside them.
fn opening(s: &Shape) -> Option<(f64, f64, f64)> {
    let (h, n) = (s.d, 60);
    let half = |z: f64, k: f64| s.half(z - h / 2.0, k);
    let mut best: Option<(f64, f64, f64)> = None;
    for i in 0..n {
        let low = 2.4 + 0.45 * h * i as f64 / n as f64;
        let pz = low + UNDER + PIVOT;
        let q = PIN + PIN_GAP;
        let seat = half(pz - q, 0.0).min(half(pz + LIFT + q, 0.0)) - CHEEK;
        for j in 0..n {
            let high = h - 2.4 - 0.45 * h * j as f64 / n as f64;
            let x = half(low, 2.0).min(half(high, 2.0)).min(seat);
            if x > 18.0 && best.is_none_or(|b| x * 2.0 * (high - low) > b.0 * (b.2 - b.1)) {
                best = Some((2.0 * x, low, high));
            }
        }
    }
    best
}

impl TipOut {
    fn build(&self) -> Result<Done, String> {
        finite(&[self.width, self.depth, self.height, self.wall, self.tip, self.corner, self.text_size])?;
        let mut notes = vec![];
        let (w, d, h) = (self.width.clamp(40.0, 400.0), self.depth.clamp(40.0, 400.0), self.height.clamp(40.0, 400.0));
        let t = self.wall.clamp(1.2, 4.0);
        let plain = self.outline == "rect";
        let (w, h) = if plain {
            (w, h)
        } else {
            let s = Shape::new(&self.outline, w, h, self.corner);
            nearest(&mut notes, &s, w, h);
            (s.w, s.d)
        };
        let shape = Shape::new(&self.outline, w, h, self.corner);
        let join = self.join && plain;
        let (across, sunk) = magnets::size(self.glue.magnet_d, self.glue.magnet_h);
        let back = self.glue.floor(2.4);
        let feet = if join { RAIL } else { 0.0 };
        let front = -d / 2.0;
        // The opening: its width, floor and ceiling.
        let (inside, low, high) = if plain {
            (w - 2.0 * CHEEK, feet + 2.4, h - if join { 4.2 } else { 2.4 })
        } else {
            opening(&shape).ok_or("This is too small for a tip-out bin. Make it bigger.")?
        };
        // The pivot. Everything about the bucket is measured from it.
        let (py, pz) = (front + PIVOT, low + UNDER + PIVOT);
        let ceiling = high - pz;
        let l = d - PIVOT - back - 0.8;
        if ceiling < LIFT + 14.0 {
            return Err(if plain { format!("A tip-out bin must be at least {} tall.", both(h + LIFT + 14.0 - ceiling)) } else { "This is too small for a tip-out bin. Make it bigger.".into() });
        }
        let top = ceiling - LIFT - 0.5;
        // The bucket stops when the slope at its back lies flat on the ceiling, or
        // on a bar under the ceiling when the bin is too tall for that.
        let asked = self.tip.clamp(10.0, 60.0);
        let tipped = |deg: f64| {
            let (s, c) = deg.to_radians().sin_cos();
            // Enough of the slope must lie behind the pivot to be caught.
            let most = (l - (14.0 + 0.05 * ceiling) * c) / s;
            let reach = (ceiling - SWING).min(most);
            let rear = (reach - l * s) / c;
            (reach, rear, s, c)
        };
        let mut deg = asked;
        while deg >= 10.0 && tipped(deg).1 < 9.0 {
            deg -= 1.0;
        }
        if deg < 10.0 {
            return Err("This is too deep for its height, so the bucket can't tip. Make it taller or less deep.".into());
        }
        if deg + 0.5 < asked {
            notes.push(info(format!("The bucket tips {deg:.0} degrees, the most for this depth and height.")));
        }
        let (reach, rear, s, c) = tipped(deg);
        let stop = reach + SWING < ceiling - 0.01;
        let sides = top.min(reach + SWING - LIFT - 0.5);
        // Seen from the right: up the front, back along the top, down to the rear.
        let mut segs = vec![Seg::Line([-PIVOT, sides])];
        if reach * c >= sides {
            segs.push(Seg::Line([(reach - sides * c) / s, sides]));
        } else {
            let from = (reach * reach - sides * sides).sqrt();
            let mid = (from.atan2(sides) + deg.to_radians()) / 2.0;
            segs.push(Seg::Line([from, sides]));
            segs.push(Seg::Arc([reach * mid.sin(), reach * mid.cos()], [reach * s, reach * c]));
        }
        let rear = rear.min(sides);
        segs.push(Seg::Line([l, rear]));
        segs.push(Seg::Line([l, -PIVOT]));
        let toe = 0.3 * PIVOT;
        segs.push(Seg::Line([-toe, -PIVOT]));
        segs.push(Seg::Line([-PIVOT, -toe]));
        let place = |l: Loop| {
            let m = |p: P2| [p[0] + py, p[1] + pz];
            Loop {
                start: m(l.start),
                segs: l
                    .segs
                    .into_iter()
                    .map(|s| match s {
                        Seg::Line(p) => Seg::Line(m(p)),
                        Seg::Arc(a, b) => Seg::Arc(m(a), m(b)),
                    })
                    .collect(),
            }
        };
        let along = |x0: f64, x1: f64, l: Loop| prism(Axis::X, x0, x1 - x0, place(l));

        let bw = inside - 2.0 * BESIDE;
        let shell = along(-bw / 2.0, bw / 2.0, Loop { start: [-PIVOT, -toe], segs });
        let cells = self.cells.clamp(1, 12);
        let each = (bw - (cells as f64 + 1.0) * t) / cells as f64;
        if each < 8.0 {
            return Err("There are too many compartments for this width.".into());
        }
        let (fy, fz) = (-PIVOT + t, -PIVOT + t);
        // The sloped toe keeps the same wall.
        let k = -(PIVOT + toe) + t * SQRT_2;
        let hollow = Loop::poly(&[[fy, top + 9.0], [fy, k - fy], [k - fz, fz], [l - t, fz], [l - t, top + 9.0]]);
        let hollows = (0..cells)
            .map(|i| {
                let x = -bw / 2.0 + t + i as f64 * (each + t);
                along(x, x + each, hollow.clone())
            })
            .collect();
        let mut all = vec![cut(shell, hollows)];
        if top > sides + 0.01 {
            all.push(along(-bw / 2.0, bw / 2.0, Loop::poly(&[[-PIVOT, sides - 1.0], [-PIVOT + t, sides - 1.0], [-PIVOT + t, top], [-PIVOT, top]])));
        }
        let lip = 8.0;
        let mut dents = vec![];
        // Room for text or texture on the front, as (across, up).
        let room: Vec<P2>;
        let mut whole = None;
        if plain {
            // A lip to pull, held up by a slope that needs no support.
            let pull = (bw - 8.0).min(60.0);
            all.push(along(
                -pull / 2.0,
                pull / 2.0,
                Loop::poly(&[[-PIVOT + 0.6, top], [-PIVOT - lip, top], [-PIVOT - lip, top - 1.6], [-PIVOT, top - 1.6 - lip], [-PIVOT + 0.6, top - 1.6 - lip]]),
            ));
            let (x, a, b) = (bw / 2.0 - 3.0, pz - toe + 1.0, pz + top - 1.6 - lip - 1.0);
            room = vec![[-x, a], [x, a], [x, b], [-x, b]];
        } else {
            // The front carries a plate in the bin's own shape. It ends far enough
            // above the pivot to swing clear, and in from the edge so the bucket
            // can still be lifted out between neighbors.
            let edge = LIFT + 0.3;
            let (from, to) = (pz + PLATE_LOW, h - edge);
            let face = shape.outline(edge).moved([0.0, h / 2.0]);
            all.push(Node::Common {
                a: Box::new(prism(Axis::Y, front, 2.0, face)),
                b: Box::new(bar(-w, front - 1.0, from, w, front + 3.0, h + 1.0)),
            });
            // A notch for a finger, which hooks behind the plate.
            let (r, down) = (13.0f64.min(shape.half(to - h / 2.0 - 0.5, edge).max(9.0)), 10.0);
            dents.push(Node::Place {
                item: Box::new(cyl(0.0, 0.0, 0.0, r, t + 3.0)),
                m: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, front - 1.0, 0.0, -1.0, 0.0, to - down + r],
            });
            let (a, b) = (from + 1.0, to - down - 1.5);
            let x = (shape.half(a - h / 2.0, edge).min(shape.half(b - h / 2.0, edge)) - 2.0).max(0.0);
            // Texture fills the plate in its own shape, but for a plain edge and the notch.
            let (rim, by) = (edge + 1.5, [w / 2.0, h / 2.0]);
            let below = Shape::new("rect", 2.0 * w, 40.0, 1.0);
            let ring = Shape::new("round", 2.0 * r + 3.0, 2.0 * r + 3.0, 0.0);
            let area = shape.hull(rim).into_iter().map(|p| [p[0] + by[0], p[1] + by[1]]).collect();
            whole = Some(Patch {
                face: Face::Flat { from: [-w / 2.0, front], to: [w / 2.0, front] },
                area: left(area, [0.0, from + 1.5], [w, from + 1.5], 0.0),
                rim: Some(shape.outline(rim).moved(by)),
                keep: vec![Keep::new(&below, [w / 2.0, from + 1.5 - 20.0]), Keep::new(&ring, [w / 2.0, to - down + r])],
                meet: None,
            });
            room = if b - a < 5.0 || x < 5.0 { vec![] } else { vec![[-x, a], [x, a], [x, b], [-x, b]] };
        }
        for side in [-1.0, 1.0] {
            // Straight past the gap, then a point at 45 degrees.
            let (x, a) = (side * (bw / 2.0 - 0.5), BESIDE + 0.5 + 0.4);
            let pin = Node::Turn {
                x: 0.0,
                y: 0.0,
                outline: Loop::poly(&[[0.0, 0.0], [PIN, 0.0], [PIN, a], [PIN - 1.6, a + 1.6], [0.0, a + 1.6]]),
            };
            // Up becomes sideways.
            all.push(Node::Place {
                item: Box::new(pin),
                m: [0.0, 0.0, side, x, 0.0, 1.0, 0.0, py, -side, 0.0, 0.0, pz],
            });
        }
        let ahead = Face::Flat { from: [-w / 2.0, front], to: [w / 2.0, front] };
        let mut patches = vec![];
        if let [a, _, b, _] = room[..] {
            let text = letters(&self.font, &self.text, self.text_size, b[0] - a[0], b[1] - a[1], &mut notes);
            let mid = [w / 2.0, (a[1] + b[1]) / 2.0];
            let mut patch = Some(whole.unwrap_or_else(|| Patch::new(ahead, room.iter().map(|p| [p[0] + w / 2.0, p[1]]).collect())));
            if let Some(l) = text {
                patch = patch.and_then(|p| p.around(mid, [l.width, l.tall]));
                // Raised where the lip keeps the front off the bed, and cut in where the bucket prints on its face.
                if plain {
                    all.push(mark("text", Node::Place { item: Box::new(l.solid(0.0, 0.0, -0.3, 0.9)), m: ahead.frame(mid[0], mid[1]) }));
                } else {
                    dents.extend(ahead.engrave(&l, mid[0], mid[1], CUT.min(t - 0.7)));
                }
            }
            patches.extend(patch);
        } else if !self.text.trim().is_empty() {
            notes.push(warn("The front is too small for text."));
        }
        // Both walls it lies on are at least this thick.
        dents.extend(if patches.is_empty() { vec![] } else { self.texture.cut(&patches, t.min(2.0), &mut notes) });
        let bucket = cut(fuse(all), dents);

        // The housing. The bucket has already said what there is to say about the texture.
        let mut spare = vec![];
        let e = 1.0;
        let (x, z0) = (w / 2.0, feet);
        let outer = prism(
            Axis::Y,
            front,
            d,
            if !plain { shape.outline(0.0).moved([0.0, h / 2.0]) } else { Loop::poly(&[[-x + e, z0], [x - e, z0], [x, z0 + e], [x, h - e], [x - e, h], [-x + e, h], [-x, h - e], [-x, z0 + e]]) },
        );
        let (f, b, lo) = (-PIVOT - 1.0, d - PIVOT - back, -PIVOT - UNDER);
        let mut hole = vec![[f, lo], [b, lo], [b, ceiling]];
        if stop {
            let z = reach + SWING;
            hole.extend([[10.0, ceiling], [10.0, z], [6.0, z], [6.0, ceiling]]);
        }
        hole.push([f, ceiling]);
        let mut tools = vec![along(-inside / 2.0, inside / 2.0, Loop::poly(&hole))];
        // Pins come in at the front, over a step, and drop into a round seat.
        let q = PIN + PIN_GAP;
        let seat = Loop {
            start: [f, LIFT - q],
            segs: vec![
                Seg::Line([-q, LIFT - q]),
                Seg::Line([-q, 0.0]),
                Seg::Arc([0.0, -q], [q, 0.0]),
                Seg::Line([q, LIFT + q]),
                Seg::Line([f, LIFT + q]),
            ],
        };
        let slot = 2.3;
        tools.push(along(-inside / 2.0 - slot, -inside / 2.0 + 1.0, seat.clone()));
        tools.push(along(inside / 2.0 - 1.0, inside / 2.0 + slot, seat));
        if !plain {
            // Set back where the plate goes.
            tools.push(bar(-w, front - 1.0, pz + PLATE_LOW - 2.7, w, front + 2.4, h + 1.0));
        } else if self.texture.on() {
            // Behind the seats of the pins, where the sides are at full thickness.
            let (a, b) = (front + PIVOT + PIN + PIN_GAP + 2.0, d / 2.0);
            let sides = [Face::Flat { from: [w / 2.0, a], to: [w / 2.0, b] }, Face::Flat { from: [-w / 2.0, b], to: [-w / 2.0, a] }];
            tools.extend(self.texture.cut(&sides.map(|f| Patch::whole(f, 2.0, z0 + 3.0, h - 3.0)), CHEEK, if patches.is_empty() { &mut notes } else { &mut spare }));
        }
        let mut rails = vec![];
        if join {
            let g = 0.25;
            for x in [-w / 4.0, w / 4.0] {
                rails.push(prism(Axis::Y, front, d, Loop::poly(&[[x - 6.0, 0.0], [x + 6.0, 0.0], [x + 4.0, RAIL], [x + 4.0, RAIL + 1.0], [x - 4.0, RAIL + 1.0], [x - 4.0, RAIL]])));
                let (a, b, z) = (4.0 + g, 6.0 + g * 1.4, h - RAIL - 0.2);
                tools.push(prism(Axis::Y, front - 1.0, d + 2.0, Loop::poly(&[[x - b, z], [x + b, z], [x + a, h], [x + a, h + 1.0], [x - a, h + 1.0], [x - a, h]])));
            }
            notes.push(info(format!("Slide one onto another from the front. Each adds {} to the height.", both(h - RAIL))));
        }
        let mut keep = vec![];
        if self.mount {
            let z = pz + ceiling - 9.0;
            let x = (w / 4.0).min(inside / 2.0 - 7.0).max(0.0);
            for x in if x > 6.0 { vec![-x, x] } else { vec![0.0] } {
                keep.push([x, z, 4.6]);
                // Up becomes backward. The head sits flush.
                let hole = Node::Turn {
                    x: 0.0,
                    y: 0.0,
                    outline: Loop::poly(&[[0.0, -0.5], [4.6, -0.5], [4.6, 0.0], [2.25, 2.0], [2.25, back + 1.0], [0.0, back + 1.0]]),
                };
                tools.push(Node::Place { item: Box::new(hole), m: [1.0, 0.0, 0.0, x, 0.0, 0.0, 1.0, d / 2.0 - back, 0.0, -1.0, 0.0, z] });
            }
            notes.push(info("Holes in the back take countersunk 4 mm (#8) screws."));
        }
        if self.glue.magnets {
            // Clear of the sides' texture, and of the grooves in the roof.
            let inside = |p: P2, r: f64| magnets::clear_of(&keep, p, r) && (plain || within(&shape, [p[0], p[1] - h / 2.0], r + 4.0));
            let at = magnets::spread([-w / 2.0, feet, w / 2.0, if join { h - RAIL - 0.4 } else { h }], across / 2.0, 4.0, 100.0, &inside);
            if at.is_empty() {
                notes.push(warn("There is no room in the back for magnets this wide."));
            } else {
                tools.extend(magnets::behind(&at, across, sunk, d / 2.0));
                notes.push(info(format!("Glue magnets into the pockets in the back, {} wide and {} deep.", both(across), both(sunk))));
            }
        }
        // Rails join a body whose roof is already cut.
        let housing = if rails.is_empty() { cut(outer, tools) } else { rails.insert(0, cut(outer, tools)); fuse(rails) };
        notes.push(info(format!("To take the bucket out, close it, lift it {} and pull.", both(LIFT))));
        let nest = if plain {
            [[w + APART, 0.0], [0.0, if join { h - RAIL } else { h + APART }]].iter().flat_map(|p| [[p[0], 0.0, p[1]], [-p[0], 0.0, -p[1]]]).map(|at| Beside { at, turn: false }).collect()
        } else {
            shape.nest(APART).into_iter().map(|(p, turn)| Beside { at: [p[0], 0.0, p[1]], turn }).collect()
        };
        Ok((
            vec![
                part("Housing", "print", housing, Some(BACK), None),
                part("Bucket", "part", bucket, (!plain).then_some(FACE), Some(Motion { at: [0.0, py, pz], axis: Axis::X, turn: deg, rise: 0.0, span: [0.0, 1.0] })),
            ],
            notes,
            nest,
        ))
    }
}

// ---------------------------------------------------------------- hinged case

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Case {
    /// A shape from shape.rs, seen from above.
    pub outline: String,
    /// Inside, closed.
    pub width: f64,
    pub depth: f64,
    /// Inside heights of the base and the lid.
    pub base: f64,
    pub lid: f64,
    pub wall: f64,
    pub floor: f64,
    pub corner: f64,
    pub cols: usize,
    pub rows: usize,
    /// Length of the M3 screws in the hinges and latches.
    pub screw: f64,
    /// How hard the latch snaps, as the height of its step.
    pub snap: f64,
    #[serde(flatten)]
    pub glue: Glue,
    pub texture: Texture,
    /// A texture of its own for the lid, or none to go on with the same one.
    pub lid_look: Option<Texture>,
    pub font: String,
    pub text: String,
    pub text_size: f64,
    /// Text on the front of the base.
    pub side: String,
    pub side_size: f64,
}

impl Default for Case {
    fn default() -> Self {
        Case {
            outline: "rect".into(),
            width: 160.0,
            depth: 100.0,
            base: 35.0,
            lid: 15.0,
            wall: 3.0,
            floor: 2.0,
            corner: 8.0,
            cols: 1,
            rows: 1,
            screw: 30.0,
            snap: 0.3,
            glue: Glue::default(),
            texture: Texture::default(),
            lid_look: None,
            font: "plex".into(),
            text: String::new(),
            text_size: 12.0,
            side: String::new(),
            side_size: 9.0,
        }
    }
}

/// From the wall to the middle of a screw, and the round around the screw.
const OUT: f64 = 5.0;
const EYE: f64 = 4.6;
/// The latch turns this far below the split, and holds this far above it.
const LOW: f64 = 9.0;
const HOLD: f64 = 5.0;
/// Between parts on one screw.
const PLAY: f64 = 0.35;
/// The flat side of a hinge eye stops this short of the split. Level with the
/// rim, the two now and then fail to join.
const SHY: f64 = 0.02;
/// The step around the rim.
const STEP: f64 = 2.0;

/// How far a curved wall may fall away behind a hinge or latch.
const SAG: f64 = 4.0;

/// Plain edge between a bevel and the texture.
const EDGE: f64 = 0.8;

/// The widest stretch of the flat front that is clear of these limits across.
fn beside(front: P2, clear: &[P2]) -> Option<P2> {
    let mut stops = clear.to_vec();
    stops.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (mut from, mut best) = (front[0], [0.0; 2]);
    for c in stops.iter().chain([&[front[1]; 2]]) {
        if c[0].min(front[1]) - from > best[1] - best[0] {
            best = [from, c[0].min(front[1])];
        }
        from = c[1].max(from);
    }
    (best[1] - best[0] > 8.0).then_some(best)
}

impl Case {
    fn build(&self) -> Result<Done, String> {
        finite(&[self.width, self.depth, self.base, self.lid, self.wall, self.floor, self.corner, self.screw, self.snap, self.text_size, self.side_size])?;
        let mut notes = vec![];
        let (t, roof) = (self.wall.clamp(2.4, 6.0), self.floor.clamp(1.2, 6.0));
        let floor = self.glue.floor(roof);
        let screw = self.screw.clamp(20.0, 40.0);
        // Head and nut sit in the ends, and the screw stops inside the nut.
        let long = screw + 3.4;
        let (iw, id) = (self.width.clamp(30.0, 400.0), self.depth.clamp(30.0, 400.0));
        let (w, d) = (iw + 2.0 * t, id + 2.0 * t);
        let plain = self.outline == "rect";
        let (shape, w, d) = if plain {
            (Shape::new("rect", w, d, 1.0), w, d)
        } else {
            let s = Shape::new(&self.outline, w, d, self.corner.max(t + 0.5));
            nearest(&mut notes, &Shape { w: s.w - 2.0 * t, d: s.d - 2.0 * t, ..s.clone() }, iw, id);
            let (w, d) = (s.w, s.d);
            (s, w, d)
        };
        let (iw, id) = (w - 2.0 * t, d - 2.0 * t);
        if w < long + 4.0 {
            return Err(format!("With {screw:.0} mm screws the inside must be at least {} wide.", both(long + 4.0 - 2.0 * t)));
        }
        let (base, lid) = (self.base.clamp(5.0, 300.0).max(22.0 - floor), self.lid.clamp(1.0, 300.0).max(12.5 - roof));
        if base > self.base + 0.01 {
            notes.push(info(format!("The base is {} deep inside, the least that holds the latch.", both(base))));
        }
        if lid > self.lid + 0.01 {
            notes.push(info(format!("The lid is {} deep inside, the least that holds the hinge.", both(lid))));
        }
        let r = self.corner.clamp(t + 0.5, 40.0).min((w - long) / 2.0).min(d / 2.0 - 1.0).max(1.0);
        let shape = if plain { Shape { r, ..shape } } else { shape };
        let (split, h) = (floor + base, floor + base + lid + roof);
        let e = 1.0_f64.min(r - 0.1);
        let snap = self.snap.clamp(0.0, 0.8);

        // Where hinges and latches go.
        // On a curve they stand where the wall has fallen away the least.
        let wide = shape.chord(true, SAG).min(shape.chord(false, SAG));
        if !plain && wide < long / 2.0 {
            return Err("The front and back are too narrow for the hinge. Make the case wider, or pick another shape.".into());
        }
        let at: Vec<f64> = if !plain {
            let x = wide - long / 2.0 - 1.0;
            if x > long / 2.0 + 10.0 { vec![-x, x] } else { vec![0.0] }
        } else {
            // Two only where they stand clear of each other and of the corners.
            let x = w / 2.0 - r - long / 2.0 - 4.0;
            if w > 2.0 * long + 40.0 && x > long / 2.0 + 4.0 { vec![-x, x] } else { vec![0.0] }
        };
        // Eyes and ledges reach back to the wall wherever it is. The hollow trims them inside.
        let into = if plain { 1.0 } else { SAG + 1.5 };
        let ear = (long * 0.28 * 10.0).round() / 10.0;
        let (x0, x1) = (-long / 2.0, long / 2.0);
        let ears = [[x0, x0 + ear], [x1 - ear, x1]];
        let mid = [x0 + ear + PLAY, x1 - ear - PLAY];

        // An eye on a wall. u is out from the wall and v is up from the screw.
        // `top` is where its flat side is, and the other side slopes for printing.
        let eye = |x: [f64; 2], back: bool, z: f64, top: f64, up: bool| {
            let (s, k) = (if up { -1.0 } else { 1.0 }, EYE * SQRT_2 / 2.0);
            let m = |u: f64, v: f64| [if back { d / 2.0 + u } else { -d / 2.0 - u }, z + s * v];
            let web = Loop::poly(&[m(-into, top), m(OUT, top), m(OUT + k, -k), m(0.0, -k - (OUT + k)), m(-into, -k - (OUT + k))]);
            let c = m(OUT, 0.0);
            let round = Loop { start: [c[0] - EYE, c[1]], segs: vec![Seg::Arc([c[0], c[1] - EYE], [c[0] + EYE, c[1]]), Seg::Arc([c[0], c[1] + EYE], [c[0] - EYE, c[1]])] };
            [prism(Axis::X, x[0], x[1] - x[0], web), prism(Axis::X, x[0], x[1] - x[0], round)]
        };
        let sideways = |x: f64, y: f64, z: f64, r: f64, long: f64| Node::Place {
            item: Box::new(cyl(0.0, 0.0, 0.0, r, long)),
            m: [0.0, 0.0, 1.0, x, 0.0, 1.0, 0.0, y, -1.0, 0.0, 0.0, z],
        };
        let shaft = |x: f64, y: f64, z: f64| {
            // Screw head at the left, nut at the right.
            let a = 5.9 / 3.0_f64.sqrt();
            let hex: Vec<P2> = (0..6).map(|i| (i as f64 * PI / 3.0).sin_cos()).map(|(s, c)| [y + a * c, z + a * s]).collect();
            [
                sideways(x + x0 - 1.0, y, z, 1.7, long + 2.0),
                sideways(x + x0 - 1.0, y, z, 3.1, 4.2),
                prism(Axis::X, x + x1 - 3.0, 4.0, Loop::poly(&hex)),
            ]
        };
        let shifted = |x: [f64; 2], by: f64| [x[0] + by, x[1] + by];
        let (hinge, latch) = ([d / 2.0 + OUT, split], [-d / 2.0 - OUT, split - LOW]);

        // Base: rounded box, the step around its rim, eyes, then holes.
        let half = t / 2.0;
        let mut body = vec![
            shape.solid(&[(e, 0.0), (0.0, e), (0.0, split)]),
            shape.solid(&[(t - half + 0.15, split - 1.0), (t - half + 0.15, split + STEP)]),
        ];
        let mut tools = vec![];
        for &x in &at {
            for q in ears {
                body.extend(eye(shifted(q, x), true, hinge[1], -SHY, false));
                body.extend(eye(shifted(q, x), false, latch[1], EYE, false));
            }
            tools.extend(shaft(x, hinge[0], hinge[1]));
            tools.extend(shaft(x, latch[0], latch[1]));
        }
        let (cols, rows) = (self.cols.clamp(1, 12), self.rows.clamp(1, 12));
        let inner = 1.6;
        let (cw, cd) = ((iw - (cols as f64 - 1.0) * inner) / cols as f64, (id - (rows as f64 - 1.0) * inner) / rows as f64);
        if cw.min(cd) < 8.0 {
            return Err("There are too many compartments for this size.".into());
        }
        let deep = base + STEP + 1.0;
        let hollow = shape.solid(&[(t, floor), (t, floor + deep)]);
        let mut walls = vec![];
        for i in 1..cols {
            let x = -iw / 2.0 + i as f64 * (cw + inner) - inner / 2.0;
            walls.push(bar(x - inner / 2.0, -id / 2.0 - 0.5, floor - 0.5, x + inner / 2.0, id / 2.0 + 0.5, split - 0.3));
        }
        for i in 1..rows {
            let y = -id / 2.0 + i as f64 * (cd + inner) - inner / 2.0;
            walls.push(bar(-iw / 2.0 - 0.5, y - inner / 2.0, floor - 0.5, iw / 2.0 + 0.5, y + inner / 2.0, split - 0.3));
        }
        tools.insert(0, hollow);
        tools.extend(self.glue.under(w, d, t + 0.6, &|p, r| plain || within(&shape, p, r + t + 0.6), &mut notes));
        // Hinges and latches keep a plain wall around them, and the texture runs
        // on above and below. The webs under the eyes reach furthest down.
        let path = Path::new(&shape);
        let clear: Vec<P2> = at.iter().map(|x| [x + x0 - 2.0, x + x1 + 2.0]).collect();
        let sides = [e + EDGE, h - e - EDGE];
        let web = OUT + EYE * SQRT_2 + 1.5;
        let mut keep: Vec<[P2; 2]> = vec![];
        for c in &clear {
            for (sign, lo, hi) in [(-1.0, latch[1] - web, split + HOLD + 1.0_f64.max(0.3 + snap) + 1.5), (1.0, split - web, split + web)] {
                // Not worth a strip that is only a few pieces high.
                let lo = if lo - sides[0] < 6.0 { sides[0] - 4.0 } else { lo };
                let hi = if sides[1] - hi < 6.0 { sides[1] + 4.0 } else { hi };
                let by = path.runs(|p| p[1] * sign > (d / 2.0 - SAG - 4.0).max(0.0) && p[0] > c[0] && p[0] < c[1]);
                keep.extend(by.into_iter().map(|u| [u, [lo, hi]]));
            }
        }
        if !self.side.trim().is_empty() {
            // The widest place in front, between or beside the latches.
            let z = [e + 1.5, split - 2.5];
            let front = path.flats(1.0).into_iter().map(|f| f.map(|u| path.at(u).0)).find(|f| f[1][0] > f[0][0] && (f[0][1] + d / 2.0).abs() < 0.01 && (f[1][1] + d / 2.0).abs() < 0.01);
            match front.and_then(|f| beside([f[0][0], f[1][0]], &clear)) {
                Some([a, b]) => {
                    if let Some(l) = letters(&self.font, &self.side, self.side_size, b - a - 4.0, z[1] - z[0], &mut notes) {
                        let (x, y) = ((a + b) / 2.0, (z[0] + z[1]) / 2.0);
                        tools.extend(Face::Flat { from: [a, -d / 2.0], to: [b, -d / 2.0] }.engrave(&l, x - a, y, CUT));
                        // Plain around the letters, and on to a latch or edge that is close.
                        let (wide, tall) = (l.width / 2.0 + 2.5, l.tall / 2.0 + 2.5);
                        let near = |v: f64, end: f64, on: f64| if (v - end).abs() < 6.0 { on } else { v };
                        let x = [near(x - wide, a, a - 0.5), near(x + wide, b, b + 0.5)].map(|x| path.find([x, -d / 2.0]));
                        keep.push([x, [near(y - tall, sides[0], sides[0] - 4.0), near(y + tall, split, split)]]);
                    }
                }
                None => notes.push(warn("There is no room beside the latch for text on the front.")),
            }
        }
        // The top, with a plain plate around its text.
        let (tw, th) = if plain { (w - 2.0 * r.max(6.0), 0.6 * d) } else { (2.0 * (shape.half(-0.15 * d, 0.0).min(shape.half(0.15 * d, 0.0)) - 6.0), 0.3 * d) };
        let title = letters(&self.font, &self.text, self.text_size, tw, th, &mut notes);
        let over = Patch { rim: Some(shape.outline(e + EDGE)), ..Patch::new(Face::Flat { from: [0.0; 2], to: [1.0, 0.0] }, shape.hull(e + EDGE)) };
        let over = match &title {
            Some(l) => over.around([0.0; 2], [l.width, l.tall]),
            None => Some(over),
        };
        // The step around the rim leaves the lid only this thick there.
        let thin = (half - 0.1).min(roof);
        let looks = [&self.texture, self.lid_look.as_ref().unwrap_or(&self.texture)];
        let [round, above] = wrap(looks, &Wrap { path: &path, shape: &shape, z: sides, split, keep }, over, h, [t, thin], &mut notes);
        tools.extend(round);
        let mut whole = vec![cut(fuse(body), tools)];
        if plain || walls.is_empty() {
            whole.extend(walls);
        } else {
            // Kept inside the shape, just into its wall.
            whole.push(Node::Common { a: Box::new(shape.solid(&[(t - 0.5, floor - 1.0), (t - 0.5, split)])), b: Box::new(fuse(walls)) });
        }
        let base_node = fuse(whole);

        // Lid, with the matching step cut out of it.
        let mut cap = vec![shape.solid(&[(0.0, split), (0.0, h - e), (e, h)])];
        let catch = split + HOLD;
        let raised = 0.3 + snap;
        let mut tools = vec![
            shape.solid(&[(t, split - 1.0), (t, split + lid)]),
            shape.solid(&[(t - half - 0.1, split - 1.0), (t - half - 0.1, split + STEP + 0.3)]),
        ];
        let front = |u: f64| -d / 2.0 - u;
        for &x in &at {
            cap.extend(eye(shifted(mid, x), true, hinge[1], -SHY, true));
            // The catch: a ledge with a small step at its edge.
            let l = Loop::poly(&[
                [front(-into), catch - 4.0],
                [front(2.2), catch - 4.0],
                [front(3.4), catch - 2.8],
                [front(3.4), catch + raised],
                [front(2.6), catch + raised],
                [front(2.6), catch],
                [front(1.0), catch],
                [front(0.0), catch + 1.0],
                [front(-into), catch + 1.0],
            ]);
            cap.push(prism(Axis::X, x + mid[0], mid[1] - mid[0], l));
            tools.extend(shaft(x, hinge[0], hinge[1]).into_iter().take(1));
        }
        tools.extend(above);
        if let Some(l) = title {
            tools.push(mark("text", l.solid(0.0, 0.0, h - CUT, CUT + 1.0)));
        }
        let lid_node = cut(fuse(cap), tools);

        // Latch: an eye, a bowed arm that gives a little, and a hook with a finger tab.
        let z = LOW + HOLD;
        let over = z + raised + 0.25;
        let p = |u: f64, v: f64| [-d / 2.0 - u, latch[1] + v];
        let arm = Loop::poly(&[
            p(5.0, -1.0),
            p(9.0, 0.0),
            p(10.6, 5.0),
            p(10.6, 9.5),
            p(8.3, over - 0.6),
            p(10.8, over + 2.0),
            p(9.6, over + 3.6),
            p(6.4, over + 2.4),
            p(1.2, over + 2.4),
            p(1.2, z + 0.15),
            p(2.3, z + 0.15),
            p(2.35, over),
            p(5.2, over),
            p(8.4, 9.0),
            p(8.4, 5.5),
            p(6.5, 2.0),
        ]);
        let ring = Loop {
            start: [latch[0] - 4.2, latch[1]],
            segs: vec![Seg::Arc([latch[0], latch[1] - 4.2], [latch[0] + 4.2, latch[1]]), Seg::Arc([latch[0], latch[1] + 4.2], [latch[0] - 4.2, latch[1]])],
        };
        let (n, b) = (at.len(), at[0]);
        let latch_node = cut(
            fuse(vec![prism(Axis::X, b + mid[0], mid[1] - mid[0], arm), prism(Axis::X, b + mid[0], mid[1] - mid[0], ring)]),
            vec![sideways(b + x0, latch[0], latch[1], 1.7, long)],
        );
        let mut one = part(
            "Latch",
            "part",
            latch_node,
            Some(SIDE),
            Some(Motion { at: [0.0, latch[0], latch[1]], axis: Axis::X, turn: 100.0, rise: 0.0, span: [0.0, 0.35] }),
        );
        one.count = n;
        one.copies = at[1..].iter().map(|x| [x - b, 0.0, 0.0]).collect();
        // Hinges and latches stand out, so nothing goes straight in front or behind.
        // They also have to clear the ones to the side, or those only go in a row.
        let reach = at.iter().fold(0.0, |m: f64, x| m.max(x.abs())) + long / 2.0 + 0.5;
        let clear = |p: P2| p[1].abs() < 1.0 || (0..=12).map(|i| d / 2.0 + i as f64).all(|y| p[0].abs() - shape.half(y - p[1].abs(), 0.0).max(0.0) > reach);
        let mut next: Vec<_> = shape.nest(APART).into_iter().filter(|(p, _)| p[0].abs() > 1.0 && (!plain || p[1].abs() < 1.0)).collect();
        if !next.iter().all(|n| clear(n.0)) {
            next = vec![([w + APART, 0.0], false), ([-w - APART, 0.0], false)];
        }
        let nest = next.into_iter().map(|(p, turn)| Beside { at: [p[0], p[1], 0.0], turn }).collect();
        notes.push(info(format!(
            "Needs {} M3 × {screw:.0} screws and {} M3 nuts. Tighten them only until the hinges and latches still turn.",
            2 * n,
            2 * n
        )));
        Ok((
            vec![
                part("Base", "print", base_node, None, None),
                part(
                    "Lid",
                    "part",
                    lid_node,
                    Some(OVER),
                    Some(Motion { at: [0.0, hinge[0], hinge[1]], axis: Axis::X, turn: -110.0, rise: 0.0, span: [0.35, 1.0] }),
                ),
                one,
            ],
            notes,
            nest,
        ))
    }
}

// ---------------------------------------------------------------- drawer unit

/// Drawers in a housing the size of a bin. A bin or tray stacks on top.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Chest {
    /// Size in cells.
    pub nx: f64,
    pub ny: f64,
    pub drawers: usize,
    /// Height of one drawer.
    pub tall: f64,
    pub wall: f64,
    /// Compartments in each drawer.
    pub cols: usize,
    pub rows: usize,
    /// Feet for a baseplate.
    pub feet: bool,
    /// Magnets in the feet, or in the bottom without them.
    #[serde(flatten)]
    pub glue: Glue,
    /// A lip on top that holds a bin.
    pub lip: bool,
    /// On the sides and back.
    pub texture: Texture,
    pub font: String,
    /// What is written on each drawer, from the top.
    pub labels: Vec<String>,
    pub text_size: f64,
    #[serde(flatten)]
    pub hang: Hang,
}

impl Default for Chest {
    fn default() -> Self {
        Chest {
            nx: 3.0,
            ny: 3.0,
            drawers: 2,
            tall: 28.0,
            wall: 2.0,
            cols: 2,
            rows: 1,
            feet: true,
            glue: Glue::default(),
            lip: true,
            texture: Texture::default(),
            font: "plex".into(),
            labels: vec![],
            text_size: 8.0,
            hang: Hang::default(),
        }
    }
}

/// How far the pulls stand out, and their height.
const PULL: P2 = [10.0, 7.0];

impl Chest {
    fn build(&self) -> Result<Done, String> {
        finite(&[self.nx, self.ny, self.tall, self.wall, self.text_size])?;
        let mut notes = vec![];
        let feet = self.feet && !self.hang.on();
        let base = Base { kind: if feet { "grid" } else { "flat" }.into(), magnets: self.glue.magnets, magnet_d: self.glue.magnet_d, magnet_h: self.glue.magnet_h, ..Base::default() };
        let glue = Glue { magnets: self.glue.magnets && !feet && !self.hang.on(), ..self.glue.clone() };
        let cells = |v: f64| v.round().clamp(1.0, 9.0);
        let (nx, ny) = (cells(self.nx), cells(self.ny));
        let (w, d) = (nx * base.pitch - base.clearance, ny * base.pitch - base.clearance);
        let n = self.drawers.clamp(1, 10);
        let (tall, t) = (self.tall.clamp(12.0, 150.0), self.wall.clamp(1.6, 5.0));
        // Shelf between drawers, air over each one and beside it.
        let (shelf, over, beside) = (2.0, 0.6, 0.4);
        let step = tall + over + shelf;
        let (z0, front) = (base.z0(), -d / 2.0);
        let low = glue.floor(shelf);
        let h = z0 + low + n as f64 * step;
        let (rim, r) = if self.lip { (LIP, R_OUT) } else { (0.0, R_OUT) };
        if h + rim > 500.0 {
            return Err("The drawer unit is over 500 mm (19.685 in) tall. Use fewer or lower drawers.".into());
        }
        let iw = w - 2.0 * t;
        let (mut solids, mut cuts) = base.build(nx, ny, &mut notes);
        solids.push(slab(0.0, 0.0, w, d, r, z0, h + rim - z0));
        cuts.extend(glue.under(w, d, t + 0.6, &|_, _| true, &mut notes));
        if self.lip {
            cuts.push(lip_cut(w, d, h));
        }
        let floor = |k: usize| z0 + low + (n - 1 - k) as f64 * step;
        cuts.extend((0..n).map(|k| bar(-iw / 2.0, front - 1.0, floor(k), iw / 2.0, d / 2.0 - t, floor(k) + tall + over)));
        let faces: Vec<Face> = Shape::new("rect", w, d, r).faces().into_iter().filter(|f| f.looks()[1] > -0.5 && !(self.hang.on() && f.looks()[1] > 0.5)).collect();
        cuts.extend(dress(&faces, [z0 + 2.0, h - 2.0], t, &self.texture, None, &mut notes));
        let mut parts = vec![part("Housing", "print", cut(fuse(solids), cuts), None, None)];

        let (dw, dl) = (iw - 2.0 * beside, d - t - 0.5);
        let (side, face, under) = (1.6, 2.4, 1.2);
        let (across, deep) = (dw - 2.0 * side, dl - face - side);
        let (cols, rows) = (self.cols.clamp(1, 12), self.rows.clamp(1, 12));
        let cell = |all: f64, n: usize| (all - 1.2 * (n - 1) as f64) / n as f64;
        let (cw, cd) = (cell(across, cols), cell(deep, rows));
        if cw < 8.0 || cd < 8.0 {
            return Err("Compartments are under 8 mm (0.315 in) wide. Use fewer.".into());
        }
        let pull = (dw * 0.45).clamp(20.0f64.min(dw), 80.0);
        for k in 0..n {
            let z = floor(k);
            let mut all = vec![slab(0.0, front + dl / 2.0, dw, dl, 1.0, z, tall)];
            let handle = prism(
                Axis::X,
                -pull / 2.0,
                pull,
                Loop::poly(&[
                    [front + 0.5, z],
                    [front - PULL[0], z],
                    [front - PULL[0], z + PULL[1]],
                    [front - PULL[0] + 2.0, z + PULL[1]],
                    [front - PULL[0] + 2.0, z + 2.0],
                    [front + 0.5, z + 2.0],
                ]),
            );
            all.push(mark("pull", handle));
            let mut dents = vec![];
            for i in 0..cols {
                for j in 0..rows {
                    dents.push(Node::Pocket {
                        x: -across / 2.0 + cw / 2.0 + i as f64 * (cw + 1.2),
                        y: front + face + cd / 2.0 + j as f64 * (cd + 1.2),
                        z: z + under,
                        w: cw,
                        d: cd,
                        h: tall,
                        r: 2.5,
                        rb: 1.5,
                    });
                }
            }
            let name = self.labels.get(k).map(|s| s.trim()).filter(|s| !s.is_empty());
            if let Some(s) = name {
                // Above the pull, where it can be read.
                let (lo, hi) = (z + PULL[1] + 1.0, z + tall - 1.5);
                if let Some(l) = letters(&self.font, s, self.text_size, dw - 8.0, hi - lo, &mut notes) {
                    let f = Face::Flat { from: [-dw / 2.0, front], to: [dw / 2.0, front] };
                    dents.extend(f.engrave(&l, dw / 2.0, (lo + hi) / 2.0, CUT));
                }
            }
            let motion = Motion { at: [0.0; 3], axis: Axis::Y, turn: 0.0, rise: -dl * 0.8, span: [k as f64 / n as f64, (k + 1) as f64 / n as f64] };
            parts.push(part(&name.map_or(format!("Drawer {}", k + 1), |s| format!("Drawer {}, {s}", k + 1)), "print", cut(fuse(all), dents), None, Some(motion)));
        }
        if self.lip {
            notes.push(info(format!("Holds a {nx} × {ny} Gridfinity bin on top.")));
        }
        if iw > 60.0 {
            notes.push(info(format!(
                "The housing bridges {} over each drawer. {}",
                both(iw),
                if feet { "Turn on support inside it if your printer sags, or turn off the feet and print it on its back." } else { "It exports lying on its back, which avoids that." }
            )));
        }
        if !feet {
            parts[0].bed = Some(BACK);
        }
        if self.hang.on() {
            let body = wall::Body { backs: 1, top: h + rim, lap: 0.8, under: 6.0, clear: true };
            self.hang.fit(&mut parts, &mut [], &body, 0.0, &mut notes)?;
        }
        notes.push(info(format!("The pulls stand out {} in front.", both(PULL[0]))));
        Ok((parts, notes, vec![]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(b: &Boxed) -> Made {
        b.build().unwrap()
    }

    #[test]
    fn a_canister_is_the_size_it_was_asked_to_be() {
        let b = Boxed { canister: Canister { across: 100.0, height: 60.0, ..Canister::default() }, ..Boxed::default() };
        let s = all(&b).size;
        assert!((s[0] - 100.0).abs() < 1e-6 && (s[2] - 60.0).abs() < 1e-6, "{s:?}");
        assert!(Boxed { canister: Canister { height: 20.0, ..Canister::default() }, ..Boxed::default() }.build().is_err());
    }

    #[test]
    fn a_deep_low_bucket_tips_less_and_says_so() {
        let tip = |depth: f64, height: f64| {
            let m = all(&Boxed { shape: "tipout".into(), tipout: TipOut { depth, height, tip: 45.0, ..TipOut::default() }, ..Boxed::default() });
            (m.parts[1].motion.as_ref().unwrap().turn, m.notes.iter().any(|n| n.text.contains("the most for")))
        };
        assert_eq!(tip(80.0, 100.0), (45.0, false));
        let (deg, said) = tip(160.0, 80.0);
        assert!(deg < 30.0 && said, "{deg}");
    }

    #[test]
    fn a_wide_case_gets_two_of_each_and_a_narrow_one_is_refused() {
        let case = |width: f64| Boxed { shape: "case".into(), case: Case { width, ..Case::default() }, ..Boxed::default() };
        assert_eq!(all(&case(160.0)).parts[2].count, 2);
        assert_eq!(all(&case(60.0)).parts[2].count, 1);
        assert!(case(30.0).build().is_err());
    }

    #[test]
    fn a_drawer_unit_is_whole_cells_and_has_its_drawers() {
        let c = Chest { drawers: 3, ..Chest::default() };
        let m = all(&Boxed { shape: "chest".into(), chest: c, ..Boxed::default() });
        assert_eq!(m.parts.len(), 4);
        assert!((m.size[0] - 125.5).abs() < 0.01 && (m.size[1] - 125.5 - PULL[0]).abs() < 0.01);
    }
}
