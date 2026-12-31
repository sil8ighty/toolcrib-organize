//! Label text as real curves. The fonts are listed in THIRD-PARTY.md.
//!
//! Use a static font here. Variable fonts let strokes cross over themselves,
//! and a crossed outline makes a solid that ruins everything joined to it.

use crate::recipe::{Axis, Loop, Node, P2, Seg, fuse};
use ttf_parser::{Face, OutlineBuilder};

/// Bold cuts, because thin strokes don't print. The first is the usual one.
pub static FONTS: [(&str, &str, &[u8]); 6] = [
    ("plex", "Plex Sans", include_bytes!("../assets/IBMPlexSans-SemiBold.ttf")),
    ("roboto", "Roboto", include_bytes!("../assets/Roboto-Bold.ttf")),
    ("condensed", "Roboto Condensed", include_bytes!("../assets/RobotoCondensed-Bold.ttf")),
    ("narrow", "Open Sans Condensed", include_bytes!("../assets/OpenSansCondensed-Bold.ttf")),
    ("slab", "Roboto Slab", include_bytes!("../assets/RobotoSlab-Bold.ttf")),
    ("mono", "Roboto Mono", include_bytes!("../assets/RobotoMono-Bold.ttf")),
];

fn bytes(font: &str) -> &'static [u8] {
    FONTS.iter().find(|f| f.0 == font).unwrap_or(&FONTS[0]).2
}

struct Outline {
    scale: f64,
    dx: f64,
    loops: Vec<Loop>,
}

impl Outline {
    fn p(&self, x: f32, y: f32) -> P2 {
        [self.dx + x as f64 * self.scale, y as f64 * self.scale]
    }
}

fn end(s: &Seg) -> P2 {
    match s {
        Seg::Line(p) | Seg::Arc(_, p) => *p,
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        let start = self.p(x, y);
        self.loops.push(Loop { start, segs: vec![] });
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.p(x, y);
        let l = self.loops.last_mut().unwrap();
        let from = l.segs.last().map_or(l.start, end);
        if (from[0] - p[0]).hypot(from[1] - p[1]) > 1e-6 {
            l.segs.push(Seg::Line(p));
        }
    }
    /// Fonts use parabolas. Two tangent arcs match one this small to a few
    /// microns, and give the CAD file plain cylinders instead of free curves.
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (c, b) = (self.p(cx, cy), self.p(x, y));
        let l = self.loops.last_mut().unwrap();
        let a = l.segs.last().map_or(l.start, end);
        l.segs.extend(biarc(a, c, b));
    }
    fn curve_to(&mut self, _: f32, _: f32, _: f32, _: f32, x: f32, y: f32) {
        self.line_to(x, y); // These are TrueType fonts, which have no cubic curves.
    }
    fn close(&mut self) {
        // Drop a closing line that ends where the loop began.
        let l = self.loops.last_mut().unwrap();
        if let Some(Seg::Line(p)) = l.segs.last()
            && (p[0] - l.start[0]).hypot(p[1] - l.start[1]) < 1e-6
        {
            l.segs.pop();
        }
    }
}

fn biarc(a: P2, c: P2, b: P2) -> Vec<Seg> {
    let sub = |p: P2, q: P2| [p[0] - q[0], p[1] - q[1]];
    let len = |p: P2| p[0].hypot(p[1]);
    let (u, v, ab) = (sub(c, a), sub(b, c), sub(b, a));
    let (lu, lv) = (len(u), len(v));
    let turn = (u[0] * v[1] - u[1] * v[0]) / (lu * lv).max(1e-12);
    if len(ab) < 1e-6 {
        return vec![];
    }
    if turn.abs() < 0.02 || lu < 1e-6 || lv < 1e-6 {
        return vec![Seg::Line(b)];
    }
    // Joint on the line between the two tangents, at the triangle's incentre.
    let w = lu + lv + len(ab);
    let g = [
        (a[0] * lv + b[0] * lu + c[0] * len(ab)) / w,
        (a[1] * lv + b[1] * lu + c[1] * len(ab)) / w,
    ];
    let arc = |p: P2, t: P2, q: P2| {
        // Middle of the arc that leaves p along t and ends at q.
        let (d, tl) = (sub(q, p), len(t));
        let (t, l) = ([t[0] / tl, t[1] / tl], len(d));
        let half = (t[0] * d[1] - t[1] * d[0]).atan2(t[0] * d[0] + t[1] * d[1]);
        let sag = l / 2.0 * (half / 2.0).tan();
        let m = [(p[0] + q[0]) / 2.0 + d[1] / l * sag, (p[1] + q[1]) / 2.0 - d[0] / l * sag];
        Seg::Arc(m, q)
    };
    // The second arc is built backwards from b, so its middle is what matters.
    let Seg::Arc(m2, _) = arc(b, [-v[0], -v[1]], g) else {
        unreachable!()
    };
    vec![arc(a, u, g), Seg::Arc(m2, b)]
}

/// Same outline, run the other way round.
fn reversed(l: Loop) -> Loop {
    let mut pts = vec![l.start];
    pts.extend(l.segs.iter().map(end));
    let segs = (0..l.segs.len())
        .rev()
        .map(|i| match l.segs[i] {
            Seg::Line(_) => Seg::Line(pts[i]),
            Seg::Arc(m, _) => Seg::Arc(m, pts[i]),
        })
        .collect();
    Loop {
        start: pts[pts.len() - 1],
        segs,
    }
}

fn area(l: &Loop) -> f64 {
    let mut pts = vec![l.start];
    for s in &l.segs {
        if let Seg::Arc(c, _) = s {
            pts.push(*c);
        }
        pts.push(end(s));
    }
    (0..pts.len())
        .map(|i| (pts[i], pts[(i + 1) % pts.len()]))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum::<f64>()
        / 2.0
}

fn inside(p: P2, l: &Loop) -> bool {
    let pts: Vec<P2> = std::iter::once(l.start).chain(l.segs.iter().map(end)).collect();
    let mut hit = false;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            hit = !hit;
        }
    }
    hit
}

pub struct Text {
    loops: Vec<Vec<Loop>>,
    pub width: f64,
    pub height: f64,
    /// Room it needs when centred on the capitals. Marks such as "/" and "Q"
    /// go above or below them.
    pub tall: f64,
}

thread_local! {
    static WIDTHS: std::cell::RefCell<std::collections::HashMap<(String, String, u64), f64>> = Default::default();
    static TALLS: std::cell::RefCell<std::collections::HashMap<(String, String, u64), f64>> = Default::default();
}

/// Height a line of text takes up about the middle of its capitals. Slashes,
/// brackets and letters such as g reach past them.
pub fn tall(font: &str, s: &str, cap: f64) -> f64 {
    let key = (font.to_string(), s.to_string(), cap.to_bits());
    if let Some(t) = TALLS.with_borrow(|m| m.get(&key).copied()) {
        return t;
    }
    let t = layout(font, s, cap).map_or(cap, |t| t.tall);
    TALLS.with_borrow_mut(|m| {
        if m.len() > 2000 {
            m.clear();
        }
        m.insert(key, t);
    });
    t
}

/// How wide a text is, or 0 when nothing of it prints. Remembered, because
/// trying out layouts asks for the same few labels thousands of times.
pub fn width(font: &str, s: &str, cap: f64) -> f64 {
    let key = (font.to_string(), s.to_string(), cap.to_bits());
    if let Some(w) = WIDTHS.with_borrow(|m| m.get(&key).copied()) {
        return w;
    }
    let w = layout(font, s, cap).map_or(0.0, |t| t.width);
    WIDTHS.with_borrow_mut(|m| {
        if m.len() > 2000 {
            m.clear();
        }
        m.insert(key, w);
    });
    w
}

/// Lays out one line with capitals `cap` mm high, centred on the origin.
pub fn layout(font: &str, s: &str, cap: f64) -> Option<Text> {
    let face = Face::parse(bytes(font), 0).ok()?;
    let scale = cap / face.capital_height()? as f64;
    let mut o = Outline {
        scale,
        dx: 0.0,
        loops: vec![],
    };
    let mut shapes: Vec<Vec<Loop>> = vec![];
    for c in s.chars() {
        let Some(g) = face.glyph_index(c) else {
            continue;
        };
        o.loops.clear();
        face.outline_glyph(g, &mut o);
        let loops: Vec<Loop> = o.loops.drain(..).filter(|l| l.segs.len() > 1).collect();
        let sign = loops
            .iter()
            .map(area)
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
            .unwrap_or(1.0)
            .signum();
        let (outer, holes): (Vec<Loop>, Vec<Loop>) = loops.into_iter().partition(|l| area(l) * sign > 0.0);
        for l in outer {
            let mine = holes.iter().filter(|h| inside(h.start, &l)).cloned().collect::<Vec<_>>();
            // Every loop runs anticlockwise, holes included, so each makes an outward solid.
            let ccw = |l: Loop| if area(&l) < 0.0 { reversed(l) } else { l };
            shapes.push(std::iter::once(l).chain(mine).map(ccw).collect());
        }
        o.dx += face.glyph_hor_advance(g).unwrap_or(0) as f64 * scale;
    }
    if shapes.is_empty() {
        return None;
    }
    let ends = |s: &Seg| match s {
        Seg::Line(p) => *p,
        Seg::Arc(_, p) => *p,
    };
    let tall = shapes
        .iter()
        .flatten()
        .flat_map(|l| std::iter::once(l.start).chain(l.segs.iter().map(ends)))
        .map(|p| 2.0 * (p[1] - cap / 2.0).abs())
        .fold(cap, f64::max);
    Some(Text {
        loops: shapes,
        tall,
        width: o.dx,
        height: cap,
    })
}

impl Text {
    /// Upright text on a level surface, centred at x, y.
    pub fn solid(&self, x: f64, y: f64, z: f64, h: f64) -> Node {
        self.turned(x, y, z, h, 0.0)
    }

    /// Each letter on its own: its middle along the line, half its width, and
    /// its curves about that middle and the middle of the capitals.
    pub fn letters(&self) -> Vec<(f64, f64, Vec<Loop>)> {
        let all = self.outlines(0.0, 0.0, 0.0);
        let mut out = vec![];
        for g in all {
            let xs = || std::iter::once(g[0].start).chain(g[0].segs.iter().map(end)).map(|p| p[0]);
            let (lo, hi) = (xs().fold(f64::MAX, f64::min), xs().fold(f64::MIN, f64::max));
            let mid = (lo + hi) / 2.0;
            let m = |p: &P2| [p[0] - mid, p[1]];
            let loops = g
                .iter()
                .map(|l| Loop {
                    start: m(&l.start),
                    segs: l
                        .segs
                        .iter()
                        .map(|s| match s {
                            Seg::Line(p) => Seg::Line(m(p)),
                            Seg::Arc(a, b) => Seg::Arc(m(a), m(b)),
                        })
                        .collect(),
                })
                .collect();
            out.push((mid, (hi - lo) / 2.0, loops));
        }
        out
    }

    /// Its curves in place, one list per letter with the outside first.
    pub fn outlines(&self, x: f64, y: f64, a: f64) -> Vec<Vec<Loop>> {
        let (dx, dy, (s, c)) = (self.width / 2.0, self.height / 2.0, a.sin_cos());
        let m = |p: &P2| {
            let (u, v) = (p[0] - dx, p[1] - dy);
            [x + u * c - v * s, y + u * s + v * c]
        };
        let shift = |l: &Loop| Loop {
            start: m(&l.start),
            segs: l
                .segs
                .iter()
                .map(|s| match s {
                    Seg::Line(p) => Seg::Line(m(p)),
                    Seg::Arc(a, b) => Seg::Arc(m(a), m(b)),
                })
                .collect(),
        };
        self.loops.iter().map(|g| g.iter().map(shift).collect()).collect()
    }

    /// The same solid, turned anticlockwise by `a`.
    pub fn turned(&self, x: f64, y: f64, z: f64, h: f64, a: f64) -> Node {
        let axis = Axis::Z;
        fuse(self.outlines(x, y, a).into_iter().map(|loops| Node::Prism { axis, at: z, h, loops }).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_arcs_follow_the_font_curve() {
        let (a, c, b) = ([0.0, 0.0], [1.0, 0.0], [1.4, 0.9]);
        let segs = biarc(a, c, b);
        let (mut from, mut worst) = (a, 0f64);
        for s in &segs {
            let Seg::Arc(m, e) = *s else { panic!() };
            // Circle through the three points.
            let q = |p: P2| p[0] * p[0] + p[1] * p[1];
            let d = 2.0 * (from[0] * (m[1] - e[1]) + m[0] * (e[1] - from[1]) + e[0] * (from[1] - m[1]));
            let o = [
                (q(from) * (m[1] - e[1]) + q(m) * (e[1] - from[1]) + q(e) * (from[1] - m[1])) / d,
                (q(from) * (e[0] - m[0]) + q(m) * (from[0] - e[0]) + q(e) * (m[0] - from[0])) / d,
            ];
            let r = (from[0] - o[0]).hypot(from[1] - o[1]);
            for i in 0..=200 {
                let t = i as f64 / 200.0;
                let p: P2 = [0, 1].map(|k| (1.0 - t) * (1.0 - t) * a[k] + 2.0 * t * (1.0 - t) * c[k] + t * t * b[k]);
                let near = (p[0] - m[0]).hypot(p[1] - m[1]) < (from[0] - m[0]).hypot(from[1] - m[1]) * 0.95;
                if near {
                    worst = worst.max(((p[0] - o[0]).hypot(p[1] - o[1]) - r).abs());
                }
            }
            from = e;
        }
        assert!(worst < 0.03, "off by {worst} on a curve 1.4 mm wide");
    }

    #[test]
    fn digits_have_the_right_holes() {
        let count = |s| layout("", s, 5.0).unwrap().loops.iter().map(|g| g.len() - 1).collect::<Vec<_>>();
        assert_eq!(count("8"), [2]);
        assert_eq!(count("10"), [0, 1]);
        assert_eq!(count("9"), [1]);
        assert!(layout("", "", 5.0).is_none() && layout("", " ", 5.0).is_none());
    }
}
