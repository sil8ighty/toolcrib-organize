//! Patterns pressed into outside walls. The wall keeps its outside size: what
//! stands out is the wall itself, and the ground between is cut away.

use crate::colors::mark;
use crate::recipe::*;
use crate::shape::{Face, Path, Shape};
use crate::units::both;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, SQRT_2};

/// Wall that must stay behind the pattern.
const BEHIND: f64 = 0.7;
/// Raised pieces one part may have before the pattern gets coarser. Many
/// thousands would take the CAD engine minutes.
const MOST: f64 = 640.0;
/// A piece on a curve costs as much time as this many on a flat side.
const CURVED: f64 = 2.6;

pub const KINDS: [(&str, &str); 16] = [
    ("none", "None"),
    ("ribs", "Ribs"),
    ("bands", "Bands"),
    ("diagonal", "Diagonal"),
    ("diamond", "Diamond"),
    ("hex", "Hexagon"),
    ("triangle", "Triangle"),
    ("square", "Square"),
    ("brick", "Bricks"),
    ("herring", "Parquet"),
    ("weave", "Basket"),
    ("chevron", "Chevron"),
    ("cubes", "Cubes"),
    ("tread", "Tread"),
    ("pills", "Pills"),
    ("studs", "Studs"),
];

/// The raised pieces of a pattern in a small rectangle, to pick it by.
pub fn swatch(kind: &str, w: f64, h: f64) -> Vec<Loop> {
    let bar = |x0: f64, y0: f64, x1: f64, y1: f64| Loop::poly(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
    let s = 8.0;
    match kind {
        "none" => vec![],
        "ribs" => (0..(w / s) as usize).map(|i| i as f64 * s).map(|x| bar(x + 1.2, 0.0, x + s - 1.2, h)).collect(),
        "bands" => (0..=(h / s) as usize).map(|i| i as f64 * s).map(|y| bar(0.0, y + 1.2, w, (y + s - 1.2).min(h))).collect(),
        "diagonal" => {
            let all = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
            (-4..8).filter_map(|i| leaning(i as f64 * 11.0, 3.8, 0.0, &all)).map(|q| Loop::poly(&q)).collect()
        }
        _ => {
            let t = Texture { kind: kind.into(), ..Texture::default() };
            let area = vec![[-1.6, -1.6], [w + 1.6, -1.6], [w + 1.6, h + 1.6], [-1.6, h + 1.6]];
            let n = t.patch(&Patch::new(Face::Flat { from: [0.0; 2], to: [w, 0.0] }, area), s, 0.5);
            match n.into_iter().next() {
                Some(Node::Place { item, .. }) => match *item {
                    Node::Prism { loops, .. } => loops.into_iter().skip(1).collect(),
                    _ => vec![],
                },
                _ => vec![],
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Texture {
    /// One of KINDS.
    pub kind: String,
    /// From one piece to the next.
    pub size: f64,
    pub depth: f64,
}

impl Default for Texture {
    fn default() -> Self {
        Texture { kind: "none".into(), size: 6.0, depth: 0.5 }
    }
}

/// One patch to cover: a side, and the convex area on it as (along, up).
#[derive(Clone)]
pub struct Patch {
    pub face: Face,
    pub area: Vec<P2>,
    /// The true outline, when it has curves. It may run past the area where something is kept.
    pub rim: Option<Loop>,
    /// Places inside that stay plain.
    pub keep: Vec<Keep>,
    /// Lines stand exactly as far apart as asked, to meet others that run this far over.
    pub meet: Option<f64>,
}

/// A convex place without texture, as points and as its true outline.
#[derive(Clone)]
pub struct Keep {
    hull: Vec<P2>,
    rim: Loop,
}

impl Keep {
    pub fn new(s: &Shape, by: P2) -> Keep {
        Keep { hull: s.hull(0.0).into_iter().map(|p| [p[0] + by[0], p[1] + by[1]]).collect(), rim: s.outline(0.0).moved(by) }
    }
}

impl Patch {
    /// All of a side between two heights, with a plain edge at both ends.
    pub fn whole(face: Face, edge: f64, z0: f64, z1: f64) -> Patch {
        // A side that goes all the way round has no ends.
        let e = if full(&face) { 0.0 } else { edge };
        let l = face.long();
        Patch::new(face, vec![[e, z0], [l - e, z0], [l - e, z1], [e, z1]])
    }
    pub fn new(face: Face, area: Vec<P2>) -> Patch {
        Patch { face, area, rim: None, keep: vec![], meet: None }
    }
    fn lim(&self, k: usize) -> (f64, f64) {
        self.area.iter().map(|q| q[k]).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)))
    }
    /// Keeps a plain plate around letters this big in the middle of `at`.
    /// Where next to nothing would be left beside it, it runs off the edge.
    /// Nothing is left when it covers everything.
    pub fn around(mut self, at: P2, size: P2) -> Option<Patch> {
        let mut b = [[0.0; 2]; 2];
        let mut all = true;
        for k in [0, 1] {
            let (lo, hi) = self.lim(k);
            b[k] = [at[k] - size[k] / 2.0 - 2.5, at[k] + size[k] / 2.0 + 2.5];
            if b[k][0] - lo < 6.0 {
                b[k][0] = lo - 4.0;
            } else {
                all = false;
            }
            if hi - b[k][1] < 6.0 {
                b[k][1] = hi + 4.0;
            } else {
                all = false;
            }
        }
        if all {
            return None;
        }
        let s = Shape::new("rect", b[0][1] - b[0][0], b[1][1] - b[1][0], 2.0);
        self.keep.push(Keep::new(&s, [(b[0][0] + b[0][1]) / 2.0, (b[1][0] + b[1][1]) / 2.0]));
        Some(self)
    }
}

fn full(f: &Face) -> bool {
    matches!(f, Face::Round { a, .. } if a[1] - a[0] > 2.0 * PI - 1e-6)
}

fn area(p: &[P2]) -> f64 {
    (0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0
}

/// What is left of a convex outline to the left of the line from a to b, `g` away from it.
pub fn left(p: Vec<P2>, a: P2, b: P2, g: f64) -> Vec<P2> {
    let l = (b[0] - a[0]).hypot(b[1] - a[1]);
    if l < 1e-9 {
        return p;
    }
    let n = [(a[1] - b[1]) / l, (b[0] - a[0]) / l];
    let d = |q: P2| (q[0] - a[0]) * n[0] + (q[1] - a[1]) * n[1] - g;
    let mut out: Vec<P2> = vec![];
    for j in 0..p.len() {
        let (q, r) = (p[j], p[(j + 1) % p.len()]);
        let (e, f) = (d(q), d(r));
        if e >= 0.0 {
            out.push(q);
        }
        if (e > 0.0 && f < 0.0) || (e < 0.0 && f > 0.0) {
            let t = e / (e - f);
            out.push([q[0] + t * (r[0] - q[0]), q[1] + t * (r[1] - q[1])]);
        }
    }
    if out.len() < 3 { vec![] } else { out }
}

/// What is left of it inside another convex outline, `g` in from every side.
fn clip(p: Vec<P2>, by: &[P2], g: f64) -> Vec<P2> {
    (0..by.len()).fold(p, |p, i| left(p, by[i], by[(i + 1) % by.len()], g))
}

/// The biggest convex part of a piece that stays `g` away from a convex place.
fn outside(p: Vec<P2>, hole: &[P2], g: f64) -> Vec<P2> {
    if p.is_empty() || clip(p.clone(), hole, -g).is_empty() {
        return p;
    }
    (0..hole.len()).map(|i| left(p.clone(), hole[(i + 1) % hole.len()], hole[i], g)).filter(|q| !q.is_empty()).max_by(|a, b| area(a).total_cmp(&area(b))).unwrap_or_default()
}

/// Drops corners that lie on top of each other, and pieces too small to print.
fn tidy(p: Vec<P2>) -> Option<Vec<P2>> {
    let mut out: Vec<P2> = vec![];
    for q in p {
        if out.last().is_none_or(|l| (l[0] - q[0]).hypot(l[1] - q[1]) > 0.02) {
            out.push(q);
        }
    }
    while out.len() > 2 && (out[0][0] - out[out.len() - 1][0]).hypot(out[0][1] - out[out.len() - 1][1]) <= 0.02 {
        out.pop();
    }
    if out.len() < 3 {
        return None;
    }
    // Twice the area over the way round is about half the width.
    let round: f64 = (0..out.len()).map(|i| (out[i], out[(i + 1) % out.len()])).map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1])).sum();
    (area(&out) > 0.5 && area(&out) / round > 0.18).then_some(out)
}

impl Texture {
    pub fn on(&self) -> bool {
        self.kind != "none" && !self.kind.is_empty()
    }
    fn lines(&self) -> bool {
        matches!(self.kind.as_str(), "ribs" | "bands" | "diagonal")
    }
    /// How far along a wall the pattern repeats.
    fn repeat(&self, s: f64) -> f64 {
        match self.kind.as_str() {
            "ribs" | "bands" => s,
            "diagonal" => s * SQRT_2,
            _ => self.cell(s).0[0],
        }
    }
    /// Width of the ground between pieces of this size.
    fn ground(s: f64) -> f64 {
        (0.2 * s).clamp(0.8, 1.6)
    }

    /// One repeat of the pattern: its size, and the pieces in it.
    fn cell(&self, s: f64) -> (P2, Vec<Vec<P2>>) {
        let g = Self::ground(s);
        let ring = |r: f64, n: usize, from: f64, by: P2| (0..n).map(|i| from + 2.0 * PI * i as f64 / n as f64).map(|a| [by[0] + r * a.cos(), by[1] + r * a.sin()]).collect::<Vec<P2>>();
        // Outlines that touch, each pulled in to leave the ground between them.
        let apart = |all: Vec<Vec<P2>>| all.into_iter().map(|p| clip(p.clone(), &p, g / 2.0)).collect::<Vec<_>>();
        let block = |x: f64, y: f64, w: f64, h: f64| vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]];
        match self.kind.as_str() {
            "square" => ([s, s], apart(vec![block(-s / 2.0, -s / 2.0, s, s)])),
            "triangle" => {
                let (a, h) = (1.5 * s, 1.5 * s * 3f64.sqrt() / 2.0);
                let row = |x: f64, y: f64| [vec![[x - a / 2.0, y], [x + a / 2.0, y], [x, y + h]], vec![[x + a / 2.0, y], [x + a, y + h], [x, y + h]]];
                ([a, 2.0 * h], apart([row(0.0, -h), row(a / 2.0, 0.0)].concat()))
            }
            "herring" => {
                // Two bricks, turned an eighth so the zigzag stands upright.
                let b = 0.7 * s / SQRT_2;
                let turn = |p: Vec<P2>| p.into_iter().map(|q| [b * (q[0] - q[1]), b * (q[0] + q[1])]).collect::<Vec<P2>>();
                ([4.0 * b, 2.0 * b], apart(vec![turn(block(0.0, 0.0, 2.0, 1.0)), turn(block(-1.0, 0.0, 1.0, 2.0))]))
            }
            "weave" => {
                // Two bars one way, then two the other.
                let b = 0.7 * s;
                let flat = |x: f64, y: f64| [block(x, y, 2.0 * b, b), block(x, y + b, 2.0 * b, b)];
                let tall = |x: f64, y: f64| [block(x, y, b, 2.0 * b), block(x + b, y, b, 2.0 * b)];
                ([4.0 * b; 2], apart([flat(-2.0 * b, -2.0 * b), tall(0.0, -2.0 * b), tall(-2.0 * b, 0.0), flat(0.0, 0.0)].concat()))
            }
            "chevron" => {
                let (w, t) = (1.5 * s, s);
                // Up to the right, then down again.
                let up = vec![[-w, -w / 2.0 - t / 2.0], [0.0, w / 2.0 - t / 2.0], [0.0, w / 2.0 + t / 2.0], [-w, -w / 2.0 + t / 2.0]];
                let down = up.iter().rev().map(|p| [-p[0], p[1]]).collect();
                ([2.0 * w, t], apart(vec![up, down]))
            }
            "cubes" => {
                // A hexagon in three, which looks like a cube from its corner.
                let w = 1.8 * s;
                let v = 3f64.sqrt() * w;
                let sides = |by: P2| {
                    let c = ring(w / 3f64.sqrt(), 6, PI / 6.0, by);
                    [0, 2, 4].map(|k| vec![by, c[k], c[k + 1], c[(k + 2) % 6]])
                };
                ([w, v], apart([sides([0.0; 2]), sides([w / 2.0, v / 2.0])].concat()))
            }
            "pills" => {
                let (r, l) = (0.4 * s - g / 2.0, 0.6 * s);
                let pill = |x: f64, y: f64| (0..10).map(|i| (if i < 5 { l } else { -l }, (i % 5) as f64 * PI / 4.0 + if i < 5 { -PI / 2.0 } else { PI / 2.0 })).map(|(o, a)| [x + o + r * a.cos(), y + r * a.sin()]).collect::<Vec<P2>>();
                ([2.0 * s, 1.6 * s], vec![pill(0.0, 0.0), pill(s, 0.8 * s)])
            }
            "hex" => {
                let v = 3f64.sqrt() * s;
                let r = (s - g) / 3f64.sqrt();
                ([s, v], vec![ring(r, 6, PI / 6.0, [0.0; 2]), ring(r, 6, PI / 6.0, [s / 2.0, v / 2.0])])
            }
            "brick" => {
                let (w, h) = (s - g / 2.0, 0.4 * s.max(4.0) - g / 2.0);
                let b = |x: f64, y: f64| vec![[x - w, y - h], [x + w, y - h], [x + w, y + h], [x - w, y + h]];
                let v = 0.8 * s.max(4.0);
                ([2.0 * s, 2.0 * v], vec![b(0.0, 0.0), b(s, v)])
            }
            "tread" => {
                // Bars that lean one way, then the other, as on floor plate.
                let (l, w) = (0.62 * s, (0.17 * s).max(0.6));
                let bar = |x: f64, y: f64, t: f64| {
                    let (q, c) = t.sin_cos();
                    [[-l, 0.0], [-0.55 * l, -w], [0.55 * l, -w], [l, 0.0], [0.55 * l, w], [-0.55 * l, w]].map(|p: P2| [x + p[0] * c - p[1] * q, y + p[0] * q + p[1] * c]).to_vec()
                };
                let v = 1.5 * s;
                ([v, v], vec![bar(0.0, 0.0, PI / 4.0), bar(v / 2.0, v / 2.0, -PI / 4.0)])
            }
            "studs" => {
                let v = 3f64.sqrt() * s;
                ([s, v], vec![ring(0.33 * s, 10, PI / 10.0, [0.0; 2]), ring(0.33 * s, 10, PI / 10.0, [s / 2.0, v / 2.0])])
            }
            _ => {
                let (a, b) = (s / 2.0, 0.8 * s);
                let k = 1.0 - g / 2.0 * a.hypot(b) / (a * b);
                let d = |x: f64, y: f64| vec![[x - k * a, y], [x, y - k * b], [x + k * a, y], [x, y + k * b]];
                ([s, 2.0 * b], vec![d(0.0, 0.0), d(a, b)])
            }
        }
    }

    /// What to cut from these patches of a wall this thick.
    pub fn cut(&self, patches: &[Patch], wall: f64, notes: &mut Vec<Note>) -> Vec<Node> {
        if !self.on() {
            return vec![];
        }
        let Some(deep) = self.deep(wall, notes) else { return vec![] };
        let high = |p: &Patch| p.lim(1).1 - p.lim(1).0;
        let good: Vec<&Patch> = patches.iter().filter(|p| area(&p.area) > 40.0 && high(p) > 4.0).collect();
        if good.is_empty() {
            notes.push(info("There is no side with room for the texture."));
            return vec![];
        }
        let s = self.spacing(|s| good.iter().map(|p| self.count(p, s)).sum(), notes);
        good.iter().flat_map(|p| self.patch(p, s, deep)).map(|n| mark("pattern", n)).collect()
    }

    /// How deep the pattern goes in walls this thick, or nothing when they are too thin.
    fn deep(&self, wall: f64, notes: &mut Vec<Note>) -> Option<f64> {
        let asked = if self.depth.is_finite() { self.depth.clamp(0.2, 1.5) } else { 0.5 };
        let deep = asked.min(wall - BEHIND);
        if deep < 0.2 {
            notes.push(warn(format!("The texture needs walls at least {} thick.", both(BEHIND + 0.3))));
            return None;
        }
        if deep + 0.01 < asked {
            notes.push(info(format!("The texture is {} deep, the most for walls this thick.", both(deep))));
        }
        Some(deep)
    }

    /// Pieces on a patch, counted as pieces on a flat side.
    fn count(&self, p: &Patch, s: f64) -> f64 {
        if self.lines() {
            return 0.0;
        }
        let (c, l) = self.cell(s);
        area(&p.area) * if matches!(p.face, Face::Round { .. }) { CURVED } else { 1.0 } / (c[0] * c[1]) * l.len() as f64
    }

    /// The spacing asked for, or the finest that keeps the count down.
    fn spacing(&self, count: impl Fn(f64) -> f64, notes: &mut Vec<Note>) -> f64 {
        let size = if self.size.is_finite() { self.size.clamp(3.0, 40.0) } else { 6.0 };
        let mut s = size;
        if !self.lines() {
            while count(s) > MOST {
                s *= 1.04;
            }
            if s > size * 1.02 {
                notes.push(info(format!("The texture repeats every {}, the finest for a part this big.", both(s))));
            }
        }
        s
    }

    fn patch(&self, p: &Patch, s: f64, deep: f64) -> Vec<Node> {
        let ((u0, u1), (v0, v1)) = (p.lim(0), p.lim(1));
        let place = |item: Node, u: f64| Node::Place { item: Box::new(item), m: p.face.frame(u, 0.0) };
        let (n, whole) = (((u1 - u0) / s).round().max(1.0), full(&p.face));
        // Up and down the area at this place along it, and the other way.
        let span = |of: &[P2], k: usize, a: f64, b: f64| {
            let far = 1e4;
            let strip = if k == 0 { [[a, -far], [b, -far], [b, far], [a, far]] } else { [[-far, a], [far, a], [far, b], [-far, b]] };
            let q = clip(of.to_vec(), &strip, 0.0);
            let o = 1 - k;
            (!q.is_empty()).then(|| q.iter().map(|r| r[o]).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v))))
        };
        // The stretches where a groove this far to both sides of `at` has room.
        let runs = |k: usize, at: f64, half: f64| -> Vec<(f64, f64)> {
            let edge = |at: f64| span(&p.area, k, at - 0.01, at + 0.01);
            let (Some(a), Some(b)) = (edge(at - half), edge(at + half)) else { return vec![] };
            let mut all = vec![(a.0.max(b.0), a.1.min(b.1))];
            for q in &p.keep {
                if let Some((lo, hi)) = span(&q.hull, k, at - half, at + half) {
                    all = all.into_iter().flat_map(|(a, b)| [(a, b.min(lo)), (a.max(hi), b)]).collect();
                }
            }
            all.retain(|(a, b)| b - a > 2.0);
            all
        };
        // Around a curve, what is kept is a fan from the centre.
        let plugs = || -> Vec<Node> {
            p.keep
                .iter()
                .map(|k| {
                    let lim = |i: usize| k.hull.iter().map(|q| q[i]).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
                    let ((a, b), (c, d)) = (lim(0), lim(1));
                    wedge(p, a, b, c, d)
                })
                .collect()
        };
        if self.kind == "ribs" {
            // Two past the ends when they keep their place. Those have no room and drop out.
            let (n, step) = if p.meet.is_some() { (2.0 * (n / 2.0).ceil() + 2.0, s) } else { (n, (u1 - u0) / n) };
            let (from, half) = ((u0 + u1) / 2.0 - n * step / 2.0, (0.25 * step).clamp(0.4, 2.5));
            let l = groove(step, deep).0;
            return (0..n as usize)
                .map(|i| from + (i as f64 + 0.5) * step)
                .flat_map(|u| runs(0, u, half + 0.8 * deep).into_iter().map(move |r| (u, r)))
                .map(|(u, (lo, hi))| place(prism(Axis::Y, lo, hi - lo, l.clone()), u))
                .collect();
        }
        if self.kind == "bands" {
            let n = ((v1 - v0) / s).round().max(1.0);
            let step = (v1 - v0) / n;
            let flat = (0.12 * step).clamp(0.2, 1.0);
            return (0..n as usize)
                .map(|i| v0 + (i as f64 + 0.5) * step)
                .flat_map(|v| {
                    let up = flat + deep + 0.3;
                    match p.face {
                        Face::Flat { .. } => {
                            let l = Loop::poly(&[[v - up, 0.3], [v - flat, -deep], [v + flat, -deep], [v + up, 0.3]]);
                            runs(1, v, up).into_iter().map(|(lo, hi)| place(prism(Axis::X, lo, hi - lo, l.clone()), 0.0)).collect()
                        }
                        Face::Round { c, r, .. } => {
                            let l = Loop::poly(&[[r - deep, v - flat], [r + 0.3, v - up], [r + 0.3, v + up], [r - deep, v + flat]]);
                            let ring = Node::Turn { x: c[0], y: c[1], outline: l };
                            let ring = if whole { ring } else { Node::Common { a: Box::new(ring), b: Box::new(wedge(p, u0, u1, v - up - 1.0, v + up + 1.0)) } };
                            vec![if p.keep.is_empty() { ring } else { cut(ring, plugs()) }]
                        }
                    }
                })
                .collect();
        }
        if self.kind == "diagonal" {
            let around = matches!(p.face, Face::Round { .. });
            let long = u1 - u0;
            let step = if whole { long / (long / (s * SQRT_2)).round().max(3.0) } else { s * SQRT_2 };
            let half = lean(step);
            // Where each line crosses the level at `y`.
            let (from, y) = p.meet.map_or(((u0 + u1) / 2.0, (v0 + v1) / 2.0), |by| (by, 0.0));
            let far = v0.abs().max(v1.abs()) + y.abs();
            let ends = if whole { 0..(long / step).round() as i64 } else { ((u0 - far - from) / step).floor() as i64 - 1..((u1 + far - from) / step).ceil() as i64 + 1 };
            let covered = |q: &[P2]| p.keep.iter().any(|k| area(q) - area(&clip(q.to_vec(), &k.hull, 0.0)) < 0.3);
            let field = match (around, whole) {
                (false, _) => p.area.clone(),
                (true, false) => vec![[u0 - 1.0, v0 - 1.0], [u1 + 1.0, v0 - 1.0], [u1 + 1.0, v1 + 1.0], [u0 - 1.0, v1 + 1.0]],
                (true, true) => vec![[-1e4, v0 - 1.0], [1e4, v0 - 1.0], [1e4, v1 + 1.0], [-1e4, v1 + 1.0]],
            };
            let lines = ends.map(|i| from + (i as f64 + 0.5) * step).filter_map(|c| tidy(leaning(c, half, y, &field)?)).filter(|q| !covered(q));
            if let Face::Round { c, r, a } = p.face {
                let at = |u: f64| {
                    let t = a[0] + u / r;
                    ([c[0] + r * t.cos(), c[1] + r * t.sin()], t)
                };
                let all: Vec<Node> = lines.flat_map(|q| blocks(&q, &at, deep)).collect();
                if all.is_empty() {
                    return vec![];
                }
                let lines = Node::Common { a: Box::new(ring(p, u0, u1, v0, v1, deep)), b: Box::new(fuse(all)) };
                return vec![if p.keep.is_empty() { lines } else { cut(lines, plugs()) }];
            }
            return lines
                .map(|q| {
                    let line = prism(Axis::Z, -deep, deep + 1.0, Loop::poly(&q));
                    let kept: Vec<Node> = p.keep.iter().filter(|k| !clip(q.clone(), &k.hull, 0.0).is_empty()).map(|k| prism(Axis::Z, -deep - 1.0, deep + 3.0, k.rim.clone())).collect();
                    place(if kept.is_empty() { line } else { cut(line, kept) }, 0.0)
                })
                .collect();
        }
        let g = Self::ground(s);
        let ([du, dv], pieces) = self.cell(s);
        match p.face {
            Face::Flat { .. } => {
                let mut loops = vec![p.rim.clone().unwrap_or_else(|| Loop::poly(&p.area))];
                let (cu, cv) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
                let (nu, nv) = (((u1 - u0) / du / 2.0).ceil() as i64 + 1, ((v1 - v0) / dv / 2.0).ceil() as i64 + 1);
                for i in -nu..=nu {
                    for j in -nv..=nv {
                        for q in &pieces {
                            let q = q.iter().map(|q| [q[0] + cu + i as f64 * du, q[1] + cv + j as f64 * dv]).collect();
                            loops.extend(tidy(p.keep.iter().fold(clip(q, &p.area, g), |q, k| outside(q, &k.hull, g))).map(|q| Loop::poly(&q)));
                        }
                    }
                }
                let field = Node::Prism { axis: Axis::Z, at: -deep, h: deep + 1.0, loops };
                let kept: Vec<Node> = p.keep.iter().map(|k| prism(Axis::Z, -deep - 1.0, deep + 3.0, k.rim.clone())).collect();
                vec![place(if kept.is_empty() { field } else { cut(field, kept) }, 0.0)]
            }
            Face::Round { r, .. } => {
                // A whole number of repeats goes round.
                let n = ((u1 - u0) / du).round().max(3.0);
                let (step, squeeze) = ((u1 - u0) / n, (u1 - u0) / n / du);
                let nv = ((v1 - v0) / dv / 2.0).ceil() as i64 + 1;
                let cv = (v0 + v1) / 2.0;
                let mut stand = plugs();
                for i in -1..=n as i64 + 1 {
                    if whole && !(0..n as i64).contains(&i) {
                        continue;
                    }
                    for j in -nv..=nv {
                        for q in &pieces {
                            let mid = q.iter().map(|q| q[0]).sum::<f64>() / q.len() as f64 * squeeze + u0 + (i as f64 + if whole { 0.0 } else { 0.5 }) * step;
                            let q: Vec<P2> = q.iter().map(|q| [q[0] * squeeze + u0 + (i as f64 + if whole { 0.0 } else { 0.5 }) * step, q[1] + cv + j as f64 * dv]).collect();
                            let room = if whole { [[u0 - du, v0], [u1 + du, v0], [u1 + du, v1], [u0 - du, v1]] } else { [[u0, v0], [u1, v0], [u1, v1], [u0, v1]] };
                            let Some(q) = tidy(p.keep.iter().fold(clip(q, &room, g), |q, k| outside(q, &k.hull, g))) else { continue };
                            // Drawn on the flat that touches the curve at its middle.
                            let half = q.iter().map(|q| (q[0] - mid).abs()).fold(0.0, f64::max);
                            let q: Vec<P2> = q.iter().map(|q| [r * ((q[0] - mid) / r).sin(), q[1]]).collect();
                            let sag = r - (r * r - half * half).max(0.0).sqrt();
                            let low = deep + 1.2 * sag + 0.4;
                            stand.push(place(Node::Prism { axis: Axis::Z, at: -low, h: low + 1.6, loops: vec![Loop::poly(&q)] }, mid));
                        }
                    }
                }
                vec![cut(ring(p, u0, u1, v0, v1, deep), stand)]
            }
        }
    }
}

/// The skin of part of a curve, or of all of it, as deep as the pattern goes.
fn ring(p: &Patch, u0: f64, u1: f64, v0: f64, v1: f64, deep: f64) -> Node {
    let Face::Round { c, r, a } = p.face else { unreachable!() };
    if full(&p.face) {
        return Node::Turn { x: c[0], y: c[1], outline: Loop::poly(&[[r - deep, v0], [r + 1.0, v0], [r + 1.0, v1], [r - deep, v1]]) };
    }
    let on = |q: f64, u: f64| {
        let t = a[0] + u / r;
        [c[0] + q * t.cos(), c[1] + q * t.sin()]
    };
    let (i, o, m) = (r - deep, r + 1.0, (u0 + u1) / 2.0);
    prism(Axis::Z, v0, v1 - v0, Loop { start: on(i, u0), segs: vec![Seg::Line(on(o, u0)), Seg::Arc(on(o, m), on(o, u1)), Seg::Line(on(i, u1)), Seg::Arc(on(i, m), on(i, u0))] })
}

/// Half the width of a slanted groove, along the wall.
fn lean(step: f64) -> f64 {
    (0.22 * step / SQRT_2).clamp(0.4, 2.0) * SQRT_2
}

/// A stripe that leans to the right at 45 degrees and is at `c` where the height is `y`, inside this area.
fn leaning(c: f64, half: f64, y: f64, inside: &[P2]) -> Option<Vec<P2>> {
    let (lo, hi) = (-1e3, 1e3);
    let on = |v: f64, by: f64| [c + v - y + by, v];
    let q = clip(inside.to_vec(), &[on(lo, -half), on(lo, half), on(hi, half), on(hi, -half)], 0.0);
    (q.len() > 2 && area(&q) > 0.02).then_some(q)
}

/// Everything in front of part of a curve, as a fan from its centre.
fn wedge(p: &Patch, u0: f64, u1: f64, v0: f64, v1: f64) -> Node {
    let Face::Round { c, r, a } = p.face else { unreachable!() };
    let (from, to) = (a[0] + u0 / r, a[0] + u1 / r);
    let n = ((to - from) / 1.0).ceil().max(1.0) as usize;
    let mut pts = vec![c];
    // Far enough that the straight sides stay outside the curve.
    pts.extend((0..=n).map(|i| from + (to - from) * i as f64 / n as f64).map(|t| [c[0] + 1.3 * r * t.cos(), c[1] + 1.3 * r * t.sin()]));
    prism(Axis::Z, v0, v1 - v0, Loop::poly(&pts))
}

/// Every way round of a box and its lid, to cover with one pattern.
pub struct Wrap<'a> {
    pub path: &'a Path,
    pub shape: &'a Shape,
    /// Where the pattern starts and ends, on the box and on the lid.
    pub z: P2,
    /// Where the lid meets the box. The pattern carries on across it.
    pub split: f64,
    /// Places that stay plain: from and to along the outside, then from and to up it.
    pub keep: Vec<[P2; 2]>,
}

/// A stretch of wall cut in one go. Flat ones are a sheet with holes, others a curved strip.
struct Stretch {
    u: P2,
    flat: bool,
}

/// How far one flat piece may turn around a corner before it becomes two.
const TURN: f64 = 0.87;
/// Plain edge at the seam between two different textures.
const SEAM: f64 = 0.8;
/// Cuts run this far past the wall, and past the seam with the lid.
const PAST: f64 = 1.0;

impl Wrap<'_> {
    /// Tools for one part. `show` is what shows of it, and `field` how far its cuts go.
    fn part(&self, t: &Texture, s: f64, deep: f64, show: P2, field: P2) -> Vec<Node> {
        if show[1] - show[0] < 3.0 {
            return vec![];
        }
        match t.kind.as_str() {
            "ribs" => self.ribs(s, deep, show, field),
            "bands" => self.bands(s, deep, field),
            "diagonal" => self.diagonal(s, deep, field),
            _ => self.pieces(t, s, deep, show, field),
        }
    }

    /// The pattern is centred on the front.
    fn front(&self) -> f64 {
        self.path.find([0.0, -self.shape.d / 2.0])
    }

    /// The repeat that goes round a whole number of times.
    fn step(&self, s: f64) -> f64 {
        self.path.long / (self.path.long / s).round().max(3.0)
    }

    /// The same place on the lap nearest to `u`.
    fn near(&self, k: &[P2; 2], u: f64) -> [P2; 2] {
        let by = ((u - (k[0][0] + k[0][1]) / 2.0) / self.path.long).round() * self.path.long;
        [[k[0][0] + by, k[0][1] + by], k[1]]
    }

    /// What stays plain within these heights, as a solid.
    fn plug(&self, k: &[P2; 2], deep: f64) -> Node {
        let ([u0, u1], [z0, z1]) = (k[0], k[1]);
        let long = self.path.long;
        let lap = (u0 / long).floor() * long;
        if self.path.flats(1.0).iter().any(|f| f[0] <= u0 - lap && f[1] >= u1 - lap) {
            let face = Face::Flat { from: self.path.at(u0).0, to: self.path.at(u1).0 };
            let l = Shape::new("rect", u1 - u0, z1 - z0, 2.0).outline(0.0).moved([(u1 - u0) / 2.0, (z0 + z1) / 2.0]);
            return Node::Place { item: Box::new(prism(Axis::Z, -deep - 1.0, deep + 3.0, l)), m: face.frame(0.0, 0.0) };
        }
        prism(Axis::Z, z0, z1 - z0, self.path.band(u0, u1, self.behind(deep), PAST + 1.0))
    }

    /// A little further in than the cut, but not past the middle of a corner.
    fn behind(&self, deep: f64) -> f64 {
        deep + ((self.path.tight() - deep) / 2.0).min(1.0)
    }

    fn ribs(&self, s: f64, deep: f64, show: P2, field: P2) -> Vec<Node> {
        let step = self.step(s);
        let (l, wide) = groove(step, deep);
        let mut out = vec![];
        for i in 0..(self.path.long / step).round() as usize {
            let u = self.front() + (i as f64 + 0.5) * step;
            let mut runs = vec![field];
            for k in self.keep.iter().map(|k| self.near(k, u)).filter(|k| k[0][0] < u + wide && k[0][1] > u - wide) {
                runs = runs.into_iter().flat_map(|r| [[r[0], r[1].min(k[1][0])], [r[0].max(k[1][1]), r[1]]]).collect();
            }
            let (p, a) = self.path.at(u);
            for [a0, a1] in runs.into_iter().filter(|r| r[1].min(show[1]) - r[0].max(show[0]) > 2.0) {
                out.push(Node::Place { item: Box::new(prism(Axis::Y, a0, a1 - a0, l.clone())), m: facing(p, a) });
            }
        }
        out
    }

    /// Grooves that lean to the right, all the way round.
    fn diagonal(&self, s: f64, deep: f64, field: P2) -> Vec<Node> {
        let long = self.path.long;
        let step = self.step(s * SQRT_2);
        let (half, y, front) = (lean(step), (self.z[0] + self.z[1]) / 2.0, self.front());
        let far = (field[0] - y).abs().max((field[1] - y).abs()) + half + 2.0;
        let at = |u: f64| self.path.at(u);
        let mut out = vec![];
        for w in self.stretches(field) {
            let [x0, x1] = w.u;
            let ring = x1 - x0 > long - 1e-6;
            // Curved strips are trimmed to size after, so their lines run over.
            let past = if w.flat { 0.0 } else { 1.0 };
            let (a, b) = if ring { (-1e4, 1e4) } else { (x0 - past, x1 + past) };
            let sheet = [[a, field[0] - past], [b, field[0] - past], [b, field[1] + past], [a, field[1] + past]];
            let near: Vec<[P2; 2]> = self.keep.iter().flat_map(|k| [-long, 0.0, long].map(|by| [[k[0][0] + by, k[0][1] + by], k[1]])).filter(|k| ring || (k[0][0] < x1 && k[0][1] > x0)).collect();
            let over = |q: &[P2], k: &[P2; 2]| area(&clip(q.to_vec(), &[[k[0][0], k[1][0]], [k[0][1], k[1][0]], [k[0][1], k[1][1]], [k[0][0], k[1][1]]], 0.0));
            let ends = if ring { 0..(long / step).round() as i64 } else { ((x0 - far - front) / step).floor() as i64 - 1..((x1 + far - front) / step).ceil() as i64 + 1 };
            let lines = ends.filter_map(|i| leaning(front + (i as f64 + 0.5) * step, half, y, &sheet)).filter(|q| near.iter().all(|k| area(q) - over(q, k) > 0.3));
            if w.flat {
                let face = Face::Flat { from: at(x0).0, to: at(x1).0 };
                for q in lines {
                    let l = Loop::poly(&q.iter().map(|p| [p[0] - x0, p[1]]).collect::<Vec<P2>>());
                    let line = Node::Place { item: Box::new(prism(Axis::Z, -deep, deep + PAST, l)), m: face.frame(0.0, 0.0) };
                    let kept: Vec<Node> = near.iter().filter(|k| over(&q, k) > 0.0).map(|k| self.plug(k, deep)).collect();
                    out.push(if kept.is_empty() { line } else { cut(line, kept) });
                }
                continue;
            }
            let all: Vec<Node> = lines.flat_map(|q| blocks(&q, &at, deep)).collect();
            if all.is_empty() {
                continue;
            }
            let [z0, z1] = field;
            let skin = if ring { self.hoop(field, deep) } else { prism(Axis::Z, z0, z1 - z0, self.path.band(x0, x1, deep, PAST)) };
            let lines = Node::Common { a: Box::new(skin), b: Box::new(fuse(all)) };
            // A ring goes round once, so one copy of each will do.
            let kept: Vec<Node> = near.iter().filter(|k| k[1][0] < z1 && k[1][1] > z0 && (!ring || (0.0..long).contains(&((k[0][0] + k[0][1]) / 2.0)))).map(|k| self.plug(k, deep)).collect();
            out.push(if kept.is_empty() { lines } else { cut(lines, kept) });
        }
        out
    }

    /// The skin all the way round.
    fn hoop(&self, z: P2, deep: f64) -> Node {
        Node::Prism { axis: Axis::Z, at: z[0], h: z[1] - z[0], loops: vec![self.shape.outline(-PAST), self.shape.outline(deep)] }
    }

    fn bands(&self, s: f64, deep: f64, field: P2) -> Vec<Node> {
        let [lo, hi] = self.z;
        let n = ((hi - lo) / s).round().max(1.0);
        let step = (hi - lo) / n;
        let flat = (0.12 * step).clamp(0.2, 1.0);
        // Grooves this close must not run into each other.
        let deep = deep.min(0.46 * step - flat - 0.3).max(0.2);
        let up = flat + deep + 0.3;
        // One solid with a waist at every groove. The strip around it, less that, is the grooves.
        let mut waist = vec![(-0.3, lo - 2.0)];
        for v in (0..n as usize).map(|i| lo + (i as f64 + 0.5) * step) {
            waist.extend([(-0.3, v - up), (deep, v - flat), (deep, v + flat), (-0.3, v + up)]);
        }
        waist.push((-0.3, hi + 2.0));
        // Only what this part needs.
        let first = waist.iter().rposition(|w| w.0 < 0.0 && w.1 < field[0]).unwrap_or(0);
        let last = waist.iter().position(|w| w.0 < 0.0 && w.1 > field[1]).unwrap_or(waist.len() - 1);
        if last - first < 3 {
            return vec![];
        }
        let mut tools = vec![self.shape.solid(&waist[first..=last])];
        tools.extend(self.keep.iter().filter(|k| k[1][0] < field[1] && k[1][1] > field[0]).map(|k| self.plug(k, deep)));
        vec![cut(prism(Axis::Z, field[0], field[1] - field[0], self.shape.outline(-PAST)), tools)]
    }

    /// The wall in stretches, without those that stay plain all the way up.
    fn stretches(&self, field: P2) -> Vec<Stretch> {
        let long = self.path.long;
        let flats = self.path.flats(10.0);
        let bare: Vec<P2> = self.keep.iter().filter(|k| k[1][0] <= field[0] && k[1][1] >= field[1]).map(|k| k[0]).collect();
        let mut all = vec![];
        for (i, f) in flats.iter().enumerate() {
            all.push(Stretch { u: [f[0] + 0.5, f[1] - 0.5], flat: true });
            let next = flats.get(i + 1).map_or(flats[0][0] + long, |n| n[0]);
            all.push(Stretch { u: [f[1] - 1.0, next + 1.0], flat: false });
        }
        if flats.is_empty() {
            let from = bare.first().map_or(0.0, |b| b[1]);
            all.push(Stretch { u: [from, from + long], flat: false });
        }
        for b in bare {
            all = all
                .into_iter()
                .flat_map(|s| {
                    let mut left = vec![s.u];
                    for by in [-long, 0.0, long] {
                        left = left.into_iter().flat_map(|r| [[r[0], r[1].min(b[0] + by)], [r[0].max(b[1] + by), r[1]]]).filter(|r| r[1] - r[0] > 0.3).collect();
                    }
                    left.into_iter().map(move |u| Stretch { u, flat: s.flat })
                })
                .collect();
        }
        all
    }

    fn pieces(&self, t: &Texture, s: f64, deep: f64, show: P2, field: P2) -> Vec<Node> {
        let (long, g) = (self.path.long, Texture::ground(s));
        let ([du, dv], cell) = t.cell(s);
        let (step, front) = (self.step(du), self.front());
        let all = self.stretches(field);
        let mut holes: Vec<Vec<Loop>> = all.iter().map(|_| vec![]).collect();
        let mut stand: Vec<Vec<Node>> = all.iter().map(|_| vec![]).collect();
        let (mid, half) = ((self.z[0] + self.z[1]) / 2.0, (self.z[1] - self.z[0]) / 2.0);
        let nv = (half / dv).ceil() as i64 + 1;
        // Pieces keep off the plain edges, and run on across the seam.
        let end = |k: usize| if field[k] == show[k] { [g, -g][k] } else { [0.5, -0.5][k] };
        let room = [field[0] + end(0), field[1] + end(1)];
        for i in 0..(long / step).round() as i64 {
            for j in -nv..=nv {
                for q in &cell {
                    let v = q.iter().map(|p| p[1]).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
                    let by = mid + j as f64 * dv;
                    if v.1 + by < room[0] || v.0 + by > room[1] {
                        continue;
                    }
                    let q: Vec<P2> = q.iter().map(|p| [front + i as f64 * step + p[0] * step / du, p[1] + by]).collect();
                    let c = q.iter().map(|p| p[0]).sum::<f64>() / q.len() as f64;
                    let lap = (c / long).floor() * long;
                    let q: Vec<P2> = q.iter().map(|p| [p[0] - lap, p[1]]).collect();
                    let sheet = |a: f64, b: f64, z: P2| [[a, z[0]], [b, z[0]], [b, z[1]], [a, z[1]]];
                    let q = self.keep.iter().map(|k| self.near(k, c - lap)).fold(clip(q, &sheet(-long, 2.0 * long, room), 0.0), |q, k| outside(q, &sheet(k[0][0], k[0][1], k[1]), g));
                    let Some(q) = tidy(q) else { continue };
                    // Next to the seam, only what is left on this part counts.
                    if tidy(clip(q.clone(), &sheet(-long, 2.0 * long, show), 0.0)).is_none() {
                        continue;
                    }
                    let (a, b) = q.iter().map(|p| p[0]).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
                    let mut made = None;
                    for (n, w) in all.iter().enumerate() {
                        for by in [-long, 0.0, long] {
                            let [x0, x1] = w.u;
                            if a + by > x1 || b + by < x0 {
                                continue;
                            }
                            if w.flat && a + by > x0 + 0.3 && b + by < x1 - 0.3 {
                                holes[n].push(Loop::poly(&q.iter().map(|p| [p[0] + by - x0, p[1]]).collect::<Vec<P2>>()));
                            } else {
                                stand[n].extend(made.get_or_insert_with(|| blocks(&q, &|u| self.path.at(u), deep)).iter().cloned());
                            }
                        }
                    }
                }
            }
        }
        let mut out = vec![];
        for ((w, holes), mut tools) in all.iter().zip(holes).zip(stand) {
            let ([x0, x1], [z0, z1]) = (w.u, field);
            for k in &self.keep {
                for by in [-long, 0.0, long] {
                    let k = [[k[0][0] + by, k[0][1] + by], k[1]];
                    if k[0][0] < x1 - 0.01 && k[0][1] > x0 + 0.01 && k[1][0] < z1 && k[1][1] > z0 {
                        tools.push(self.plug(&k, deep));
                    }
                }
            }
            let sheet = if w.flat {
                let mut loops = vec![Loop::poly(&[[0.0, z0], [x1 - x0, z0], [x1 - x0, z1], [0.0, z1]])];
                loops.extend(holes);
                let face = Face::Flat { from: self.path.at(x0).0, to: self.path.at(x1).0 };
                Node::Place { item: Box::new(Node::Prism { axis: Axis::Z, at: -deep, h: deep + PAST, loops }), m: face.frame(0.0, 0.0) }
            } else if x1 - x0 > long - 1e-6 {
                self.hoop(field, deep)
            } else {
                prism(Axis::Z, z0, z1 - z0, self.path.band(x0, x1, deep, PAST))
            };
            out.push(if tools.is_empty() { sheet } else { cut(sheet, tools) });
        }
        out
    }

    /// Pieces it takes over this height, counted as pieces on a flat side.
    fn count(&self, t: &Texture, s: f64, high: f64) -> f64 {
        if t.lines() {
            return 0.0;
        }
        let (c, l) = t.cell(s);
        let flats = self.path.flats(10.0);
        let flat: f64 = flats.iter().map(|f| f[1] - f[0]).sum();
        // Those that reach over the end of a flat side count as curved too.
        let curved = (self.path.long - flat + flats.len() as f64 * c[0]).min(self.path.long);
        high * (self.path.long - curved + curved * CURVED) / (c[0] * c[1]) * l.len() as f64
    }
}

/// What to cut from a box, then from its lid, which is flat on top at `h`. The
/// same texture on both is one pattern all the way round, on over the seam,
/// and over the top. Two different ones each keep a plain edge at the seam.
/// `walls` is how thick the box and the lid are.
pub fn wrap(looks: [&Texture; 2], w: &Wrap, top: Option<Patch>, h: f64, walls: P2, notes: &mut Vec<Note>) -> [Vec<Node>; 2] {
    let [base, lid] = looks;
    let ([lo, hi], split) = (w.z, w.split);
    let over = |w: &Wrap, t: &Texture, s: f64, deep: f64| {
        let Some(p) = top.clone() else { return vec![] };
        // Drawn on a wall that faces the front, then laid down on the top. The
        // spacing is what fits around the sides, so the two line up in front.
        let du = t.repeat(s);
        // Slanted lines carry on from the front, around the bevel.
        let on = if t.kind == "diagonal" { h - 0.59 + w.shape.d / 2.0 - (w.z[0] + w.z[1]) / 2.0 } else { 0.0 };
        let flat = t.patch(&Patch { meet: Some(on), ..p }, s * w.step(du) / du, deep);
        flat.into_iter().map(|n| Node::Place { item: Box::new(n), m: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, h] }).collect::<Vec<_>>()
    };
    let more = |t: &Texture, s: f64| top.as_ref().map_or(0.0, |p| t.count(p, s));
    if base == lid {
        if !base.on() {
            return [vec![], vec![]];
        }
        let Some(deep) = base.deep(walls[0].min(walls[1]), notes) else { return [vec![], vec![]] };
        let s = base.spacing(|s| w.count(base, s, split - lo).max(w.count(base, s, hi - split) + more(base, s)), notes);
        let mut above = w.part(base, s, deep, [split, hi], [split - PAST, hi]);
        above.extend(over(w, base, s, deep));
        return [w.part(base, s, deep, [lo, split], [lo, split + PAST]), above].map(pattern);
    }
    let mut own = |t: &Texture, z: P2, wall: f64, name: &str, count: &dyn Fn(f64) -> f64| {
        let mut said = vec![];
        let got = if t.on() { t.deep(wall, &mut said).map(|deep| (t.spacing(|s| w.count(t, s, z[1] - z[0]) + count(s), &mut said), deep)) } else { None };
        notes.extend(said.into_iter().map(|n| Note { text: n.text.replacen("The texture", name, 1), ..n }));
        got.map(|(s, deep)| (Wrap { path: w.path, shape: w.shape, z, split, keep: w.keep.clone() }, s, deep))
    };
    let below = own(base, [lo, split - SEAM], walls[0], "The texture on the base", &|_| 0.0).map_or(vec![], |(w, s, deep)| w.part(base, s, deep, w.z, w.z));
    let above = own(lid, [split + SEAM, hi], walls[1], "The texture on the lid", &|s| more(lid, s)).map_or(vec![], |(w, s, deep)| {
        let mut all = w.part(lid, s, deep, w.z, w.z);
        all.extend(over(&w, lid, s, deep));
        all
    });
    [below, above].map(pattern)
}

fn pattern(all: Vec<Node>) -> Vec<Node> {
    all.into_iter().map(|n| mark("pattern", n)).collect()
}

/// One piece around a curve or over a joint, as blocks that face straight out.
/// `at` gives the wall this far along, and the way it faces.
fn blocks(q: &[P2], at: &dyn Fn(f64) -> (P2, f64), deep: f64) -> Vec<Node> {
    let (a, b) = q.iter().map(|p| p[0]).fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
    let turned = |u: f64| at(u).1;
    let off = |u: f64, out: f64| {
        let (p, t) = at(u);
        [p[0] + out * t.cos(), p[1] + out * t.sin()]
    };
    let n = ((turned(b) - turned(a)) / TURN).ceil().max(1.0);
    // Where it has turned by this much.
    let when = |t: f64| {
        let (mut lo, mut hi) = (a, b);
        for _ in 0..40 {
            let m = (lo + hi) / 2.0;
            if turned(m) < t { lo = m } else { hi = m }
        }
        hi
    };
    let mut stops = vec![a - 1.0];
    stops.extend((1..n as usize).map(|i| when(turned(a) + (turned(b) - turned(a)) * i as f64 / n)));
    stops.push(b + 1.0);
    let block = |w: &[f64]| {
        // Blocks of one piece overlap a little, so nothing is cut between them.
        let (a, b) = ((w[0] - 0.15).max(a), (w[1] + 0.15).min(b));
        let q = clip(q.to_vec(), &[[a, -1e4], [b, -1e4], [b, 1e4], [a, 1e4]], 0.0);
        if q.len() < 3 || area(&q) < 0.01 {
            return None;
        }
        let t = (turned(a) + turned(b)) / 2.0;
        let ((o, _), (sin, cos)) = (at((a + b) / 2.0), t.sin_cos());
        let along = |p: P2| (p[1] - o[1]) * cos - (p[0] - o[0]) * sin;
        let out = |p: P2| (p[0] - o[0]) * cos + (p[1] - o[1]) * sin;
        let mut pts: Vec<P2> = vec![];
        for (i, p) in q.iter().enumerate() {
            let r = q[(i + 1) % q.len()];
            // A slanted edge bends with the wall.
            let bend = if (r[1] - p[1]).abs() < 1e-6 { 1.0 } else { ((turned(r[0]) - turned(p[0])).abs() / 0.45).ceil().max(1.0) };
            for k in 0..bend as usize {
                let f = k as f64 / bend;
                let m = [p[0] + (r[0] - p[0]) * f, p[1] + (r[1] - p[1]) * f];
                let m = [along(at(m[0]).0), m[1]];
                if pts.last().is_none_or(|l| (l[0] - m[0]).hypot(l[1] - m[1]) > 0.01) {
                    pts.push(m);
                }
            }
        }
        while pts.len() > 3 && (pts[0][0] - pts[pts.len() - 1][0]).hypot(pts[0][1] - pts[pts.len() - 1][1]) <= 0.01 {
            pts.pop();
        }
        if pts.len() < 3 || area(&pts) < 0.01 {
            return None;
        }
        let reach = (0..=8).map(|i| a + (b - a) * i as f64 / 8.0).flat_map(|u| [off(u, -deep), off(u, PAST)]).map(out);
        let (lo, hi) = reach.fold((f64::MAX, f64::MIN), |m, v| (m.0.min(v), m.1.max(v)));
        Some(Node::Place { item: Box::new(prism(Axis::Z, lo - 0.3, hi - lo + 0.6, Loop::poly(&pts))), m: facing(o, t) })
    };
    stops.windows(2).filter_map(block).collect()
}

/// Placement of something drawn flat on a wall at p that faces this way.
fn facing(p: P2, a: f64) -> [f64; 12] {
    let (s, c) = a.sin_cos();
    [-s, 0.0, c, p[0], c, 0.0, s, p[1], 0.0, 1.0, 0.0, 0.0]
}

/// Section of an upright groove, and half its width where it is widest.
fn groove(step: f64, deep: f64) -> (Loop, f64) {
    let half = (0.25 * step).clamp(0.4, 2.5);
    // Wider at the surface, so nothing overhangs and the nozzle gets in.
    let top = half + 0.8 * deep + 0.24;
    (Loop::poly(&[[top, 0.3], [-top, 0.3], [-half, -deep], [half, -deep]]), top)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIECES: [&str; 12] = ["diamond", "hex", "triangle", "square", "brick", "herring", "weave", "chevron", "cubes", "tread", "pills", "studs"];

    #[test]
    fn pieces_stay_apart_and_inside() {
        for kind in PIECES {
            for s in [3.0, 5.0, 8.0, 15.0] {
                let t = Texture { kind: kind.into(), size: s, depth: 0.5 };
                let field = vec![[0.0, 0.0], [70.0, 0.0], [70.0, 60.0], [40.0, 60.0], [0.0, 20.0]];
                let n = t.patch(&Patch::new(Face::Flat { from: [0.0; 2], to: [70.0, 0.0] }, field.clone()), s, 0.5);
                let Node::Place { item, .. } = &n[0] else { panic!() };
                let Node::Prism { loops, .. } = &**item else { panic!() };
                assert!(loops.len() > 5, "{kind} {s}: {}", loops.len());
                let pts = |l: &Loop| std::iter::once(l.start).chain(l.segs.iter().map(|s| match s { Seg::Line(p) | Seg::Arc(_, p) => *p })).collect::<Vec<P2>>();
                let all: Vec<Vec<P2>> = loops[1..].iter().map(pts).collect();
                for (i, a) in all.iter().enumerate() {
                    assert!(clip(a.clone(), &field, 0.5).len() >= 3);
                    assert!((area(&clip(a.clone(), &field, 0.5)) - area(a)).abs() < 1e-6, "{kind} {s} leaves the field");
                    for b in &all[..i] {
                        assert!(clip(a.clone(), b, -0.3).is_empty(), "{kind} {s}: two pieces nearly touch");
                    }
                }
            }
        }
    }

    #[test]
    fn a_pattern_fills_a_round_front_but_for_what_is_kept() {
        let (disc, plate) = (Shape::new("round", 100.0, 100.0, 0.0), Shape::new("rect", 40.0, 14.0, 2.0));
        for kind in PIECES {
            let t = Texture { kind: kind.into(), ..Texture::default() };
            let p = Patch { face: Face::Flat { from: [-50.0, 0.0], to: [50.0, 0.0] }, area: disc.hull(0.0), rim: Some(disc.outline(0.0)), keep: vec![Keep::new(&plate, [0.0; 2])], meet: None };
            let n = t.patch(&p, 6.0, 0.5);
            let Node::Place { item, .. } = &n[0] else { panic!() };
            let Node::Cut { base, .. } = &**item else { panic!() };
            let Node::Prism { loops, .. } = &**base else { panic!() };
            let all: Vec<Vec<P2>> = loops[1..].iter().map(|l| std::iter::once(l.start).chain(l.segs.iter().map(|s| match s { Seg::Line(p) | Seg::Arc(_, p) => *p })).collect()).collect();
            assert!(all.iter().all(|a| clip(a.clone(), &plate.hull(0.0), -0.5).is_empty()), "{kind} runs into what is kept");
            assert!(all.iter().flatten().all(|q| q[0].hypot(q[1]) < 49.3), "{kind} leaves the front");
            // Something stands near the edge all the way round, and near the plate.
            for i in 0..24 {
                let (y, x) = (i as f64 * PI / 12.0).sin_cos();
                assert!(all.iter().flatten().any(|q| (q[0] - 46.0 * x).hypot(q[1] - 46.0 * y) < 6.0), "{kind} is bare at {i}");
            }
            assert!(all.iter().flatten().any(|q| q[0].abs() < 10.0 && q[1].abs() < 15.0), "{kind} is bare by the plate");
        }
    }

    #[test]
    fn a_thin_wall_gets_a_shallow_pattern_or_none() {
        let p = || [Patch::whole(Face::Flat { from: [0.0; 2], to: [60.0, 0.0] }, 1.0, 0.0, 40.0)];
        let t = Texture { kind: "diamond".into(), depth: 1.0, ..Texture::default() };
        let mut n = vec![];
        assert_eq!(t.cut(&p(), 0.8, &mut n).len(), 0);
        assert_eq!((n.len(), n[0].level), (1, "warn"));
        assert_eq!(t.cut(&p(), 1.2, &mut n).len(), 1);
        assert!(n[1].text.contains("0.5 mm"), "{}", n[1].text);
    }
}
