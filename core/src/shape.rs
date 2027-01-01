//! Outlines a box can have. Each is a few circles of one size with straight
//! lines around them, so walls, steps and bevels all come from the same shape.

use crate::colors::mark;
use crate::recipe::*;
use crate::text::Text;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// How much narrower a side at 30 degrees from upright gets over its height.
const TAN30: f64 = 0.577_350_269_189_625_8;

/// Every outline: its name, and the depth for each unit of width that makes it regular.
pub const KINDS: [(&str, &str, f64); 7] = [
    ("round", "Round", 1.0),
    ("oval", "Oval", 0.65),
    ("rect", "Rectangle", 0.8),
    ("hexagon", "Hexagon", 0.866_025_403_784_438_6),
    ("octagon", "Octagon", 1.0),
    ("half", "Half hexagon", 0.433_012_701_892_219_3),
    ("triangle", "Triangle", 0.866_025_403_784_438_6),
];

#[derive(Clone, Debug)]
pub struct Shape {
    /// "round", "oval", "hexagon", "octagon", "triangle", "half" or "rect"
    pub kind: String,
    pub w: f64,
    pub d: f64,
    pub r: f64,
}

#[derive(Clone, Copy, Debug)]
struct Corner {
    c: P2,
    r: f64,
    a: [f64; 2],
}

/// A piece of the outside to put a texture or letters on, walked anticlockwise.
#[derive(Clone, Copy, Debug)]
pub enum Face {
    Flat { from: P2, to: P2 },
    Round { c: P2, r: f64, a: [f64; 2] },
}

/// Where a neighbor goes: how far over, and whether it is turned half around.
pub type Next = ([f64; 2], bool);

fn at(c: P2, r: f64, a: f64) -> P2 {
    [c[0] + r * a.cos(), c[1] + r * a.sin()]
}

impl Shape {
    /// Sizes are held to what the shape can be. Round ones take the smaller side.
    pub fn new(kind: &str, w: f64, d: f64, r: f64) -> Shape {
        let small = w.min(d);
        let (w, d, r) = match kind {
            "round" => (small, small, small / 2.0),
            "oval" => (w.min(2.2 * d), d.min(2.2 * w), 0.0),
            // The flats in front and back stay at least a fifth of the width.
            "hexagon" => (w, d.min(0.8 * w / TAN30), r),
            "half" => (w, d.min(0.35 * w / TAN30), r),
            "triangle" => (w, d.clamp(0.5 * w, 1.6 * w), r),
            _ => (w, d, r),
        };
        let most = match kind {
            "triangle" => 0.12,
            "octagon" => 0.2,
            // Any rounder and the front of the deepest hexagon has no length left.
            "hexagon" => 0.23,
            "half" => 0.24,
            _ => 0.499,
        } * w.min(d);
        let r = if kind == "round" { r } else { r.clamp(0.6, most.max(0.6)) };
        Shape { kind: kind.into(), w, d, r }
    }

    /// Corners of the polygon the circles stand on.
    fn posts(&self) -> Vec<P2> {
        let (x, y) = (self.w / 2.0 - self.r, self.d / 2.0 - self.r);
        match self.kind.as_str() {
            "hexagon" => {
                let f = x - y * TAN30;
                vec![[-f, -y], [f, -y], [x, 0.0], [f, y], [-f, y], [-x, 0.0]]
            }
            "octagon" => {
                let c = (1.0 - 0.5f64.sqrt()) * 2.0 * x.min(y);
                vec![[c - x, -y], [x - c, -y], [x, c - y], [x, y - c], [x - c, y], [c - x, y], [-x, y - c], [-x, c - y]]
            }
            "triangle" => vec![[-x, -y], [x, -y], [0.0, y]],
            // Half a hexagon, long side at the back.
            "half" => {
                let f = x - 2.0 * y * TAN30;
                vec![[-f, -y], [f, -y], [x, y], [-x, y]]
            }
            _ => vec![[-x, -y], [x, -y], [x, y], [-x, y]],
        }
    }

    /// The outline this far inside, as circles in order.
    fn corners(&self, k: f64) -> Vec<Corner> {
        let quarter = |c: P2, r: f64, mid: f64, half: f64| Corner { c, r, a: [mid - half, mid + half] };
        if self.kind == "round" {
            return (0..4).map(|i| quarter([0.0; 2], self.r - k, (i as f64 - 1.0) * FRAC_PI_2, FRAC_PI_4)).collect();
        }
        if self.kind == "oval" {
            // Two flat arcs and two tight ones that meet without a corner.
            let (a, b) = (self.w.max(self.d) / 2.0, self.w.min(self.d) / 2.0);
            let (s, c) = (PI / 3.0).sin_cos();
            let more = (a - b) / (s + c - 1.0);
            let tight = b - more * (1.0 - s);
            let (e, g) = (a - tight, tight + more - b);
            let wide = self.w >= self.d;
            return (0..4)
                .map(|i| {
                    let mid = (i as f64 - 1.0) * FRAC_PI_2;
                    let end = (i % 2 == 1) == wide;
                    let sign = if i == 0 || i == 3 { -1.0 } else { 1.0 };
                    let out = if end { sign * e } else { -sign * g };
                    let c = if i % 2 == 1 { [out, 0.0] } else { [0.0, out] };
                    if end { quarter(c, tight - k, mid, PI / 3.0) } else { quarter(c, tight + more - k, mid, PI / 6.0) }
                })
                .collect();
        }
        // Past the corner's own radius the sides carry on in, with a small corner.
        let q = (k - (self.r - 0.5).max(0.0)).max(0.0);
        let p = self.posts();
        let n = p.len();
        let side = |i: usize| {
            let (a, b) = (p[i % n], p[(i + 1) % n]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            (a, u)
        };
        (0..n)
            .map(|i| {
                let ((a, u), (b, v)) = (side(i + n - 1), side(i));
                let (from, to) = ((-u[0]).atan2(u[1]), (-v[0]).atan2(v[1]));
                let to = if to < from { to + 2.0 * PI } else { to };
                // Where the two sides meet once both have moved in by q.
                let (a, b) = ([a[0] - q * u[1], a[1] + q * u[0]], [b[0] - q * v[1], b[1] + q * v[0]]);
                let cross = u[0] * v[1] - u[1] * v[0];
                let t = ((b[0] - a[0]) * v[1] - (b[1] - a[1]) * v[0]) / cross;
                Corner { c: [a[0] + t * u[0], a[1] + t * u[1]], r: self.r - k + q, a: [from, to] }
            })
            .collect()
    }

    pub fn outline(&self, k: f64) -> Loop {
        let all = self.corners(k);
        let mut l = Loop { start: at(all[0].c, all[0].r, all[0].a[0]), segs: vec![] };
        let mut now = l.start;
        for c in &all {
            let a = at(c.c, c.r, c.a[0]);
            if (a[0] - now[0]).hypot(a[1] - now[1]) > 1e-6 {
                l.segs.push(Seg::Line(a));
            }
            now = at(c.c, c.r, c.a[1]);
            l.segs.push(Seg::Arc(at(c.c, c.r, (c.a[0] + c.a[1]) / 2.0), now));
        }
        let gap = (now[0] - l.start[0]).hypot(now[1] - l.start[1]);
        // End exactly where it began.
        if gap < 1e-6
            && let Some(Seg::Arc(_, p)) = l.segs.last_mut()
        {
            *p = l.start;
        }
        l
    }

    /// The same outline as close-set points, counterclockwise.
    pub fn hull(&self, k: f64) -> Vec<P2> {
        self.corners(k)
            .iter()
            .flat_map(|c| {
                let n = ((c.a[1] - c.a[0]) / 0.07).ceil().max(1.0) as usize;
                (0..=n).map(|i| at(c.c, c.r, c.a[0] + (c.a[1] - c.a[0]) * i as f64 / n as f64)).collect::<Vec<_>>()
            })
            .collect()
    }

    /// Solid through the outline at several insets and heights.
    pub fn solid(&self, secs: &[(f64, f64)]) -> Node {
        if self.kind == "rect" {
            let secs = secs.iter().map(|&(k, z)| sec(self.w - 2.0 * k, self.d - 2.0 * k, (self.r - k).max(0.5), z)).collect();
            return Node::Stack { x: 0.0, y: 0.0, secs };
        }
        Node::Loft { secs: secs.iter().map(|&(k, z)| (z, self.outline(k))).collect() }
    }

    /// Radius of the biggest circle about the middle that stays inside.
    pub fn inner(&self) -> f64 {
        let c = self.corners(0.0);
        let mut r = f64::MAX;
        for a in &c {
            let n = a.a[1];
            r = r.min(a.c[0] * n.cos() + a.c[1] * n.sin() + a.r);
            // The nearest point of an arc is on the line from the middle through its centre.
            let mid = (a.a[0] + a.a[1]) / 2.0;
            r = r.min(at(a.c, a.r, mid)[0].hypot(at(a.c, a.r, mid)[1]));
        }
        r
    }

    /// Radius that takes in the whole outline.
    pub fn outer(&self) -> f64 {
        self.corners(0.0).iter().map(|c| c.c[0].hypot(c.c[1]) + c.r).fold(0.0, f64::max)
    }

    /// How far right the outline reaches at this height on the page, or below 0 when it doesn't.
    pub fn half(&self, y: f64, k: f64) -> f64 {
        let c = self.corners(k);
        let mut x = -1.0f64;
        for (i, a) in c.iter().enumerate() {
            let s = (y - a.c[1]) / a.r;
            if s.abs() <= 1.0 {
                let ang = s.asin();
                if (a.a[0] - 1e-9..=a.a[1] + 1e-9).contains(&ang) || (a.a[0] - 1e-9..=a.a[1] + 1e-9).contains(&(ang + 2.0 * PI)) {
                    x = x.max(a.c[0] + a.r * ang.cos());
                }
            }
            let b = &c[(i + 1) % c.len()];
            let (p, q) = (at(a.c, a.r, a.a[1]), at(b.c, b.r, b.a[0]));
            if (q[1] - p[1]).abs() > 1e-9 && (p[1].min(q[1])..=p[1].max(q[1])).contains(&y) {
                x = x.max(p[0] + (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1]));
            } else if (y - p[1]).abs() < 1e-9 && (q[1] - p[1]).abs() < 1e-9 {
                x = x.max(p[0]).max(q[0]);
            }
        }
        x
    }

    /// Half the width still there this far in from the front, or from the back.
    pub fn chord(&self, back: bool, deep: f64) -> f64 {
        let y = self.d / 2.0 - deep;
        self.half(if back { y } else { -y }, 0.0)
    }

    /// Sides wide enough to show something.
    pub fn faces(&self) -> Vec<Face> {
        if self.kind == "round" {
            // Starts and ends at the back.
            return vec![Face::Round { c: [0.0; 2], r: self.r, a: [-1.5 * PI, FRAC_PI_2] }];
        }
        let c = self.corners(0.0);
        let mut out = vec![];
        for (i, a) in c.iter().enumerate() {
            if a.r >= 12.0 && a.r * (a.a[1] - a.a[0]) > 8.0 {
                out.push(Face::Round { c: a.c, r: a.r, a: a.a });
            }
            let b = &c[(i + 1) % c.len()];
            let (from, to) = (at(a.c, a.r, a.a[1]), at(b.c, b.r, b.a[0]));
            if (to[0] - from[0]).hypot(to[1] - from[1]) > 8.0 {
                out.push(Face::Flat { from, to });
            }
        }
        out
    }

    /// The side that faces the front.
    pub fn front(&self) -> Option<Face> {
        self.faces().into_iter().find(|f| f.looks()[1] < -0.99)
    }

    /// Where neighbors stand when the shapes are pushed together, this far apart.
    pub fn nest(&self, gap: f64) -> Vec<Next> {
        let (w, d) = (self.w + gap, self.d + gap);
        let pair = |v: Vec<P2>| v.into_iter().flat_map(|p| [(p, false), ([-p[0], -p[1]], false)]).collect::<Vec<_>>();
        match self.kind.as_str() {
            "round" => {
                let x = w * 3f64.sqrt() / 2.0;
                pair(vec![[0.0, d], [x, d / 2.0], [x, -d / 2.0]])
            }
            "oval" => {
                // Two of a shape keep `gap` when the step between them ends on
                // the same shape twice as big, and that much further out.
                let x = w / 2.0;
                let y = self
                    .corners(0.0)
                    .iter()
                    .filter_map(|c| {
                        let (o, r) = ([2.0 * c.c[0], 2.0 * c.c[1]], 2.0 * c.r + gap);
                        let t = ((x - o[0]) / r).clamp(-1.0, 1.0).acos();
                        (c.a[0] - 1e-9..=c.a[1] + 1e-9).contains(&t).then(|| o[1] + r * t.sin())
                    })
                    .fold(d / 2.0, f64::max);
                pair(vec![[w, 0.0], [w / 2.0, y], [w / 2.0, -y]])
            }
            "hexagon" => {
                // Center to center across a slanted side.
                let x = self.w - 2.0 * self.r + (2.0 * self.r + gap) / (PI / 6.0).cos() - d / 2.0 * TAN30;
                pair(vec![[0.0, d], [x, d / 2.0], [x, -d / 2.0]])
            }
            "triangle" => {
                let (x, y) = (self.w / 2.0 - self.r, self.d - 2.0 * self.r);
                // Turned about the middle of each side, and pushed out by the round and the gap.
                let l = x.hypot(y);
                let n = [y / l, x / l];
                let far = 2.0 * self.r + gap;
                vec![([0.0, -d], true), ([x + far * n[0], far * n[1]], true), ([-x - far * n[0], far * n[1]], true)]
            }
            "half" => {
                let (x, y) = (self.w / 2.0 - self.r, self.d / 2.0 - self.r);
                let c = (PI / 6.0).cos();
                let side = 2.0 * x - 2.0 * y * TAN30 + (2.0 * self.r + gap) / c;
                vec![([side, 0.0], true), ([-side, 0.0], true), ([0.0, d], true), ([0.0, -d], true)]
            }
            _ => pair(vec![[w, 0.0], [0.0, d], [w, d], [w, -d]]),
        }
    }
}

impl Face {
    /// Direction the middle of it faces.
    pub fn looks(&self) -> P2 {
        match self {
            Face::Flat { from, to } => {
                let l = (to[0] - from[0]).hypot(to[1] - from[1]);
                [(to[1] - from[1]) / l, (from[0] - to[0]) / l]
            }
            Face::Round { a, .. } => {
                let m = (a[0] + a[1]) / 2.0;
                [m.cos(), m.sin()]
            }
        }
    }
    pub fn long(&self) -> f64 {
        match self {
            Face::Flat { from, to } => (to[0] - from[0]).hypot(to[1] - from[1]),
            Face::Round { r, a, .. } => r * (a[1] - a[0]),
        }
    }
    /// The same face without everything up to and past these distances along it.
    pub fn between(&self, lo: f64, hi: f64) -> Face {
        match *self {
            Face::Flat { from, to } => {
                let l = self.long();
                let p = |t: f64| [from[0] + (to[0] - from[0]) * t / l, from[1] + (to[1] - from[1]) * t / l];
                Face::Flat { from: p(lo), to: p(hi) }
            }
            Face::Round { c, r, a } => Face::Round { c, r, a: [a[0] + lo / r, a[0] + hi / r] },
        }
    }
    /// Placement of something drawn flat: x along the face from `u`, y up, z outward.
    pub fn frame(&self, u: f64, v: f64) -> [f64; 12] {
        let (p, n) = match self {
            Face::Flat { from, to } => {
                let l = self.long();
                ([from[0] + (to[0] - from[0]) * u / l, from[1] + (to[1] - from[1]) * u / l], self.looks())
            }
            Face::Round { c, r, a } => {
                let t = a[0] + u / r;
                (at(*c, *r, t), [t.cos(), t.sin()])
            }
        };
        [-n[1], 0.0, n[0], p[0], n[0], 0.0, n[1], p[1], 0.0, 1.0, 0.0, v]
    }
    /// Letters cut into it, centred `u` along and `v` up. Around a curve each letter turns with it.
    pub fn engrave(&self, t: &Text, u: f64, v: f64, deep: f64) -> Vec<Node> {
        match self {
            Face::Flat { .. } => vec![mark("text", Node::Place { item: Box::new(t.solid(0.0, 0.0, -deep, deep + 1.0)), m: self.frame(u, v) })],
            Face::Round { r, .. } => t
                .letters()
                .into_iter()
                .map(|(x, half, loops)| {
                    // Deep enough at the edges, where the curve falls away.
                    let sag = r - (r * r - half * half).max(0.0).sqrt();
                    let item = Node::Prism { axis: Axis::Z, at: -deep - sag * 0.6, h: deep + sag * 0.6 + 1.0, loops };
                    mark("text", Node::Place { item: Box::new(item), m: self.frame(u + x, v) })
                })
                .collect(),
        }
    }
}

/// The whole way round an outline as one distance, anticlockwise. Distances
/// past the end carry on into the next lap.
pub struct Path {
    bits: Vec<Bit>,
    pub long: f64,
}

/// A straight piece when `r` is 0, or else an arc.
struct Bit {
    u: f64,
    long: f64,
    from: P2,
    c: P2,
    r: f64,
    /// Which way the outside faces at its start.
    a: f64,
}

impl Bit {
    /// The outside here, and the way it faces.
    fn at(&self, t: f64) -> (P2, f64) {
        if self.r > 0.0 {
            let a = self.a + t / self.r;
            (at(self.c, self.r, a), a)
        } else {
            ([self.from[0] - t * self.a.sin(), self.from[1] + t * self.a.cos()], self.a)
        }
    }
}

impl Path {
    pub fn new(s: &Shape) -> Path {
        let all = s.corners(0.0);
        let (mut bits, mut u, mut a) = (vec![], 0.0, all[0].a[0]);
        for (i, c) in all.iter().enumerate() {
            let turn = c.a[1] - c.a[0];
            bits.push(Bit { u, long: c.r * turn, from: at(c.c, c.r, c.a[0]), c: c.c, r: c.r, a });
            (u, a) = (u + c.r * turn, a + turn);
            let next = &all[(i + 1) % all.len()];
            let (p, q) = (at(c.c, c.r, c.a[1]), at(next.c, next.r, next.a[0]));
            let long = (q[0] - p[0]).hypot(q[1] - p[1]);
            if long > 1e-6 {
                bits.push(Bit { u, long, from: p, c: p, r: 0.0, a });
                u += long;
            }
        }
        Path { bits, long: u }
    }
    /// The outside at this distance, and the way it faces. A lap adds a full turn.
    pub fn at(&self, u: f64) -> (P2, f64) {
        let lap = (u / self.long).floor();
        let v = u - lap * self.long;
        let b = self.bits.iter().rev().find(|b| b.u <= v).unwrap_or(&self.bits[0]);
        let (p, a) = b.at(v - b.u);
        (p, a + lap * 2.0 * PI)
    }
    /// The same, but this far out from the outside.
    pub fn off(&self, u: f64, out: f64) -> P2 {
        let (p, a) = self.at(u);
        at(p, out, a)
    }
    /// How far along the outside comes nearest to a point.
    pub fn find(&self, p: P2) -> f64 {
        let far = |u: f64| { let q = self.at(u).0; (q[0] - p[0]).hypot(q[1] - p[1]) };
        let near = |b: &Bit| {
            let t = if b.r > 0.0 {
                ((p[1] - b.c[1]).atan2(p[0] - b.c[0]) - b.a).rem_euclid(2.0 * PI) * b.r
            } else {
                (p[1] - b.from[1]) * b.a.cos() - (p[0] - b.from[0]) * b.a.sin()
            };
            // Past the end of an arc may be just before its start.
            let t = if t > b.long && far(b.u) < far(b.u + b.long) { 0.0 } else { t };
            b.u + t.clamp(0.0, b.long)
        };
        self.bits.iter().map(near).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0.0)
    }
    /// Straight stretches at least this long.
    pub fn flats(&self, least: f64) -> Vec<[f64; 2]> {
        self.bits.iter().filter(|b| b.r == 0.0 && b.long >= least).map(|b| [b.u, b.u + b.long]).collect()
    }
    /// Radius of the tightest corner.
    pub fn tight(&self) -> f64 {
        self.bits.iter().filter(|b| b.r > 0.0).map(|b| b.r).fold(f64::MAX, f64::min)
    }
    /// Places between two distances where a straight piece meets a curve, or two curves meet.
    fn joints(&self, u0: f64, u1: f64) -> Vec<f64> {
        let laps = (u0 / self.long).floor() as i64..=(u1 / self.long).floor() as i64;
        laps.flat_map(|k| self.bits.iter().map(move |b| b.u + k as f64 * self.long)).filter(|u| *u > u0 + 1e-6 && *u < u1 - 1e-6).collect()
    }
    /// Stretches where this holds, to a quarter of a millimeter. One may run past the end.
    pub fn runs(&self, holds: impl Fn(P2) -> bool) -> Vec<[f64; 2]> {
        let n = (self.long * 4.0).ceil() as usize;
        let yes: Vec<bool> = (0..n).map(|i| holds(self.at(self.long * i as f64 / n as f64).0)).collect();
        let Some(first) = yes.iter().position(|y| !y) else { return vec![[0.0, self.long]] };
        let (mut out, mut since) = (vec![], None);
        for i in first..=first + n {
            match (since, yes[i % n]) {
                (None, true) => since = Some(i),
                (Some(a), false) => {
                    out.push([a, i - 1].map(|i: usize| self.long * i as f64 / n as f64));
                    since = None;
                }
                _ => {}
            }
        }
        out
    }
    /// A strip along the outside, from this far inside it to this far out.
    pub fn band(&self, u0: f64, u1: f64, inside: f64, outside: f64) -> Loop {
        let mut stops = vec![u0];
        stops.extend(self.joints(u0, u1));
        stops.push(u1);
        let walk = |a: f64, b: f64, out: f64| {
            let (m, end) = ((a + b) / 2.0, self.off(b, out));
            // Straight when the middle faces the same way as the end.
            if (self.at(m).1 - self.at((m + b) / 2.0).1).abs() < 1e-9 { Seg::Line(end) } else { Seg::Arc(self.off(m, out), end) }
        };
        let mut l = Loop { start: self.off(u0, -inside), segs: vec![Seg::Line(self.off(u0, outside))] };
        l.segs.extend(stops.windows(2).map(|w| walk(w[0], w[1], outside)));
        l.segs.push(Seg::Line(self.off(u1, -inside)));
        l.segs.extend(stops.windows(2).rev().map(|w| walk(w[1], w[0], -inside)));
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [&str; 7] = ["round", "oval", "hexagon", "octagon", "triangle", "half", "rect"];

    fn points(s: &Shape, k: f64) -> Vec<P2> {
        s.corners(k).iter().flat_map(|c| (0..=40).map(|i| at(c.c, c.r, c.a[0] + (c.a[1] - c.a[0]) * i as f64 / 40.0)).collect::<Vec<_>>()).collect()
    }
    /// Distance from p to the inside of a convex outline, 0 when inside.
    fn off(p: P2, o: &[P2]) -> f64 {
        let n = o.len();
        let (mut inside, mut best) = (true, f64::MAX);
        for i in 0..n {
            let (a, b) = (o[i], o[(i + 1) % n]);
            let (e, q) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
            let l = e[0] * e[0] + e[1] * e[1];
            if l < 1e-12 {
                continue;
            }
            if e[0] * q[1] - e[1] * q[0] < 0.0 {
                inside = false;
            }
            let t = ((q[0] * e[0] + q[1] * e[1]) / l).clamp(0.0, 1.0);
            best = best.min((q[0] - t * e[0]).hypot(q[1] - t * e[1]));
        }
        if inside { 0.0 } else { best }
    }

    #[test]
    fn every_shape_is_the_size_it_says_and_insets_evenly() {
        for kind in ALL {
            for (w, d, r) in [(80.0, 80.0, 5.0), (120.0, 70.0, 8.0), (60.0, 64.0, 2.0)] {
                let s = Shape::new(kind, w, d, r);
                let p = points(&s, 0.0);
                for k in [0, 1] {
                    let most = p.iter().map(|q| q[k]).fold(f64::MIN, f64::max);
                    assert!((most - [s.w, s.d][k] / 2.0).abs() < 0.01, "{kind} {s:?} {most}");
                }
                for inset in [1.0, 3.0, 9.0] {
                    for q in points(&s, inset) {
                        assert!(off(q, &p) == 0.0, "{kind} comes out at {inset}");
                        let near = p.iter().zip(p.iter().cycle().skip(1)).map(|(a, b)| {
                            let (e, v) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
                            let t = ((v[0] * e[0] + v[1] * e[1]) / (e[0] * e[0] + e[1] * e[1]).max(1e-12)).clamp(0.0, 1.0);
                            (v[0] - t * e[0]).hypot(v[1] - t * e[1])
                        });
                        let near = near.fold(f64::MAX, f64::min);
                        assert!(near > inset - 0.03 && near < inset + 4.0, "{kind} {w} {d}: {near} at {inset}");
                    }
                }
                let least = p.iter().map(|q| q[0].hypot(q[1])).fold(f64::MAX, f64::min);
                assert!(s.inner() <= least + 1e-6 && s.inner() > 5.0, "{kind} {} {least}", s.inner());
                let y = 0.3 * s.d;
                let x = s.half(y, 0.0);
                assert!(off([x - 0.03, y], &p) == 0.0 && off([x + 0.05, y], &p) > 0.0, "{kind} {x}");
            }
        }
    }

    #[test]
    fn the_roundest_corners_leave_every_side_some_length() {
        for kind in ["hexagon", "octagon", "triangle", "half", "rect"] {
            for (w, d) in [(80.0, 400.0), (400.0, 80.0), (100.0, 100.0), (90.0, 70.0)] {
                let s = Shape::new(kind, w, d, 200.0);
                let p = s.posts();
                for (i, a) in p.iter().enumerate() {
                    let (b, c) = (p[(i + 1) % p.len()], p[(i + 2) % p.len()]);
                    assert!((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) > 0.0, "{kind} {w} x {d} folds over at {i}");
                }
            }
        }
    }

    #[test]
    fn neighbors_stand_close_and_never_touch() {
        for kind in ALL {
            for (w, d) in [(80.0, 80.0), (110.0, 70.0), (80.0, 69.3)] {
                let s = Shape::new(kind, w, d, 4.0);
                let p = points(&s, 0.0);
                for (by, turned) in s.nest(0.5) {
                    let sign = if turned { -1.0 } else { 1.0 };
                    let o: Vec<P2> = p.iter().map(|q| [q[0] * sign + by[0], q[1] * sign + by[1]]).collect();
                    let gap = p.iter().map(|&q| off(q, &o)).chain(o.iter().map(|&q| off(q, &p))).fold(f64::MAX, f64::min);
                    let corner = kind == "rect" || kind == "octagon" || kind == "oval";
                    assert!(gap > 0.45 && (gap < 0.6 || corner), "{kind} {w} x {d} at {by:?}: {gap}");
                }
            }
        }
    }

    #[test]
    fn a_path_goes_round_every_outline_without_a_jump() {
        for kind in ALL {
            let s = Shape::new(kind, 120.0, 80.0, 6.0);
            let (p, o) = (Path::new(&s), points(&s, 0.0));
            let step = p.long / 2000.0;
            for i in 0..2000 {
                let ((a, t), (b, v)) = (p.at(i as f64 * step), p.at((i + 1) as f64 * step));
                let l = (b[0] - a[0]).hypot(b[1] - a[1]);
                assert!(l > step * 0.99 && l < step * 1.001, "{kind}: a step of {l}, not {step}");
                assert!(v >= t - 1e-9 && v - t < 0.1, "{kind} turns by {}", v - t);
                assert!(off(p.off(i as f64 * step, 1.0), &o) > 0.98 && off(p.off(i as f64 * step, -1.0), &o) == 0.0, "{kind} faces the wrong way at {i}");
                assert!((p.find(a) - i as f64 * step).abs() < 1e-6 || i == 0, "{kind} finds {} for {}", p.find(a), i as f64 * step);
            }
            assert!((p.at(p.long + 3.0).1 - p.at(3.0).1 - 2.0 * PI).abs() < 1e-9);
            // One stretch across the front, also where that is where the path starts.
            assert_eq!(p.runs(|q| q[1] < 0.0 && q[0].abs() < 15.0).len(), 1, "{kind}");
        }
    }
}
