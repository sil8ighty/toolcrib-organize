//! Closed outlines made of straight lines and true arcs. Each point carries the
//! bulge of the piece that follows it: 0 is a line, 1 is a half circle turning
//! left. DXF stores outlines the same way, so nothing is lost in a file.

use crate::recipe::{Loop, P2, Seg};
use cavalier_contours::polyline::{BooleanOp, PlineOffsetOptions, PlineSource, PlineSourceMut, Polyline};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

pub type Outline = Vec<[f64; 3]>;

fn dist(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
fn xy(v: &[f64; 3]) -> P2 {
    [v[0], v[1]]
}

/// Every piece as (start, end, bulge).
pub fn pieces(o: &[[f64; 3]]) -> impl Iterator<Item = (P2, P2, f64)> + '_ {
    (0..o.len()).map(|i| (xy(&o[i]), xy(&o[(i + 1) % o.len()]), o[i][2]))
}

/// The point halfway along a piece.
pub fn middle(a: P2, b: P2, bulge: f64) -> P2 {
    [
        (a[0] + b[0]) / 2.0 + bulge * (b[1] - a[1]) / 2.0,
        (a[1] + b[1]) / 2.0 - bulge * (b[0] - a[0]) / 2.0,
    ]
}

/// Center and radius of an arc.
pub fn circle(a: P2, b: P2, bulge: f64) -> (P2, f64) {
    let k = (1.0 - bulge * bulge) / (4.0 * bulge);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let c = [(a[0] + b[0]) / 2.0 - dy * k, (a[1] + b[1]) / 2.0 + dx * k];
    (c, dist(a, b) * (1.0 + bulge * bulge) / (4.0 * bulge.abs()))
}

pub fn to_loop(o: &[[f64; 3]]) -> Loop {
    let n = o.len();
    let segs = pieces(o)
        .enumerate()
        // The last straight piece closes by itself.
        .filter(|(i, p)| !(*i == n - 1 && p.2.abs() < 1e-7))
        .map(|(_, (a, b, k))| if k.abs() < 1e-7 { Seg::Line(b) } else { Seg::Arc(middle(a, b, k), b) })
        .collect();
    Loop { start: xy(&o[0]), segs }
}

/// Straight pieces no farther than `tol` from the true curve.
pub fn flat(o: &[[f64; 3]], tol: f64) -> Vec<P2> {
    let mut out = vec![];
    for (a, b, k) in pieces(o) {
        out.push(a);
        if k.abs() > 1e-7 {
            let (c, r) = circle(a, b, k);
            let sweep = 4.0 * k.atan();
            let step = 2.0 * (1.0 - (tol / r.max(tol * 1.01)).min(0.5)).acos();
            let n = (sweep.abs() / step).ceil().max(2.0) as usize;
            let from = (a[1] - c[1]).atan2(a[0] - c[0]);
            for i in 1..n {
                let t = from + sweep * i as f64 / n as f64;
                out.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
            }
        }
    }
    out
}

pub fn area_of(p: &[P2]) -> f64 {
    (0..p.len())
        .map(|i| (p[i], p[(i + 1) % p.len()]))
        .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
        .sum::<f64>()
        / 2.0
}

/// True area, positive when it runs anticlockwise.
pub fn area(o: &[[f64; 3]]) -> f64 {
    let chords = area_of(&o.iter().map(xy).collect::<Vec<_>>());
    let caps: f64 = pieces(o)
        .filter(|p| p.2.abs() > 1e-7)
        .map(|(a, b, k)| {
            let (_, r) = circle(a, b, k);
            let t = 4.0 * k.atan();
            r * r * (t - t.sin()) / 2.0
        })
        .sum();
    chords + caps
}

pub fn reversed(o: &[[f64; 3]]) -> Outline {
    let n = o.len();
    (0..n).map(|i| [o[n - 1 - i][0], o[n - 1 - i][1], -o[(2 * n - 2 - i) % n][2]]).collect()
}

/// Left, front, right and back.
pub fn bounds(o: &[[f64; 3]]) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    let mut add = |p: P2| b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    for (a, e, k) in pieces(o) {
        add(a);
        if k.abs() > 1e-7 {
            let (c, r) = circle(a, e, k);
            let (from, sweep) = ((a[1] - c[1]).atan2(a[0] - c[0]), 4.0 * k.atan());
            for q in 0..4 {
                let t = q as f64 * FRAC_PI_2;
                let along = if sweep > 0.0 { (t - from).rem_euclid(TAU) } else { (from - t).rem_euclid(TAU) };
                if along < sweep.abs() {
                    add([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                }
            }
        }
    }
    b
}

/// Mirrored left to right if asked, then turned anticlockwise, then moved.
pub fn placed(o: &[[f64; 3]], flip: bool, turn: f64, x: f64, y: f64) -> Outline {
    // Quarter turns stay exact.
    let (s, c) = match (turn.rem_euclid(360.0) * 1e9).round() / 1e9 {
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        t if t == 0.0 || t == 360.0 => (0.0, 1.0),
        t => t.to_radians().sin_cos(),
    };
    let go = |v: &[f64; 3]| [x + v[0] * c - v[1] * s, y + v[0] * s + v[1] * c, v[2]];
    if flip {
        reversed(&o.iter().map(|v| [-v[0], v[1], -v[2]]).collect::<Vec<_>>()).iter().map(go).collect()
    } else {
        o.iter().map(go).collect()
    }
}

pub fn scaled(o: &[[f64; 3]], k: f64) -> Outline {
    o.iter().map(|v| [v[0] * k, v[1] * k, v[2]]).collect()
}

pub fn inside(p: P2, poly: &[P2]) -> bool {
    let mut hit = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            hit = !hit;
        }
    }
    hit
}

pub fn to_line(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx * dx + dy * dy;
    let t = if l < 1e-18 { 0.0 } else { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l).clamp(0.0, 1.0) };
    dist(p, [a[0] + t * dx, a[1] + t * dy])
}

/// Closest approach of two flat outlines, or 0 when they overlap. Stops
/// looking once it is sure they are `enough` apart.
pub fn gap(a: &[P2], b: &[P2], enough: f64) -> f64 {
    let limits = |p: &[P2]| {
        p.iter()
            .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |l, q| [l[0].min(q[0]), l[1].min(q[1]), l[2].max(q[0]), l[3].max(q[1])])
    };
    let (la, lb) = (limits(a), limits(b));
    if la[0] - lb[2] > enough || lb[0] - la[2] > enough || la[1] - lb[3] > enough || lb[1] - la[3] > enough {
        return enough;
    }
    if inside(a[0], b) || inside(b[0], a) {
        return 0.0;
    }
    let cross = |p: P2, q: P2, r: P2| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let mut best = enough;
    for i in 0..a.len() {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        for j in 0..b.len() {
            let (r, s) = (b[j], b[(j + 1) % b.len()]);
            if (0..2).any(|k| r[k].min(s[k]) - p[k].max(q[k]) > best || p[k].min(q[k]) - r[k].max(s[k]) > best) {
                continue;
            }
            if cross(p, q, r) * cross(p, q, s) < 0.0 && cross(r, s, p) * cross(r, s, q) < 0.0 {
                return 0.0;
            }
            best = best.min(to_line(p, r, s)).min(to_line(q, r, s)).min(to_line(r, p, q)).min(to_line(s, p, q));
        }
    }
    best
}

fn pline(o: &[[f64; 3]]) -> Polyline {
    let mut p = Polyline::new_closed();
    for v in o {
        p.add_or_replace(v[0], v[1], v[2], 1e-5);
    }
    if p.vertex_count() > 2 {
        let (a, b) = (p.at(0), p.at(p.vertex_count() - 1));
        if dist([a.x, a.y], [b.x, b.y]) < 1e-5 {
            p.remove_last();
        }
    }
    p
}
fn back(p: &Polyline) -> Outline {
    // Two pieces shorter than a hair add nothing but trouble in CAD.
    let p = p.remove_repeat_pos(1e-4).unwrap_or_else(|| p.clone());
    p.iter_vertexes().map(|v| [v.x, v.y, v.bulge]).collect()
}

/// The outlines `by` mm bigger all round, or smaller when `by` is negative.
/// Only outer outlines come back. Corners grow round, as a cutter leaves them.
pub fn offset(o: &[[f64; 3]], by: f64) -> Vec<Outline> {
    if by.abs() < 1e-6 {
        return vec![o.to_vec()];
    }
    let src = pline(o);
    let raw = flat(o, 0.02);
    let mut best = vec![];
    // Rarely, two pieces line up so exactly that a loop is lost. A few microns
    // either way settles it, so check the answer and try again.
    for nudge in [0.0, 0.0013, -0.0017, 0.0041, -0.0053, 0.011] {
        let opts = PlineOffsetOptions {
            handle_self_intersects: true,
            ..Default::default()
        };
        let made = src.parallel_offset_opt(-(by + nudge), &opts);
        let out: Vec<Outline> = made.iter().map(back).filter(|l| l.len() > 1 && area(l) > 1e-3).collect();
        let sound = |l: &Outline| flat(l, 0.05).iter().all(|p| near(*p, &raw) > by.abs() - 0.06 && inside(*p, &raw) == (by < 0.0));
        if !out.is_empty() && out.iter().all(sound) && (by < 0.0 || out.iter().any(|l| area(l) > area(o))) {
            return out;
        }
        if best.is_empty() {
            best = out;
        }
    }
    best
}

fn near(p: P2, poly: &[P2]) -> f64 {
    (0..poly.len()).map(|i| to_line(p, poly[i], poly[(i + 1) % poly.len()])).fold(f64::MAX, f64::min)
}

/// The biggest outline of an offset.
pub fn grown(o: &[[f64; 3]], by: f64) -> Option<Outline> {
    offset(o, by).into_iter().max_by(|a, b| area(a).total_cmp(&area(b)))
}

/// Joins two outlines that overlap. The second list is islands left inside.
pub fn joined(a: &[[f64; 3]], b: &[[f64; 3]]) -> Option<(Outline, Vec<Outline>)> {
    let whole = area(a).max(area(b));
    // The same trick: outlines that only touch are moved a few microns.
    for nudge in [0.0, 0.0019, -0.0031] {
        let b: Vec<_> = b.iter().map(|v| [v[0] + nudge, v[1] + nudge * 0.7, v[2]]).collect();
        let r = pline(a).boolean(&pline(&b), BooleanOp::Or);
        if r.pos_plines.len() == 1 {
            let o = back(&r.pos_plines[0].pline);
            if area(&o) > whole - 1e-3 && area(&o) < area(a) + area(&b) + 1e-3 {
                return Some((o, r.neg_plines.iter().map(|p| back(&p.pline)).filter(|h| area(h).abs() > 0.01).collect()));
            }
        }
    }
    None
}

/// What is left of `a` outside `b`.
pub fn minus(a: &[[f64; 3]], b: &[[f64; 3]]) -> Vec<Outline> {
    let r = pline(a).boolean(&pline(b), BooleanOp::Not);
    r.pos_plines.iter().map(|p| back(&p.pline)).collect()
}

/// The largest place that two outlines have in common.
pub fn shared(a: &[[f64; 3]], b: &[[f64; 3]]) -> Option<Outline> {
    let r = pline(a).boolean(&pline(b), BooleanOp::And);
    r.pos_plines.iter().map(|p| back(&p.pline)).max_by(|a, b| area(a).total_cmp(&area(b)))
}

/// The points a rubber band around them all would touch, anticlockwise.
pub fn hull(pts: &[P2]) -> Vec<P2> {
    let mut p = pts.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup();
    let left = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]) > 0.0;
    let half = |run: &mut dyn Iterator<Item = &P2>| {
        let mut h: Vec<P2> = vec![];
        for q in run {
            while h.len() > 1 && !left(h[h.len() - 2], h[h.len() - 1], *q) {
                h.pop();
            }
            h.push(*q);
        }
        h.pop();
        h
    };
    let mut h = half(&mut p.iter());
    h.extend(half(&mut p.iter().rev()));
    h
}

/// Smallest box around some points: center, long side, short side, and the
/// direction of the long side in degrees from 0 up to 180.
pub fn snug(pts: &[P2]) -> (P2, f64, f64, f64) {
    let h = hull(pts);
    let mut best = ([0.0; 2], f64::MAX, 0.0, 0.0);
    let mut least = f64::MAX;
    for i in 0..h.len() {
        let (a, b) = (h[i], h[(i + 1) % h.len()]);
        let t = (b[1] - a[1]).atan2(b[0] - a[0]);
        let (s, c) = t.sin_cos();
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &h {
            let q = [p[0] * c + p[1] * s, p[1] * c - p[0] * s];
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        let (w, d, m) = (hi[0] - lo[0], hi[1] - lo[1], [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]);
        if w * d < least - 1e-9 {
            least = w * d;
            let at = [m[0] * c - m[1] * s, m[0] * s + m[1] * c];
            best = if w >= d { (at, w, d, t) } else { (at, d, w, t + FRAC_PI_2) };
        }
    }
    (best.0, best.1, best.2, best.3.to_degrees().rem_euclid(180.0))
}

/// Fits lines and arcs to a closed run of points, each within `tol` of it.
pub fn fit(pts: &[P2], tol: f64) -> Outline {
    let n = pts.len();
    if n < 4 {
        return pts.iter().map(|p| [p[0], p[1], 0.0]).collect();
    }
    // Start at the sharpest corner, so that corner is kept.
    let total: f64 = (0..n).map(|i| dist(pts[i], pts[(i + 1) % n])).sum();
    let reach = ((n as f64 * (6.0 * tol).min(total / 12.0) / total).ceil() as usize).clamp(1, n / 4);
    let turn = |i: usize| {
        let (a, b, c) = (pts[(i + n - reach) % n], pts[i], pts[(i + reach) % n]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs()
    };
    let first = (0..n).max_by(|a, b| turn(*a).total_cmp(&turn(*b))).unwrap();
    let p: Vec<P2> = (0..=n).map(|i| pts[(first + i) % n]).collect();
    let mut out = vec![];
    let mut i = 0;
    while i < n {
        // Farthest point that one piece still reaches.
        let (mut good, mut bulge) = (i + 1, 0.0);
        let mut step = 1;
        let mut bad = n + 1;
        while good + step <= n {
            match piece(&p[i..=good + step], tol) {
                Some(k) => {
                    good += step;
                    bulge = k;
                    step *= 2;
                }
                None => {
                    bad = good + step;
                    break;
                }
            }
        }
        if bad > n {
            bad = n + 1;
        }
        while bad - good > 1 {
            let m = (good + bad) / 2;
            match piece(&p[i..=m], tol) {
                Some(k) => {
                    good = m;
                    bulge = k;
                }
                None => bad = m,
            }
        }
        out.push([p[i][0], p[i][1], bulge]);
        i = good;
    }
    if out.len() < 2 {
        // One piece can't close on itself.
        let h = p[n / 2];
        let k = |r: &[P2]| piece(r, tol).unwrap_or(0.0);
        return vec![[p[0][0], p[0][1], k(&p[..=n / 2])], [h[0], h[1], k(&p[n / 2..])]];
    }
    out
}

/// The bulge of one line or arc from the first point to the last that stays
/// within `tol` of all of them.
fn piece(p: &[P2], tol: f64) -> Option<f64> {
    let (a, b) = (p[0], p[p.len() - 1]);
    let l = dist(a, b);
    if l < 1e-9 {
        return None;
    }
    let mid = &p[1..p.len() - 1];
    let bent = mid.iter().map(|q| to_line(*q, a, b)).fold(0.0, f64::max);
    // A line it is, unless an arc follows the points clearly better.
    let line = (bent <= tol * 0.7).then_some(0.0);
    if bent <= tol * 0.25 {
        return line;
    }
    // How far each point stands off to the right, which is where a left turn goes.
    let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
    let off = |q: &P2| {
        let (dx, dy) = (q[0] - a[0], q[1] - a[1]);
        (dx * u[0] + dy * u[1], dx * u[1] - dy * u[0])
    };
    // Each point alone would need this bulge. Take the middle one, then refine.
    let mut ks: Vec<f64> = mid
        .iter()
        .map(off)
        .filter(|(t, _)| *t > l * 0.15 && *t < l * 0.85)
        .map(|(t, s)| {
            // Circle through the ends and this point.
            let turn = PI - s.abs().atan2(t) - s.abs().atan2(l - t);
            ((PI - turn) / 2.0).tan() * s.signum()
        })
        .collect();
    if ks.is_empty() {
        return line;
    }
    ks.sort_by(f64::total_cmp);
    let k0 = ks[ks.len() / 2];
    if !(0.0005..=0.98).contains(&k0.abs()) {
        return line;
    }
    let worst = |k: f64| {
        let (c, r) = circle(a, b, k);
        mid.iter().map(|q| (dist(*q, c) - r).abs()).fold(0.0, f64::max)
    };
    let span = (2.0 * tol / l).min(k0.abs() * 0.9);
    let (k, e) = (-4..=4).map(|i| k0 + span * i as f64 / 4.0).map(|k| (k, worst(k))).min_by(|x, y| x.1.total_cmp(&y.1))?;
    // Points must also lie along the arc and not behind its ends.
    let ahead = mid.iter().map(off).all(|(t, _)| t > -tol - l * 0.02 && t < l * 1.02 + tol) || k.abs() > 0.5;
    if e <= tol && ahead && (line.is_none() || e < bent * 0.5) { Some(k) } else { line }
}

pub fn rect(w: f64, d: f64, r: f64) -> Outline {
    let (x, y, r) = (w / 2.0, d / 2.0, r.clamp(0.0, w.min(d) / 2.0 - 0.005));
    if r < 0.01 {
        return vec![[-x, -y, 0.0], [x, -y, 0.0], [x, y, 0.0], [-x, y, 0.0]];
    }
    let k = (PI / 8.0).tan();
    vec![
        [-x + r, -y, 0.0],
        [x - r, -y, k],
        [x, -y + r, 0.0],
        [x, y - r, k],
        [x - r, y, 0.0],
        [-x + r, y, k],
        [-x, y - r, 0.0],
        [-x, -y + r, k],
    ]
}
pub fn round(d: f64) -> Outline {
    vec![[-d / 2.0, 0.0, 1.0], [d / 2.0, 0.0, 1.0]]
}
/// Round-ended slot, `w` wide and `l` long from front to back.
pub fn slot(w: f64, l: f64) -> Outline {
    if l - w < 0.02 {
        return round(w.max(l));
    }
    let (x, y) = (w / 2.0, (l - w) / 2.0);
    vec![[-x, -y, 1.0], [x, -y, 0.0], [x, y, 1.0], [-x, y, 0.0]]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) {
        assert!((a - b).abs() < tol, "{a} is not {b}");
    }

    #[test]
    fn plain_shapes_measure_right() {
        close(area(&round(10.0)), PI * 25.0, 1e-9);
        close(area(&rect(30.0, 20.0, 5.0)), 600.0 - (4.0 - PI) * 25.0, 1e-9);
        close(area(&slot(10.0, 40.0)), 300.0 + PI * 25.0, 1e-9);
        close(area(&reversed(&slot(10.0, 40.0))), -(300.0 + PI * 25.0), 1e-9);
        let b = bounds(&placed(&slot(10.0, 40.0), false, 90.0, 3.0, 1.0));
        for (a, e) in b.iter().zip([-17.0, -4.0, 23.0, 6.0]) {
            close(*a, e, 1e-9);
        }
        close(area(&placed(&rect(30.0, 20.0, 5.0), true, 33.0, 9.0, 2.0)), area(&rect(30.0, 20.0, 5.0)), 1e-9);
        close(area_of(&flat(&round(50.0), 0.001)), PI * 625.0, 0.5);
    }

    #[test]
    fn growing_keeps_true_arcs() {
        let g = grown(&rect(30.0, 20.0, 5.0), 3.0).unwrap();
        close(area(&g), area(&rect(36.0, 26.0, 8.0)), 1e-6);
        assert_eq!(g.len(), 8);
        let s = grown(&rect(30.0, 20.0, 0.0), -4.0).unwrap();
        close(area(&s), 22.0 * 12.0, 1e-6);
        // A gap that closes up leaves one outline, not an island.
        let c: Outline = [[0., 0.], [40., 0.], [40., 30.], [22., 30.], [22., 10.], [18., 10.], [18., 30.], [0., 30.]].map(|p| [p[0], p[1], 0.0]).to_vec();
        assert_eq!(offset(&c, 3.0).len(), 1);
    }

    #[test]
    fn joining_leaves_islands() {
        let (o, holes) = joined(&rect(30.0, 20.0, 5.0), &placed(&rect(30.0, 20.0, 0.0), false, 0.0, 10.0, 0.0)).unwrap();
        assert!(holes.is_empty());
        close(area(&o), 800.0 - 2.0 * (25.0 - PI * 25.0 / 4.0), 0.02);
        assert!(joined(&round(10.0), &placed(&round(10.0), false, 0.0, 50.0, 0.0)).is_none());
    }

    #[test]
    fn fitting_finds_the_shape_again() {
        // A rounded box and a slot, sampled every 0.2 mm with 0.03 mm of noise.
        for (o, most) in [(rect(80.0, 30.0, 8.0), 14), (placed(&slot(14.0, 90.0), false, 31.0, 5.0, 5.0), 10), (round(24.0), 6)] {
            let line = flat(&o, 1e-5);
            let mut pts = vec![];
            for i in 0..line.len() {
                let (a, b) = (line[i], line[(i + 1) % line.len()]);
                let n = (dist(a, b) / 0.2).ceil().max(1.0) as usize;
                for k in 0..n {
                    let t = k as f64 / n as f64;
                    let j = 0.03 * ((pts.len() * 7919 % 101) as f64 / 50.0 - 1.0);
                    pts.push([a[0] + (b[0] - a[0]) * t + j, a[1] + (b[1] - a[1]) * t - j]);
                }
            }
            let f = fit(&pts, 0.12);
            assert!(f.len() <= most, "{} pieces", f.len());
            close(area(&f) / area(&o), 1.0, 0.006);
            let (_, l, w, _) = snug(&flat(&f, 0.01));
            let (_, l0, w0, _) = snug(&line);
            close(l, l0, 0.2);
            close(w, w0, 0.2);
        }
    }

    #[test]
    fn snug_box_follows_a_turned_tool() {
        let (c, l, w, t) = snug(&flat(&placed(&rect(12.0, 180.0, 1.0), false, 20.0, 40.0, -7.0), 0.01));
        close(l, 180.0, 0.05);
        close(w, 12.0, 0.05);
        close(t, 110.0, 0.05);
        close(c[0], 40.0, 0.02);
        close(c[1], -7.0, 0.02);
    }

    #[test]
    fn gaps_are_measured() {
        let a = flat(&round(10.0), 0.001);
        let b = flat(&placed(&round(10.0), false, 0.0, 14.0, 0.0), 0.001);
        close(gap(&a, &b, 20.0), 4.0, 0.01);
        close(gap(&a, &b, 2.0), 2.0, 1e-9);
        close(gap(&a, &flat(&round(3.0), 0.01), 9.0), 0.0, 1e-9);
        close(gap(&a, &flat(&placed(&rect(4.0, 40.0, 0.0), false, 0.0, 0.0, 0.0), 0.01), 9.0), 0.0, 1e-9);
    }
}
