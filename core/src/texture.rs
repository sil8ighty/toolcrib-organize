//! Patterns pressed into outside walls. The wall keeps its outside size: what
//! stands out is the wall itself, and the ground between is cut away.

use crate::recipe::*;
use crate::shape::{Face, Shape};
use crate::units::both;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Wall that must stay behind the pattern.
const BEHIND: f64 = 0.7;
/// Raised pieces one part may have before the pattern gets coarser. Many
/// thousands would take the CAD engine minutes.
const MOST: f64 = 640.0;
/// A piece on a curve costs as much time as this many on a flat side.
const CURVED: f64 = 2.6;

pub const KINDS: [(&str, &str); 8] = [
    ("none", "None"),
    ("ribs", "Ribs"),
    ("bands", "Bands"),
    ("diamond", "Diamond"),
    ("hex", "Hexagon"),
    ("brick", "Bricks"),
    ("tread", "Tread"),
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

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Texture {
    /// "none", "ribs", "bands", "diamond", "hex", "brick", "tread" or "studs"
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
pub struct Patch {
    pub face: Face,
    pub area: Vec<P2>,
    /// The true outline, when it has curves. It may run past the area where something is kept.
    pub rim: Option<Loop>,
    /// Places inside that stay plain.
    pub keep: Vec<Keep>,
}

/// A convex place without texture, as points and as its true outline.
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
        Patch { face, area, rim: None, keep: vec![] }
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
        self.kind == "ribs" || self.kind == "bands"
    }
    /// Width of the ground between pieces of this size.
    fn ground(s: f64) -> f64 {
        (0.2 * s).clamp(0.8, 1.6)
    }

    /// One repeat of the pattern: its size, and the pieces in it.
    fn cell(&self, s: f64) -> (P2, Vec<Vec<P2>>) {
        let g = Self::ground(s);
        let ring = |r: f64, n: usize, from: f64, by: P2| (0..n).map(|i| from + 2.0 * PI * i as f64 / n as f64).map(|a| [by[0] + r * a.cos(), by[1] + r * a.sin()]).collect::<Vec<P2>>();
        match self.kind.as_str() {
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
        let asked = if self.depth.is_finite() { self.depth.clamp(0.2, 1.5) } else { 0.5 };
        let deep = asked.min(wall - BEHIND);
        if deep < 0.2 {
            notes.push(warn(format!("The texture needs walls at least {} thick.", both(BEHIND + 0.3))));
            return vec![];
        }
        if deep + 0.01 < asked {
            notes.push(info(format!("The texture is {} deep, the most for walls this thick.", both(deep))));
        }
        let size = if self.size.is_finite() { self.size.clamp(3.0, 40.0) } else { 6.0 };
        let mut s = size;
        let high = |p: &Patch| p.lim(1).1 - p.lim(1).0;
        let good: Vec<&Patch> = patches.iter().filter(|p| area(&p.area) > 40.0 && high(p) > 4.0).collect();
        if good.is_empty() {
            notes.push(info("There is no side with room for the texture."));
            return vec![];
        }
        if !self.lines() {
            let count = |s: f64| {
                let (c, l) = self.cell(s);
                good.iter().map(|p| area(&p.area) * if matches!(p.face, Face::Round { .. }) { CURVED } else { 1.0 }).sum::<f64>() / (c[0] * c[1]) * l.len() as f64
            };
            while count(s) > MOST {
                s *= 1.04;
            }
            if s > size * 1.02 {
                notes.push(info(format!("The texture repeats every {}, the finest for a part this big.", both(s))));
            }
        }
        good.iter().flat_map(|p| self.patch(p, s, deep)).collect()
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
            let step = (u1 - u0) / n;
            let half = (0.25 * step).clamp(0.4, 2.5);
            // Wider at the surface, so nothing overhangs and the nozzle gets in.
            let l = Loop::poly(&[[half + 0.8 * deep + 0.24, 0.3], [-half - 0.8 * deep - 0.24, 0.3], [-half, -deep], [half, -deep]]);
            return (0..n as usize)
                .map(|i| u0 + (i as f64 + 0.5) * step)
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
            Face::Round { c, r, .. } => {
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
                let ring = if whole {
                    Node::Turn { x: c[0], y: c[1], outline: Loop::poly(&[[r - deep, v0], [r + 1.0, v0], [r + 1.0, v1], [r - deep, v1]]) }
                } else {
                    let Face::Round { a, .. } = p.face else { unreachable!() };
                    let on = |r: f64, u: f64| {
                        let t = a[0] + u / p_radius(&p.face);
                        [c[0] + r * t.cos(), c[1] + r * t.sin()]
                    };
                    let (i, o, m) = (r - deep, r + 1.0, (u0 + u1) / 2.0);
                    prism(Axis::Z, v0, v1 - v0, Loop { start: on(i, u0), segs: vec![Seg::Line(on(o, u0)), Seg::Arc(on(o, m), on(o, u1)), Seg::Line(on(i, u1)), Seg::Arc(on(i, m), on(i, u0))] })
                };
                vec![cut(ring, stand)]
            }
        }
    }
}

fn p_radius(f: &Face) -> f64 {
    match f {
        Face::Round { r, .. } => *r,
        _ => 1.0,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    const PIECES: [&str; 5] = ["diamond", "hex", "brick", "tread", "studs"];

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
            let p = Patch { face: Face::Flat { from: [-50.0, 0.0], to: [50.0, 0.0] }, area: disc.hull(0.0), rim: Some(disc.outline(0.0)), keep: vec![Keep::new(&plate, [0.0; 2])] };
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
