//! From photo pixels to millimetres: scale from something of known size,
//! straightening for the camera's angle, and a correction for tall tools.

use crate::outline::{self as ol, Outline};
use crate::recipe::P2;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

/// Something of known size in the photo. All points are in pixels.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Known {
    /// A coin or washer: center, half axes, turn of the long one, then its
    /// real diameter and thickness.
    Coin { at: P2, a: f64, b: f64, rot: f64, d: f64, t: f64 },
    /// Four corners from the back left, clockwise, and the real width and length.
    Rect { pts: [P2; 4], w: f64, l: f64 },
    /// Two points and the real distance between them.
    Line { pts: [P2; 2], mm: f64 },
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Lens {
    pub w: f64,
    pub h: f64,
    /// Focal length as on a 35 mm camera, from the photo's own notes.
    pub f35: Option<f64>,
    /// Camera height, when the user measured it.
    pub height: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct View {
    /// Pixels to millimetres on the table, row by row. Y runs to the back.
    pub m: [f64; 9],
    /// Where the camera was, in the same millimetres.
    pub cam: [f64; 3],
    /// Degrees away from straight down.
    pub tilt: f64,
    /// Pixels in a millimetre at the middle of the photo.
    pub fine: f64,
    /// Likely error over 200 mm on the table, in mm.
    pub error: f64,
    /// The camera height was typed or worked out from the photo's own notes.
    pub sure: bool,
    /// How the sheet's typed shape compares with its shape in the photo: 1 is a
    /// match, more means the width was typed too small for the length.
    #[serde(default)]
    pub stretch: f64,
}

fn apply(m: &[f64; 9], p: P2) -> P2 {
    let w = m[6] * p[0] + m[7] * p[1] + m[8];
    [(m[0] * p[0] + m[1] * p[1] + m[2]) / w, (m[3] * p[0] + m[4] * p[1] + m[5]) / w]
}

pub fn invert(m: &[f64; 9]) -> [f64; 9] {
    let c = |a: usize, b: usize, c: usize, d: usize| m[a] * m[d] - m[b] * m[c];
    let det = m[0] * c(4, 5, 7, 8) - m[1] * c(3, 5, 6, 8) + m[2] * c(3, 4, 6, 7);
    [
        c(4, 5, 7, 8) / det,
        -c(1, 2, 7, 8) / det,
        c(1, 2, 4, 5) / det,
        -c(3, 5, 6, 8) / det,
        c(0, 2, 6, 8) / det,
        -c(0, 2, 3, 5) / det,
        c(3, 4, 6, 7) / det,
        -c(0, 1, 6, 7) / det,
        c(0, 1, 3, 4) / det,
    ]
}

/// The straightening that takes four points to four others.
fn homography(from: &[P2; 4], to: &[P2; 4]) -> Option<[f64; 9]> {
    let mut a = [[0.0; 9]; 8];
    for i in 0..4 {
        let ([x, y], [u, v]) = (from[i], to[i]);
        a[2 * i] = [x, y, 1.0, 0.0, 0.0, 0.0, -u * x, -u * y, u];
        a[2 * i + 1] = [0.0, 0.0, 0.0, x, y, 1.0, -v * x, -v * y, v];
    }
    for c in 0..8 {
        let p = (c..8).max_by(|i, j| a[*i][c].abs().total_cmp(&a[*j][c].abs()))?;
        a.swap(c, p);
        if a[c][c].abs() < 1e-12 {
            return None;
        }
        for r in 0..8 {
            if r != c {
                let k = a[r][c] / a[c][c];
                for j in c..9 {
                    a[r][j] -= k * a[c][j];
                }
            }
        }
    }
    let mut m = [1.0; 9];
    for i in 0..8 {
        m[i] = a[i][8] / a[i][i];
    }
    m.iter().all(|v| v.is_finite()).then_some(m)
}

fn dist(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl Lens {
    /// Focal length in pixels. Most phones' main camera is close to 26 mm.
    fn focal(&self) -> f64 {
        self.f35.filter(|f| (8.0..400.0).contains(f)).unwrap_or(26.0) / 43.267 * self.w.hypot(self.h)
    }
}

pub fn view(known: &Known, lens: &Lens) -> Result<View, String> {
    let (cx, cy, f) = (lens.w / 2.0, lens.h / 2.0, lens.focal());
    if !(lens.w > 1.0 && lens.h > 1.0) {
        return Err("The photo has no size.".into());
    }
    let sure = lens.f35.is_some() || lens.height.is_some();
    let mut v = match known {
        Known::Coin { at, a, b, rot, d, t } => {
            if !(*a > 4.0 && *b > 4.0 && *d > 1.0) {
                return Err("Mark the coin in the photo.".into());
            }
            // Seen at an angle a coin is an oval. Make it round again, unless it
            // is so little oval that the edge pixels alone could explain it.
            // Away from the middle of the photo the wall of the coin shows too. Its
            // lower rim looks `less` smaller and lies `lift` pixels off, and what
            // sticks out of the upper one, taken all round, comes to this much.
            let seen = (a * b).sqrt();
            let up = t / (f * d / 2.0 / seen).max(*t * 2.0);
            let (lift, less) = (dist(*at, [cx, cy]) * up, seen * up);
            let wall = if lift > less { ((lift * lift - less * less).sqrt() - less * (less / lift).acos()) / PI } else { 0.0 };
            let mean = seen - wall;
            let (a, b) = if 1.0 - b / a < (0.7 + lift * 0.6) / b { (&mean, &mean) } else { (a, b) };
            let (s, c) = rot.sin_cos();
            let (ka, kb) = (d / 2.0 / a, d / 2.0 / b);
            let h = f * ka;
            // Its face is closer to the camera than the table is.
            let k = h / (h - t).max(1.0);
            let m = [ka * c * c + kb * s * s, (ka - kb) * s * c, (ka - kb) * s * c, ka * s * s + kb * c * c].map(|v| v * k);
            View {
                m: [m[0], m[1], -m[0] * cx - m[1] * cy, -m[2], -m[3], m[2] * cx + m[3] * cy, 0.0, 0.0, 1.0],
                cam: [0.0, 0.0, h * k],
                tilt: (b / a).clamp(0.0, 1.0).acos().to_degrees(),
                fine: 1.0 / (ka * k),
                error: 200.0 * 0.45 / b,
                sure,
                stretch: 1.0,
            }
        }
        Known::Line { pts, mm } => {
            let l = dist(pts[0], pts[1]);
            if !(l > 8.0 && *mm > 1.0) {
                return Err("Mark both ends of the length you know.".into());
            }
            let k = mm / l;
            View {
                m: [k, 0.0, -k * cx, 0.0, -k, k * cy, 0.0, 0.0, 1.0],
                cam: [0.0, 0.0, f * k],
                tilt: 0.0,
                fine: 1.0 / k,
                error: 200.0 * 1.4 / l,
                sure,
                stretch: 1.0,
            }
        }
        Known::Rect { pts, w, l } => {
            if !(*w > 5.0 && *l > 5.0) {
                return Err("Type the size of the sheet.".into());
            }
            let mm = [[-w / 2.0, l / 2.0], [w / 2.0, l / 2.0], [w / 2.0, -l / 2.0], [-w / 2.0, -l / 2.0]];
            let turns = (0..4).map(|i| {
                let (a, b, c) = (pts[i], pts[(i + 1) % 4], pts[(i + 2) % 4]);
                (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
            });
            if !turns.into_iter().all(|t| t > 50.0) {
                return Err("Put the four corners on the corners of the sheet, in order.".into());
            }
            let m = homography(pts, &mm).ok_or("Those corners are in a line.")?;
            let back = invert(&m);
            // Same plane, seen from a pinhole camera at the middle of the photo.
            let col = |k: usize| {
                let z = back[6 + k];
                [(back[k] - cx * z) / f, -(back[3 + k] - cy * z) / f, z]
            };
            let (m1, m2, m3) = (col(0), col(1), col(2));
            let len = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            let s = (len(m1) + len(m2)) / 2.0 * m3[2].signum();
            let (r1, r2, t) = (m1.map(|v| v / s), m2.map(|v| v / s), m3.map(|v| v / s));
            let r3 = [r1[2] * r2[1] - r1[1] * r2[2], r1[0] * r2[2] - r1[2] * r2[0], r1[1] * r2[0] - r1[0] * r2[1]];
            let dot = |a: [f64; 3]| -(a[0] * t[0] + a[1] * t[1] + a[2] * t[2]);
            // How far a slip of half a pixel at the corners moves a 200 mm length.
            let c = apply(&m, [cx, cy]);
            let ends = [[-100.0, 0.0], [100.0, 0.0], [0.0, -100.0], [0.0, 100.0]].map(|d| apply(&back, [c[0] + d[0], c[1] + d[1]]));
            let (mut sum, mut n) = (0.0, 0.0);
            for i in 0..32u32 {
                let slip = |k: u32| ((i * 2654435761u32.wrapping_mul(k + 7)).wrapping_mul(2246822519) >> 16) as f64 / 65535.0 * 1.7 - 0.85;
                let p: [P2; 4] = std::array::from_fn(|j| [pts[j][0] + slip(2 * j as u32), pts[j][1] + slip(2 * j as u32 + 1)]);
                if let Some(q) = homography(&p, &mm) {
                    let e = ends.map(|e| apply(&q, e));
                    sum += (dist(e[0], e[1]) - 200.0).powi(2) + (dist(e[2], e[3]) - 200.0).powi(2);
                    n += 2.0;
                }
            }
            let a = apply(&m, [cx - 5.0, cy]);
            let b = apply(&m, [cx + 5.0, cy]);
            View {
                m,
                cam: [dot(r1), dot(r2), dot(r3).max(20.0)],
                tilt: (-r3[2] / len(r3)).clamp(-1.0, 1.0).acos().to_degrees(),
                fine: 10.0 / dist(a, b),
                error: (sum / f64::max(n, 1.0)).sqrt(),
                sure,
                stretch: len(m1) / len(m2),
            }
        }
    };
    if let Some(h) = lens.height.filter(|h| *h > 20.0) {
        v.cam[2] = h;
    }
    Ok(v)
}

impl View {
    /// Where a point of an outline really is when that outline forms `up` mm
    /// above the table. Things closer to the camera look bigger.
    pub fn land(&self, p: P2, up: f64) -> P2 {
        let g = apply(&self.m, p);
        let k = (up / self.cam[2]).clamp(0.0, 0.9);
        [g[0] * (1.0 - k) + self.cam[0] * k, g[1] * (1.0 - k) + self.cam[1] * k]
    }
    pub fn pixel(&self, back: &[f64; 9], p: P2, up: f64) -> P2 {
        let k = (up / self.cam[2]).clamp(0.0, 0.9);
        apply(back, [(p[0] - self.cam[0] * k) / (1.0 - k), (p[1] - self.cam[1] * k) / (1.0 - k)])
    }
}

/// A traced tool in millimetres, with its long side front to back.
#[derive(Clone, Debug, Serialize)]
pub struct Traced {
    pub outline: Outline,
    /// Where its middle was in the photo's millimetres, and how it lay.
    pub at: P2,
    pub turn: f64,
    pub length: f64,
    pub width: f64,
}

/// The outline as it lies on the table. Rounded tools show their widest part,
/// half way up. Straight sides show the top edge where they face away from the
/// camera and the bottom one where they face it, so the photo shows the tool
/// and one or two of its walls. Read once as if it were all at the bottom and
/// once as if it were all at the top, only the tool itself is in both.
fn lie(v: &View, pts: &[P2], thick: f64, straight: bool) -> Vec<P2> {
    let at = |z: f64| -> Vec<P2> { pts.iter().map(|p| v.land(*p, z)).collect() };
    let round = at(thick / 2.0);
    if !straight || thick < 0.1 {
        return round;
    }
    let loop_of = |p: Vec<P2>| -> Outline {
        let o: Outline = p.iter().map(|q| [q[0], q[1], 0.0]).collect();
        if ol::area(&o) < 0.0 { ol::reversed(&o) } else { o }
    };
    match ol::shared(&loop_of(at(0.0)), &loop_of(at(thick))) {
        Some(o) if ol::area(&o) > 0.4 * ol::area_of(&round).abs() => o.iter().map(|q| [q[0], q[1]]).collect(),
        _ => round,
    }
}

pub fn shape(v: &View, pts: &[P2], thick: f64, tol: f64, straight: bool) -> Result<Traced, String> {
    if pts.len() < 3 {
        return Err("That outline has no size.".into());
    }
    let p = lie(v, pts, thick, straight);
    let round: f64 = (0..p.len()).map(|i| dist(p[i], p[(i + 1) % p.len()])).sum();
    let step = (round / 6000.0).max(0.2);
    let mut even = vec![];
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let n = (dist(a, b) / step).ceil().max(1.0);
        for k in 0..n as usize {
            let t = k as f64 / n;
            even.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    let o = ol::fit(&even, tol.clamp(0.02, 5.0));
    let (c, length, width, dir) = ol::snug(&ol::flat(&o, 0.02));
    if width < 0.5 {
        return Err("That outline has no size.".into());
    }
    let own = ol::placed(&o.iter().map(|v| [v[0] - c[0], v[1] - c[1], v[2]]).collect::<Vec<_>>(), false, 90.0 - dir, 0.0, 0.0);
    Ok(Traced {
        outline: if ol::area(&own) < 0.0 { ol::reversed(&own) } else { own },
        at: c,
        turn: dir - 90.0,
        length,
        width,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A phone `h` mm up, leaned by `tilt` degrees, looking at the middle.
    pub(crate) fn camera(h: f64, tilt: f64, lean: f64) -> impl Fn([f64; 3]) -> P2 {
        let (w, d) = (2000.0, 1500.0);
        let f = 26.0 / 43.267 * 2500.0;
        let (s, c) = tilt.to_radians().sin_cos();
        let (ls, lc) = lean.to_radians().sin_cos();
        let cam = [h * s / c * ls, -h * s / c * lc, h];
        // Forward, right and up.
        let l = h / c;
        let fw = [-cam[0] / l, -cam[1] / l, -cam[2] / l];
        let up0 = [0.0, 1.0, 0.0];
        let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let r = cross(fw, up0);
        let n = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        let r = r.map(|v| v / n);
        let u = cross(r, fw);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        move |p| {
            let q = [p[0] - cam[0], p[1] - cam[1], p[2] - cam[2]];
            let z = dot(q, fw);
            [w / 2.0 + f * dot(q, r) / z, d / 2.0 - f * dot(q, u) / z]
        }
    }
    const LENS: Lens = Lens { w: 2000.0, h: 1500.0, f35: Some(26.0), height: None };

    #[test]
    fn a_sheet_gives_scale_angle_and_height() {
        for (h, tilt, lean) in [(600.0, 0.0, 0.0), (700.0, 12.0, 0.0), (900.0, 18.0, 40.0)] {
            let see = camera(h, tilt, lean);
            let pts = [[-107.95, 139.7], [107.95, 139.7], [107.95, -139.7], [-107.95, -139.7]].map(|p: P2| see([p[0], p[1], 0.0]));
            let v = view(&Known::Rect { pts, w: 215.9, l: 279.4 }, &LENS).unwrap();
            assert!((v.cam[2] - h).abs() < 1.0 && (v.tilt - tilt).abs() < 0.2, "{v:?}");
            // A point 24 mm up comes back to where it is.
            for p in [[80.0, 100.0, 24.0], [-150.0, 30.0, 24.0], [0.0, -90.0, 0.0]] {
                let q = v.land(see(p), p[2]);
                assert!(dist(q, [p[0], p[1]]) < 0.2, "{q:?} {p:?}");
                assert!(dist(v.pixel(&invert(&v.m), q, p[2]), see(p)) < 0.1);
            }
            assert!(v.error < 1.0, "{}", v.error);
        }
        assert!(view(&Known::Rect { pts: [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0], [10.0, 10.0]], w: 10.0, l: 10.0 }, &LENS).is_err());
    }

    #[test]
    fn a_coin_gives_scale() {
        let see = camera(600.0, 0.0, 0.0);
        // Both faces of the coin, and so its wall too.
        let faces: Vec<P2> = [0.0, 1.75]
            .iter()
            .flat_map(|z| (0..360).map(move |i| (*z, (i as f64).to_radians())))
            .map(|(z, a)| see([90.0 + 12.13 * a.cos(), 60.0 + 12.13 * a.sin(), z]))
            .collect();
        let [x, y, a, b, rot, _] = crate::trace::oval(&ol::hull(&faces));
        let v = view(&Known::Coin { at: [x, y], a, b, rot, d: 24.26, t: 1.75 }, &LENS).unwrap();
        assert!((v.cam[2] - 600.0).abs() < 0.5, "{v:?}");
        let (a, b) = (v.land(see([-100.0, 20.0, 0.0]), 0.0), v.land(see([100.0, 20.0, 0.0]), 0.0));
        assert!((dist(a, b) - 200.0).abs() < 0.1, "{}", dist(a, b));
    }

    #[test]
    fn a_wrong_sheet_size_shows() {
        for (tilt, lean) in [(0.0, 0.0), (10.0, 30.0)] {
            let see = camera(760.0, tilt, lean);
            let pts = [[-200.0, 150.0], [200.0, 150.0], [200.0, -150.0], [-200.0, -150.0]].map(|p: P2| see([p[0], p[1], 0.0]));
            let of = |w: f64, l: f64| view(&Known::Rect { pts, w, l }, &LENS).unwrap().stretch;
            assert!((of(400.0, 300.0) - 1.0).abs() < 0.005 && (of(600.0, 400.0) - 0.889).abs() < 0.01, "{} {}", of(400.0, 300.0), of(600.0, 400.0));
        }
    }

    #[test]
    fn straight_sides_are_taken_off() {
        let see = camera(600.0, 6.0, 0.0);
        let v = view(&Known::Rect { pts: [[-140.0, 108.0], [140.0, 108.0], [140.0, -108.0], [-140.0, -108.0]].map(|p| see([p[0], p[1], 0.0])), w: 280.0, l: 216.0 }, &LENS).unwrap();
        // A block 20 thick, off to one side, so one wall and one end show.
        let bar = ol::placed(&ol::rect(24.0, 120.0, 1.0), false, 70.0, 90.0, 40.0);
        let all: Vec<P2> = [0.0, 20.0].iter().flat_map(|z| ol::flat(&bar, 0.01).into_iter().map(move |p| (p, *z))).map(|(p, z)| see([p[0], p[1], z])).collect();
        let seen = ol::hull(&all);
        let (loose, tight) = (shape(&v, &seen, 20.0, 0.1, false).unwrap(), shape(&v, &seen, 20.0, 0.1, true).unwrap());
        assert!(loose.length > 122.0 && (tight.length - 120.0).abs() < 1.0 && (tight.width - 24.0).abs() < 0.6, "{} {} {}", loose.length, tight.length, tight.width);
    }
}
