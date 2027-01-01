//! Hanging on a wall: a plate on the back with screw holes, or with slots for
//! hooks that go on a French cleat, a pegboard, a SKÅDIS board or an openGrid
//! wall, or pockets for magnets.
//!
//! The openGrid board is a design by David D, under CC BY 4.0. The snap here is
//! our own, made to the published sizes of its openings.
//!
//! The hooks are parts of their own. They print on their sides, so no layer
//! runs across the bend that carries the load, and the holder needs no
//! supports. It slides down onto them, and its weight rests on their tops.

use crate::bounds;
use crate::magnets;
use crate::recipe::*;
use crate::units::{INCH, both, trim};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Hang {
    /// "none", "screws", "cleat", "peg", "skadis", "opengrid" or "magnets"
    pub hang: String,
    /// Thickness of the boards a cleat wall is made of.
    pub cleat_t: f64,
    /// Thickness of a pegboard, and the width of its holes.
    pub board_t: f64,
    pub peg_d: f64,
    /// Thickness of a board with SKÅDIS slots.
    pub slot_t: f64,
    /// Pockets for magnets in the back.
    pub steel_d: f64,
    pub steel_h: f64,
}

impl Default for Hang {
    fn default() -> Self {
        Hang {
            hang: "none".into(),
            cleat_t: 19.0,
            board_t: 4.8,
            peg_d: 6.35,
            slot_t: 5.0,
            steel_d: 10.5,
            steel_h: 3.4,
        }
    }
}

/// What the hooks are called. They don't count as part of a holder's size.
pub const HOOK: &str = "Wall hook";
/// From one pegboard hole to the next.
const PITCH: f64 = 25.4;
/// Half a hook's width, half its neck, and how deep it goes into the plate.
const WIDE: f64 = 9.0;
const NECK: f64 = 5.0;
const DEEP: f64 = 4.0;
/// Room around a hook in its slot, and over its top.
const LOOSE: f64 = 0.25;
/// Plate left over each slot.
const ROOF: f64 = 3.0;
/// Least width of a plate with a slot in it.
pub const LEAST: f64 = 26.0;
/// Radius of the ring a pegboard hook's upper peg follows.
const RING: f64 = 8.0;
/// Height of the root of a cleat hook.
const ROOT: f64 = 12.0;
/// SKÅDIS slots are 5 by 15 mm. In a row they are 40 mm apart, and so are those
/// under each other.
const SLOTS: f64 = 40.0;
/// Width of a hook in one, how tall its neck is and how far it drops.
const TAB: f64 = 4.4;
const DROP: f64 = 7.0;
/// From one openGrid cell to the next.
const CELLS: f64 = 28.0;
/// From the middle of an openGrid snap up to the top of its tail.
const SNAP: f64 = 13.0;
/// Standing on the face that goes into the board.
const FLAT: [f64; 9] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0];
/// Lying on its left side.
const SIDE: [f64; 9] = [0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0];

/// What a holder tells about itself to get its back.
pub struct Body {
    /// How many of the first printed parts get a back.
    pub backs: usize,
    /// Its top, not counting letters.
    pub top: f64,
    /// How far the plate reaches into it, and how far the plate stops below
    /// a tall one's top.
    pub lap: f64,
    pub under: f64,
    /// Keep the plate behind it above its top, where a lid goes.
    pub clear: bool,
}

/// Points `a` to `b` of a hook seen from its left, back to the right.
fn from_side(x: f64, y: f64, z: f64, secs: Vec<(f64, Loop)>) -> Node {
    Node::Place {
        item: Box::new(Node::Loft { secs }),
        m: [0.0, 0.0, 1.0, x, 1.0, 0.0, 0.0, y, 0.0, 1.0, 0.0, z],
    }
}

/// A tab for a slot, from `x` to the right with the plate's back at `y`. Its neck
/// goes through a board that starts `web` further back, and rests at `z`.
fn tab(x: f64, y: f64, z: f64, web: f64, board: f64) -> Node {
    let (near, far) = (web + board + 0.3, web + board + 4.3);
    // The corners are cut off, because the ends of a slot are round.
    let c = 1.3;
    let side = |c: f64| {
        Loop::poly(&[
            [web - 0.8, z + c],
            [near, z + c],
            [near, z - DROP + 1.0 + c],
            [near + 1.0, z - DROP + c],
            [far, z - DROP + c],
            [far, z + DROP - 1.0 - c],
            [far - 1.0, z + DROP - c],
            [web - 0.8, z + DROP - c],
        ])
    };
    from_side(
        x,
        y,
        0.0,
        vec![(0.0, side(c)), (c, side(0.0)), (TAB - c, side(0.0)), (TAB, side(c))],
    )
}

/// From the middle of a snap to the slot behind its springy side.
const SKIN_IN: f64 = 10.65;

/// A snap for an openGrid cell with its middle at `x`, `z`, in a board that
/// starts at `y`. The lip on top is solid and takes the pull. The bottom has a
/// catch on a thin wall that gives.
fn snap(x: f64, y: f64, z: f64) -> Node {
    // An octagon in from the opening by a tenth, and wider in front of the board.
    let eight = |half: f64, corner: f64| {
        let q = corner * 2.0f64.sqrt() - half;
        Loop::poly(&[
            [q, -half],
            [half, -q],
            [half, q],
            [q, half],
            [-q, half],
            [-half, q],
            [-half, -q],
            [-q, -half],
        ])
    };
    let secs = [
        (-0.8, 13.6, 16.329),
        (0.4, 12.4, 15.129),
        (1.4, 12.4, 14.129),
        (3.4, 12.4, 14.129),
        (3.8, 12.0, 13.729),
    ];
    let body = Node::Place {
        item: Box::new(Node::Loft {
            secs: secs.iter().map(|s| (s.0, eight(s.1, s.2))).collect(),
        }),
        m: [1.0, 0.0, 0.0, x, 0.0, 0.0, 1.0, y, 0.0, -1.0, 0.0, z],
    };
    let run = 7.0;
    let rest = cut(
        body,
        vec![
            // The slot behind the thin wall, the room in front of it, and a
            // little off its outside so it carries no weight.
            bar(x - run, y - 3.0, z - SKIN_IN - 0.8, x + run, y + 6.0, z - SKIN_IN),
            bar(x - run, y - 3.0, z - 20.0, x + run, y + 1.0, z - SKIN_IN),
            bar(x - run, y - 3.0, z - 20.0, x + run, y + 6.0, z - 12.25),
        ],
    );
    let lip = |half: f64, on: f64, p: &[P2]| {
        prism(
            Axis::X,
            x - half,
            2.0 * half,
            Loop::poly(&p.iter().map(|p| [y + p[0], z + on * p[1]]).collect::<Vec<_>>()),
        )
    };
    // Their fronts follow the slope inside the opening, which is about 35 degrees.
    fuse(vec![
        rest,
        lip(
            6.4,
            1.0,
            &[[1.41, 11.5], [3.6, 11.5], [3.6, 12.5], [3.05, 13.05], [2.34, 13.05], [1.41, 12.4]],
        ),
        lip(
            3.5,
            -1.0,
            &[[1.19, 11.9], [3.45, 11.9], [3.45, 12.25], [2.9, 12.8], [1.98, 12.8], [1.19, 12.25]],
        ),
    ])
}

impl Hang {
    pub fn on(&self) -> bool {
        matches!(self.hang.as_str(), "screws" | "cleat" | "peg" | "skadis" | "opengrid" | "magnets")
    }

    /// How much deeper the plate makes a holder.
    pub fn thick(&self) -> f64 {
        match self.hang.as_str() {
            "screws" => 5.0,
            "magnets" => (magnets::size(self.steel_d, self.steel_h).1 + 1.6).max(4.0),
            _ => 7.0,
        }
    }

    fn cleat(&self) -> f64 {
        if self.cleat_t.is_finite() {
            self.cleat_t.clamp(9.0, 40.0)
        } else {
            19.0
        }
    }
    fn board(&self) -> f64 {
        if self.board_t.is_finite() {
            self.board_t.clamp(2.0, 8.0)
        } else {
            4.8
        }
    }
    fn hole(&self) -> f64 {
        if self.peg_d.is_finite() {
            self.peg_d.clamp(4.7, 10.0)
        } else {
            6.35
        }
    }

    fn slotted(&self) -> f64 {
        if self.slot_t.is_finite() {
            self.slot_t.clamp(2.0, 8.0)
        } else {
            5.0
        }
    }

    /// From one opening in the board to the next, where that matters.
    fn pitch(&self) -> Option<f64> {
        match self.hang.as_str() {
            "peg" => Some(PITCH),
            "skadis" => Some(SLOTS),
            "opengrid" => Some(CELLS),
            _ => None,
        }
    }

    /// From the top of a pegboard hook down to its upper hole. Any higher and
    /// it would hit the board as it swings in.
    fn drop(&self) -> f64 {
        RING - self.board() / 2.0 - 0.5
    }

    /// Height of the plate for a body this tall.
    fn height(&self, b: &Body) -> f64 {
        if self.hang == "screws" {
            // The screws go in above the body, where a driver reaches them.
            return (b.top + 20.0).max(40.0);
        }
        // Tall enough for two rows of magnets too, so the load doesn't tip it off.
        let least = 46.0;
        if b.top - b.under >= least {
            b.top - b.under
        } else {
            least.max(b.top + 2.0)
        }
    }

    /// Where hooks go on pieces that reach from `x0` to `x1`.
    fn spots(&self, spans: &[(f64, f64)]) -> Vec<Vec<f64>> {
        let room = WIDE + LOOSE + 3.0;
        let ends = |a: f64, b: f64| -> Vec<f64> {
            let n = if b - a < 28.0 {
                1
            } else if b - a < 200.0 {
                2
            } else {
                3
            };
            if n == 1 {
                return vec![(a + b) / 2.0];
            }
            (0..n).map(|k| a + (b - a) * k as f64 / (n - 1) as f64).collect()
        };
        let Some(pitch) = self.pitch() else {
            return spans.iter().map(|(a, b)| ends(a + room, b - room)).collect();
        };
        // Every hook of a holder must meet the same row of holes.
        let holes = |a: f64, b: f64, at: f64| -> (i64, i64) {
            (
                ((a + room - at) / pitch - 1e-6).ceil() as i64,
                ((b - room - at) / pitch + 1e-6).floor() as i64,
            )
        };
        let score = |at: f64| {
            let n: Vec<i64> = spans.iter().map(|(a, b)| holes(*a, *b, at)).map(|(i, j)| j - i + 1).collect();
            (
                n.iter().map(|n| (*n).min(2)).min().unwrap_or(0),
                n.iter().map(|n| (*n).min(2)).sum::<i64>(),
            )
        };
        // Evenly about the middle when that is as good as anything else.
        let mid = (spans[0].0 + spans[spans.len() - 1].1) / 2.0;
        let mut best = mid;
        for k in std::iter::once(5).chain(0..10) {
            let at = mid + k as f64 * pitch / 10.0;
            if score(at) > score(best) {
                best = at;
            }
        }
        spans
            .iter()
            .map(|(a, b)| {
                let (i, j) = holes(*a, *b, best);
                let mut at = if j < i {
                    // None of its places meets an opening.
                    return vec![];
                } else if j == i {
                    vec![i]
                } else {
                    vec![i, j]
                };
                if (j - i) as f64 * pitch > 180.0 {
                    at.insert(1, (i + j) / 2);
                }
                at.into_iter().map(|k| best + k as f64 * pitch).collect()
            })
            .collect()
    }

    /// One hook with its middle at `x`, the plate's back at `y` and its top at `z`.
    fn hook(&self, x: f64, y: f64, z: f64, plate: f64) -> Node {
        let long = match self.hang.as_str() {
            "opengrid" => SNAP + SKIN_IN - 0.05,
            "cleat" => (plate - 4.0).min(44.0),
            _ => (plate - 4.0).min(60.0),
        };
        let tail = prism(
            Axis::Z,
            z - long,
            long,
            Loop::poly(&[
                [x - WIDE, y - DEEP],
                [x + WIDE, y - DEEP],
                [x + NECK, y],
                [x + NECK, y + 1.0],
                [x - NECK, y + 1.0],
                [x - NECK, y],
            ]),
        );
        if self.hang == "cleat" {
            // Behind the strip the hook is flush. Above it, a tongue follows
            // the 45 degree cut down toward the wall.
            let out = self.cleat() - 1.0;
            let flush = bar(x - 20.0, y - 0.15, z - long - 1.0, x + 20.0, y + 5.0, z - ROOT + 0.5);
            let tongue = Loop::poly(&[
                [y + 0.2, z - ROOT],
                [y + out, z - ROOT - out + 0.2],
                [y + out, z - 0.6],
                [y + 0.2, z - 0.6],
            ]);
            return fuse(vec![cut(tail, vec![flush]), prism(Axis::X, x - WIDE, 2.0 * WIDE, tongue)]);
        }
        if self.hang == "opengrid" {
            return fuse(vec![snap(x, y + 1.0, z - SNAP), tail]);
        }
        let web = 3.2;
        let flange = Loop::poly(&[
            [y + 0.2, z - long + 0.5],
            [y + web, z - long + 0.5],
            [y + web, z - 0.5],
            [y + 0.2, z - 0.5],
        ]);
        if self.hang == "skadis" {
            let mut all = vec![tail, prism(Axis::X, x - WIDE, 2.0 * WIDE, flange)];
            // The neck rests on the bottom of its slot. A second one goes in the
            // slot below when the plate reaches that far.
            let rest = z - 8.0;
            all.push(tab(x - WIDE, y, rest, web, self.slotted()));
            if long > SLOTS + 9.0 {
                all.push(tab(x - WIDE, y, rest - SLOTS, web, self.slotted()));
            }
            return fuse(all);
        }
        let (b, d) = (self.board(), self.hole());
        let k = d / 6.35;
        // The upper peg is part of a ring, so it swings in through its hole.
        // It is made as thick as the hole lets a ring that size be.
        let r = RING;
        let swing = |p: f64| r + p - ((r - p).powi(2) - (b / 2.0).powi(2)).max(0.0).sqrt();
        let mut p = 2.2 * k;
        while p > 1.0 && swing(p) > d - 1.3 {
            p -= 0.02;
        }
        let (cy, wide, ch) = (web + b / 2.0, 5.4 * k, 1.2 * k);
        let start = -((web - 2.4 + b / 2.0) / (r + p)).min(0.95).asin();
        let end = 85.0 * PI / 180.0;
        let ring = |p: f64| {
            let at = |r: f64, a: f64| [cy + r * a.sin(), -r * a.cos()];
            let m = (start + end) / 2.0;
            Loop {
                start: at(r + p, start),
                segs: vec![
                    Seg::Arc(at(r + p, m), at(r + p, end)),
                    Seg::Line(at(r - p, end)),
                    Seg::Arc(at(r - p, m), at(r - p, start)),
                ],
            }
        };
        let secs = |f: &dyn Fn(f64) -> Loop, p: f64| {
            let thin = (p - ch).max(0.4);
            vec![(0.0, f(thin)), (p - thin, f(p)), (wide - p + thin, f(p)), (wide, f(thin))]
        };
        let hole = z - self.drop();
        // The ring curves up through the board, so it sits lower to stay mid-hole.
        let sag = (swing(p) - 2.0 * p) / 2.0;
        // The lower peg only keeps it from swinging, so it is plain, and thin
        // enough that the upper one takes the weight.
        let low = (p + sag - 0.15).min(d / 2.0 - 0.55);
        let stub = |p: f64| {
            let tip = web + b + 1.5;
            Loop::poly(&[
                [web - 0.8, -p],
                [tip - 1.0, -p],
                [tip, -p + 0.35],
                [tip, p - 0.35],
                [tip - 1.0, p],
                [web - 0.8, p],
            ])
        };
        fuse(vec![
            tail,
            prism(Axis::X, x - WIDE, 2.0 * WIDE, flange),
            from_side(x - WIDE, y, hole + r - sag, secs(&ring, p)),
            from_side(x - WIDE, y, hole - PITCH, secs(&stub, low)),
        ])
    }

    /// Puts a plate on the back of the first parts, adds the hooks, and moves
    /// everything forward by `shift`. Returns the plate's height.
    pub fn fit(&self, parts: &mut Vec<Part>, refs: &mut [Reference], b: &Body, shift: f64, notes: &mut Vec<Note>) -> Result<f64, String> {
        let t = self.thick();
        let h = self.height(b);
        let at: Vec<usize> = (0..parts.len()).filter(|k| parts[*k].role == "print").take(b.backs).collect();
        let boxes: Vec<_> = at.iter().map(|k| bounds::of(&parts[*k].node)).collect();
        let y = boxes.iter().map(|b| b[1][1]).fold(f64::MIN, f64::max);
        let mut spans: Vec<(f64, f64)> = boxes.iter().map(|b| (b[0][0], b[1][0])).collect();
        if let [(x0, x1)] = spans[..]
            && x1 - x0 < LEAST
        {
            let m = (x0 + x1) / 2.0;
            spans[0] = (m - LEAST / 2.0, m + LEAST / 2.0);
        }
        if spans.iter().any(|(a, b)| b - a < LEAST - 0.01) {
            return Err("A piece is too narrow to hang on a wall. Use fewer pieces.".into());
        }
        let back = y + t;
        let spots = if self.hang == "magnets" {
            vec![vec![]; spans.len()]
        } else {
            self.spots(&spans)
        };
        if self.hang != "magnets" && spots.iter().any(|s| s.is_empty()) {
            return Err("A piece is too narrow to meet an opening in the board. Use fewer pieces.".into());
        }
        let mut hooks: Vec<P2> = vec![];
        for ((k, (x0, x1)), spots) in at.iter().zip(&spans).zip(&spots) {
            // A hair in from the sides, so no two faces lie in one plane.
            let (x0, x1) = (x0 + 0.05, x1 - 0.05);
            let r = if h > b.top + 1.0 { 5.0f64.min(h - b.top) } else { 0.5 };
            let q = r * (1.0 - 0.5f64.sqrt());
            let face = Loop {
                start: [x0, 0.0],
                segs: vec![
                    Seg::Line([x1, 0.0]),
                    Seg::Line([x1, h - r]),
                    Seg::Arc([x1 - q, h - q], [x1 - r, h]),
                    Seg::Line([x0 + r, h]),
                    Seg::Arc([x0 + q, h - q], [x0, h - r]),
                ],
            };
            let mut plate = prism(Axis::Y, y - b.lap, b.lap + t, face);
            let mut front = y - b.lap;
            if b.clear && h > b.top {
                front = y + 0.3;
                plate = cut(plate, vec![bar(x0 - 5.0, y - b.lap - 1.0, b.top - 0.7, x1 + 5.0, front, h + 1.0)]);
            }
            let mut tools: Vec<Node> = spots
                .iter()
                .map(|&x| {
                    if self.hang == "screws" {
                        let l = back - front;
                        // Up becomes backward. The head sits flush.
                        return Node::Place {
                            item: Box::new(Node::Turn {
                                x: 0.0,
                                y: 0.0,
                                outline: Loop::poly(&[[0.0, -0.5], [4.6, -0.5], [4.6, 0.2], [2.25, 2.55], [2.25, l + 1.0], [0.0, l + 1.0]]),
                            }),
                            m: [1.0, 0.0, 0.0, x, 0.0, 0.0, 1.0, front, 0.0, -1.0, 0.0, h - 10.0],
                        };
                    }
                    hooks.push([x, h - ROOF - 0.2]);
                    let (n, d) = (NECK + LOOSE * 1.4, DEEP + LOOSE);
                    prism(
                        Axis::Z,
                        -1.0,
                        h - ROOF + 1.0,
                        Loop::poly(&[
                            [x - n - d, back - d],
                            [x + n + d, back - d],
                            [x + n, back],
                            [x + n, back + 1.0],
                            [x - n, back + 1.0],
                            [x - n, back],
                        ]),
                    )
                })
                .collect();
            if self.hang == "magnets" {
                let (across, deep) = magnets::size(self.steel_d, self.steel_h);
                let at = magnets::spread([x0, 0.0, x1, h], across / 2.0, 2.5, 70.0, &|_, _| true);
                if at.is_empty() {
                    return Err("The back is too small for magnets this wide.".into());
                }
                tools.extend(magnets::behind(&at, across, deep, back));
            }
            let body = parts[*k].node.clone();
            parts[*k].node = cut(fuse(vec![body, plate]), tools);
        }
        if let Some(&[x, z]) = hooks.first() {
            parts.push(Part {
                name: HOOK.into(),
                role: "part",
                count: hooks.len(),
                copies: hooks[1..].iter().map(|p| [p[0] - x, 0.0, 0.0]).collect(),
                node: self.hook(x, back, z, h),
                zone: "",
                color: None,
                bed: Some(if self.hang == "opengrid" { FLAT } else { SIDE }),
                motion: None,
            });
        }
        let go = |n: &mut Node| {
            *n = Node::At {
                item: Box::new(n.clone()),
                at: vec![[0.0, shift, 0.0]],
            }
        };
        if shift != 0.0 {
            parts.iter_mut().for_each(|p| go(&mut p.node));
            refs.iter_mut().for_each(|r| go(&mut r.node));
        }
        self.say(hooks.len(), notes);
        for n in notes
            .iter_mut()
            .filter(|n| n.text.starts_with("The labels are the last layers printed.") && h > b.top)
        {
            n.text = format!(
                "To color the labels, change filament at {}. The back above them gets that color too.",
                both(b.top)
            );
        }
        Ok(h)
    }

    fn say(&self, n: usize, notes: &mut Vec<Note>) {
        let many = if n == 1 { "1 hook".to_string() } else { format!("{n} hooks") };
        notes.push(info(match self.hang.as_str() {
            "screws" => "Holes at the top of the back take countersunk 4 mm (#8) screws. Go into a stud, or use wall anchors.".to_string(),
            "cleat" => format!(
                "Hangs on boards {} thick with their top edge cut at 45°. Set the {many} on the board, then slide the holder down onto them.",
                both(self.cleat())
            ),
            "skadis" => format!(
                "Fits SKÅDIS boards {} thick, with slots 5 by 15 mm. Push the {many} in level and let {} drop, then slide the holder down onto {}. It needs 5 mm (0.197 in) free behind the board.",
                both(self.slotted()),
                if n == 1 { "it" } else { "them" },
                if n == 1 { "it" } else { "them" }
            ),
            "opengrid" => format!(
                "Fits openGrid Full and Lite boards. Put the lip at the top of each snap in first, then press the bottom until it clicks. Slide the holder down onto the {}.",
                if n == 1 { "snap".to_string() } else { format!("{n} snaps") }
            ),
            "magnets" => {
                let (across, deep) = magnets::size(self.steel_d, self.steel_h);
                format!(
                    "Glue magnets into the pockets in the back, {} wide and {} deep. On smooth steel they slide at a fraction of their rated pull, and thin rubber between helps.",
                    both(across),
                    both(deep)
                )
            }
            _ => format!(
                "Fits holes {} mm ({} in) wide, 25.4 mm (1 in) apart, and needs 10 mm (0.394 in) free behind the board. Swing the {many} into the board, then slide the holder down onto them.",
                trim(self.hole(), 2),
                trim(self.hole() / INCH, 3)
            ),
        }));
        if n > 0 {
            notes.push(info(if self.hang == "opengrid" {
                "Print the snaps as exported, with the side that goes into the board on the bed. PETG bends better than PLA."
            } else {
                "Print the hooks lying on their sides, as exported. That is where they are strongest."
            }));
        }
        notes.push(info(
            "Load it with more than it will carry and leave it a day before you trust it over anything.",
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sizing::expand;
    use crate::{Design, build, sizing::Row, tools::Rack, units::Unit};

    fn set(hang: &str, sizes: &str) -> Rack {
        let mut r = Rack {
            sizes: expand(sizes, Unit::Mm)
                .unwrap()
                .into_iter()
                .map(|size| Row { size, ..Row::default() })
                .collect(),
            ..Rack::default()
        };
        r.wall.hang = hang.into();
        r
    }

    #[test]
    fn a_back_adds_its_own_depth_and_keeps_to_the_depth_asked_for() {
        let d = |r: &Rack| build(&Design::Socket(r.clone())).unwrap().size[1];
        let plain = d(&set("none", "8-19"));
        for hang in ["screws", "cleat", "peg", "skadis", "opengrid", "magnets"] {
            let mut r = set(hang, "8-19");
            assert!((d(&r) - plain - r.wall.thick()).abs() < 1e-6, "{hang}");
            r.depth = 90.0;
            assert!((d(&r) - 90.0).abs() < 1e-6, "{hang}");
        }
    }

    #[test]
    fn a_wall_holder_has_no_feet() {
        let mut r = set("cleat", "8-19");
        r.base.kind = "grid".into();
        let o = build(&Design::Socket(r)).unwrap();
        assert!(!o.notes.iter().any(|n| n.text.contains("Gridfinity")));
        assert_eq!(o.parts.last().unwrap().name, HOOK);
    }

    #[test]
    fn magnets_go_in_the_back_of_a_wall_holder_and_not_underneath() {
        let mut r = set("magnets", "8-19");
        r.base.magnets = true;
        let o = build(&Design::Socket(r)).unwrap();
        assert!(o.notes.iter().any(|n| n.text.contains("in the back")));
        assert!(!o.notes.iter().any(|n| n.text.contains("underneath")));
        assert!(o.parts.iter().all(|p| p.name != HOOK));
    }

    #[test]
    fn hooks_keep_to_the_openings_of_their_board() {
        for (hang, pitch) in [("skadis", 40.0), ("opengrid", 28.0)] {
            let h = Hang {
                hang: hang.into(),
                ..Hang::default()
            };
            let at = h.spots(&[(0.0, 110.0), (110.2, 310.2)]).concat();
            assert!(at.len() >= 4, "{hang}: {at:?}");
            for x in &at {
                let k = (x - at[0]) / pitch;
                assert!((k - k.round()).abs() < 1e-6, "{hang}: {at:?}");
            }
        }
    }

    #[test]
    fn pegs_of_every_piece_meet_the_same_holes() {
        let h = Hang {
            hang: "peg".into(),
            ..Hang::default()
        };
        for w in [60.0, 87.0, 140.0, 233.0] {
            let at: Vec<f64> = h
                .spots(&[(0.0, w), (w + 0.2, 2.0 * w + 0.2), (2.0 * w + 0.4, 3.0 * w + 0.4)])
                .concat();
            for x in &at {
                let k = (x - at[0]) / PITCH;
                assert!((k - k.round()).abs() < 1e-6, "{w}: {at:?}");
            }
            assert!(at.len() >= 3);
        }
    }
}
