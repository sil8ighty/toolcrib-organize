//! Finds tools lying on a plain background. It learns the background's own
//! color and shading, marks what is surely background and surely tool, then
//! lets both spread until they meet on the sharpest edge between them. Soft
//! shadows have no sharp edge on the outside, so they go to the background.

use crate::outline as ol;
use crate::recipe::P2;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Blurred color, as lightness and two color axes that match the eye.
struct Pic {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Ask {
    pub w: usize,
    pub h: usize,
    /// Look only inside this outline, in pixels.
    pub inside: Vec<P2>,
    /// Things to leave out, such as the coin.
    pub skip: Vec<Vec<P2>>,
    /// 0 finds only what stands out clearly, 1 finds faint things too.
    pub sense: f32,
    /// A second image follows with brush marks: 1 for tool, 2 for background.
    pub marks: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Piece {
    pub pts: Vec<P2>,
    pub area: f64,
    /// It touches the edge of the photo or sheet, so part of it may be missing.
    pub clipped: bool,
    /// Center, half axes and turn of the oval it is closest to, and how far
    /// off that oval it is as a share of its size.
    pub oval: [f64; 6],
}

#[derive(Clone, Debug, Serialize)]
pub struct Found {
    pub pieces: Vec<Piece>,
    /// Four-cornered things, biggest first: sheets, cards and foam.
    pub quads: Vec<[P2; 4]>,
    /// How uneven the background is. Above 8 or so it hides edges.
    pub rough: f32,
}

fn lab(rgba: &[u8], w: usize, h: usize) -> Pic {
    let lin: Vec<f32> = (0..256)
        .map(|v| v as f32 / 255.0)
        .map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) })
        .collect();
    let root: Vec<f32> = (0..=4096)
        .map(|v| v as f32 / 4096.0)
        .map(|t| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 })
        .collect();
    let f = |t: f32| root[(t * 4096.0 + 0.5).clamp(0.0, 4096.0) as usize];
    let px: Vec<[f32; 3]> = rgba
        .as_chunks::<4>().0.iter()
        .take(w * h)
        .map(|p| {
            let (r, g, b) = (lin[p[0] as usize], lin[p[1] as usize], lin[p[2] as usize]);
            let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
            let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
            let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
            [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
        })
        .collect();
    let mut p = Pic { w, h, px };
    p.blur();
    p
}

impl Pic {
    /// One pass of a five-point blur each way.
    fn blur(&mut self) {
        const K: [f32; 5] = [0.0625, 0.25, 0.375, 0.25, 0.0625];
        let (w, h) = (self.w, self.h);
        let mut row = vec![[0f32; 3]; w];
        for y in 0..h {
            row.copy_from_slice(&self.px[y * w..(y + 1) * w]);
            for x in 0..w {
                let mut s = [0f32; 3];
                for (k, c) in K.iter().enumerate() {
                    let q = row[(x + k).saturating_sub(2).min(w - 1)];
                    for i in 0..3 {
                        s[i] += c * q[i];
                    }
                }
                self.px[y * w + x] = s;
            }
        }
        // Down the columns with the last few rows kept aside.
        let mut old: VecDeque<Vec<[f32; 3]>> = (0..3).map(|_| self.px[..w].to_vec()).collect();
        for y in 1..3 {
            old.push_back(self.px[y.min(h - 1) * w..(y.min(h - 1) + 1) * w].to_vec());
        }
        for y in 0..h {
            for x in 0..w {
                let mut s = [0f32; 3];
                for (k, c) in K.iter().enumerate() {
                    for i in 0..3 {
                        s[i] += c * old[k][x][i];
                    }
                }
                self.px[y * w + x] = s;
            }
            old.pop_front();
            let n = (y + 3).min(h - 1);
            old.push_back(if n > y { self.px[n * w..(n + 1) * w].to_vec() } else { old[3].clone() });
        }
    }

    fn at(&self, p: P2) -> [f32; 3] {
        let x = (p[0] - 0.5).clamp(0.0, self.w as f64 - 1.001);
        let y = (p[1] - 0.5).clamp(0.0, self.h as f64 - 1.001);
        let (i, j) = (x as usize, y as usize);
        let (u, v) = ((x - i as f64) as f32, (y - j as f64) as f32);
        let q = |a: usize, b: usize| self.px[(j + b).min(self.h - 1) * self.w + (i + a).min(self.w - 1)];
        let (a, b, c, d) = (q(0, 0), q(1, 0), q(0, 1), q(1, 1));
        std::array::from_fn(|k| (a[k] * (1.0 - u) + b[k] * u) * (1.0 - v) + (c[k] * (1.0 - u) + d[k] * u) * v)
    }

    /// How fast color changes at each pixel.
    fn slope(&self) -> Vec<f32> {
        let (w, h) = (self.w, self.h);
        let mut g = vec![0f32; w * h];
        for y in 0..h {
            let (u, d) = (y.saturating_sub(1) * w, (y + 1).min(h - 1) * w);
            for x in 0..w {
                let (l, r) = (self.px[y * w + x.saturating_sub(1)], self.px[y * w + (x + 1).min(w - 1)]);
                let (a, b) = (self.px[u + x], self.px[d + x]);
                let mut s = 0.0;
                for k in 0..3 {
                    s += (r[k] - l[k]).powi(2) + (b[k] - a[k]).powi(2);
                }
                g[y * w + x] = s.sqrt() / 2.0;
            }
        }
        g
    }
}

/// The background as a smooth surface in each color, so uneven light and
/// darker corners don't count as tools.
struct Ground {
    k: [[f64; 6]; 3],
    /// Spread of what is left over.
    noise: f32,
    size: f64,
}

impl Ground {
    fn terms(&self, x: usize, y: usize) -> [f64; 6] {
        let (u, v) = (x as f64 / self.size - 0.5, y as f64 / self.size - 0.5);
        [1.0, u, v, u * u, u * v, v * v]
    }
    fn at(&self, x: usize, y: usize) -> [f32; 3] {
        let t = self.terms(x, y);
        std::array::from_fn(|c| (0..6).map(|i| self.k[c][i] * t[i]).sum::<f64>() as f32)
    }

    fn learn(p: &Pic, on: &[bool]) -> Option<Ground> {
        let step = (((p.w * p.h) as f64 / 40_000.0).sqrt() as usize).max(1);
        let mut spots = vec![];
        for y in (step / 2..p.h).step_by(step) {
            for x in (step / 2..p.w).step_by(step) {
                if on[y * p.w + x] {
                    spots.push((x, y, p.px[y * p.w + x]));
                }
            }
        }
        if spots.len() < 50 {
            return None;
        }
        // The most common color is the background.
        let mut bins = std::collections::HashMap::<[i32; 3], usize>::new();
        for (_, _, c) in &spots {
            *bins.entry([(c[0] / 4.0).round() as i32, (c[1] / 5.0).round() as i32, (c[2] / 5.0).round() as i32]).or_default() += 1;
        }
        let around = |b: &[i32; 3]| {
            let mut n = 0;
            for i in 0..27 {
                let d = [i % 3 - 1, i / 3 % 3 - 1, i / 9 - 1];
                n += bins.get(&[b[0] + d[0], b[1] + d[1], b[2] + d[2]]).copied().unwrap_or(0);
            }
            n
        };
        let top = bins.keys().max_by_key(|b| (around(b), **b))?;
        let mut g = Ground {
            k: [[0.0; 6]; 3],
            noise: 4.0,
            size: p.w.max(p.h) as f64,
        };
        for c in 0..3 {
            g.k[c][0] = top[c] as f64 * [4.0, 5.0, 5.0][c];
        }
        for round in 0..9 {
            let wide = if round < 3 { 9.0 } else { (g.noise * 3.5).clamp(4.0, 12.0) };
            let mut a = [[0.0; 6]; 6];
            let mut b = [[0.0; 6]; 3];
            let mut left: Vec<f32> = vec![];
            for (x, y, c) in &spots {
                let e = g.at(*x, *y);
                let d = far(*c, e);
                if d > wide {
                    continue;
                }
                left.push(d);
                let t = g.terms(*x, *y);
                for i in 0..6 {
                    for j in 0..6 {
                        a[i][j] += t[i] * t[j];
                    }
                    for k in 0..3 {
                        b[k][i] += t[i] * c[k] as f64;
                    }
                }
            }
            if left.len() < 40 {
                return None;
            }
            // A little stiffness keeps the surface sane where nothing is seen.
            let n = left.len() as f64;
            for (i, r) in a.iter_mut().enumerate() {
                r[i] += n * [0.0, 1e-4, 1e-4, 6e-4, 6e-4, 6e-4][i];
            }
            for (k, b) in b.iter().enumerate() {
                if let Some(s) = solve(a, *b) {
                    g.k[k] = s;
                }
            }
            left.sort_by(f32::total_cmp);
            g.noise = (left[left.len() / 2] / 1.54).max(0.3);
        }
        Some(g)
    }
}

fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

fn solve(mut a: [[f64; 6]; 6], mut b: [f64; 6]) -> Option<[f64; 6]> {
    for c in 0..6 {
        let p = (c..6).max_by(|i, j| a[*i][c].abs().total_cmp(&a[*j][c].abs()))?;
        a.swap(c, p);
        b.swap(c, p);
        if a[c][c].abs() < 1e-12 {
            return None;
        }
        for r in 0..6 {
            if r != c {
                let k = a[r][c] / a[c][c];
                for j in c..6 {
                    a[r][j] -= k * a[c][j];
                }
                b[r] -= k * b[c];
            }
        }
    }
    Some(std::array::from_fn(|i| b[i] / a[i][i]))
}

fn paint(poly: &[P2], w: usize, h: usize, mut each: impl FnMut(usize)) {
    let (lo, hi) = poly.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
    for y in (lo - 0.5).ceil().max(0.0) as usize..((hi + 0.5).floor().max(0.0) as usize).min(h) {
        let v = y as f64 + 0.5;
        let mut xs: Vec<f64> = (0..poly.len())
            .map(|i| (poly[i], poly[(i + 1) % poly.len()]))
            .filter(|(a, b)| (a[1] > v) != (b[1] > v))
            .map(|(a, b)| a[0] + (v - a[1]) / (b[1] - a[1]) * (b[0] - a[0]))
            .collect();
        xs.sort_by(f64::total_cmp);
        for c in xs.as_chunks::<2>().0 {
            for x in (c[0] - 0.5).ceil().max(0.0) as usize..((c[1] + 0.5).floor().max(0.0) as usize).min(w) {
                each(y * w + x);
            }
        }
    }
}

/// An outline moved in or out from its middle by some pixels.
fn swell(p: &[P2], by: f64) -> Vec<P2> {
    let n = p.len() as f64;
    let c = [p.iter().map(|q| q[0]).sum::<f64>() / n, p.iter().map(|q| q[1]).sum::<f64>() / n];
    p.iter()
        .map(|q| {
            let l = (q[0] - c[0]).hypot(q[1] - c[1]).max(1.0);
            [q[0] + (q[0] - c[0]) / l * by, q[1] + (q[1] - c[1]) / l * by]
        })
        .collect()
}

const TOOL: u8 = 1;
const BACK: u8 = 2;

pub fn find(ask: &Ask, rgba: &[u8], marks: Option<&[u8]>) -> Result<Found, String> {
    let (w, h) = (ask.w, ask.h);
    if w < 40 || h < 40 || rgba.len() < w * h * 4 || marks.is_some_and(|m| m.len() < w * h) {
        return Err("That photo is too small.".into());
    }
    let pic = lab(rgba, w, h);
    let mut on = vec![ask.inside.len() < 3; w * h];
    if ask.inside.len() >= 3 {
        let r = (w.max(h) as f64 / 440.0).max(4.0);
        paint(&swell(&ask.inside, -r), w, h, |i| on[i] = true);
    }
    for s in &ask.skip {
        paint(&swell(s, 5.0), w, h, |i| on[i] = false);
    }
    let ground = Ground::learn(&pic, &on).ok_or("I can’t make out a plain background. Use a sheet of paper or a clean bench behind the tools.")?;
    let g = pic.slope();
    let sense = ask.sense.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * sense;
    let n = ground.noise;
    let sure = mix(26.0, 9.0).max(n * 5.0);
    let plain = mix(6.5, 2.6).max(n * 2.6);
    let wall = mix(3.4, 1.3).max(n * 1.6);
    let deep = mix(46.0, 30.0);

    // 1. What can be told from color alone.
    let mut is = vec![0u8; w * h];
    let mut off = vec![0f32; w * h];
    let mut shades = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if !on[i] {
                is[i] = BACK;
                continue;
            }
            let (c, b) = (pic.px[i], ground.at(x, y));
            let dark = b[0] - c[0];
            // Less light dims every color by the same share.
            let dim = ((c[0] + 16.0) / (b[0] + 16.0)).clamp(0.0, 1.0);
            let tint = (c[1] - b[1] * dim).hypot(c[2] - b[2] * dim);
            let d = far(c, b);
            off[i] = d;
            // Shadows are darker with little change of color.
            let shade = dark > 0.0 && tint < 3.0 + n + dark * 0.2;
            shades[i] = shade && dark < deep.min(b[0] * 0.72);
            if d < plain {
                is[i] = BACK;
            } else if if shade { dark > deep.min(b[0] * 0.72) } else { d > sure } {
                is[i] = TOOL;
            }
        }
    }

    // Shine on a tool can match the background. Real background lies in big
    // connected areas, so small patches of it are not to be trusted.
    small(&mut is, &on, w, h, w * h / 250);

    // Steel can be as gray as a shadow. But a tool's edge against clean
    // background is sharp, and the outside of a soft shadow is not.
    let sharp = mix(5.0, 2.6).max(n * 3.0);
    const REACH: usize = 4;
    const PAST: usize = REACH + 2;
    let mut inner = vec![];
    for y in PAST..h.saturating_sub(PAST) {
        for x in PAST..w - PAST {
            let i = y * w + x;
            if is[i] != 0 || g[i] > sharp {
                continue;
            }
            let edge = [1isize, -1, w as isize, -(w as isize)].iter().any(|s| {
                let at = |k: usize| (i as isize + s * k as isize) as usize;
                // Halfway between a bright tool and its shadow a pixel can match the
                // background by chance, so look for a calm stretch of it.
                (REACH..=PAST).all(|k| is[at(k)] == BACK && on[at(k)] && g[at(k)] < sharp) && (1..REACH).any(|k| g[at(k)] > sharp)
            });
            if edge {
                inner.push(i);
            }
        }
    }
    for i in inner {
        is[i] = TOOL;
    }

    // 2. From the background, walk over everything without a sharp edge.
    // What it can't reach is shut in by edges, so it belongs to a tool, unless
    // it could be a shadow that falls on some pattern.
    let mut open = vec![false; w * h];
    let mut todo: Vec<usize> = (0..w * h).filter(|i| is[*i] == BACK && g[*i] < wall).collect();
    for i in &todo {
        open[*i] = true;
    }
    while let Some(i) = todo.pop() {
        for j in beside(i, w, h) {
            if !open[j] && is[j] != TOOL && g[j] < wall {
                open[j] = true;
                todo.push(j);
            }
        }
    }
    // Shadows reached that way show what light does to color in this photo: so
    // much shift for so much darkness. What is off by more is no shadow.
    let shift = |i: usize| {
        let (c, b) = (pic.px[i], ground.at(i % w, i / w));
        let dim = ((c[0] + 16.0) / (b[0] + 16.0)).clamp(0.0, 1.0);
        (b[0] - c[0], c[1] - b[1] * dim, c[2] - b[2] * dim)
    };
    let mut shut = vec![false; w * h];
    let step = (w * h / 400_000).max(1);
    let soft: Vec<(f32, f32, f32)> = (0..w * h).step_by(step).filter(|i| open[*i] && on[*i] && is[*i] == 0 && shades[*i]).map(shift).filter(|s| s.0 > plain.max(4.0)).collect();
    if soft.len() > 200 {
        let mid = |mut v: Vec<f32>, q: f32| {
            v.sort_by(f32::total_cmp);
            v[((v.len() - 1) as f32 * q) as usize]
        };
        let (ka, kb) = (mid(soft.iter().map(|s| s.1 / s.0).collect(), 0.5), mid(soft.iter().map(|s| s.2 / s.0).collect(), 0.5));
        let miss = |s: (f32, f32, f32)| (s.1 - ka * s.0).hypot(s.2 - kb * s.0);
        let limit = (mid(soft.iter().map(|s| miss(*s)).collect(), 0.5) * 3.5).max(2.4 + n);
        for i in 0..w * h {
            shut[i] = is[i] == 0 && on[i] && g[i] < sharp && miss(shift(i)) > limit;
        }
    }
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            shut[i] |= is[i] == 0 && !open[i] && !shades[i] && g[i] < wall && beside(i, w, h).all(|j| !open[j]);
        }
    }
    // A few pixels between a shadow and an edge say nothing.
    let least = ((w * h) as f64 * 1.2e-4).max(60.0);
    for s in 0..w * h {
        if !shut[s] {
            continue;
        }
        shut[s] = false;
        let (mut patch, mut k) = (vec![s], 0);
        while k < patch.len() {
            for j in beside(patch[k], w, h) {
                if shut[j] {
                    shut[j] = false;
                    patch.push(j);
                }
            }
            k += 1;
        }
        if patch.len() as f64 > least / 3.0 {
            for i in patch {
                is[i] = TOOL;
            }
        }
    }

    // 3. Brush marks win. Near them nothing is certain, so the edge is
    // looked for again there.
    if let Some(m) = marks {
        let r = (w.max(h) / 160).max(5);
        for kind in [TOOL, BACK] {
            let mut near: Vec<usize> = (0..w * h).filter(|i| m[*i] == kind).collect();
            let mut seen = vec![false; if near.is_empty() { 0 } else { w * h }];
            for i in &near {
                seen[*i] = true;
            }
            for k in 0..if kind == TOOL { r * 4 } else { r } {
                let mut next = vec![];
                for i in near {
                    for j in beside(i, w, h) {
                        if !seen[j] {
                            seen[j] = true;
                            next.push(j);
                            // Farther out, only what was close to call anyway.
                            let unsure = k < r || off[j] > (plain * 0.4).max(n * 1.6);
                            if is[j] != kind && on[j] && unsure {
                                is[j] = 0;
                            }
                        }
                    }
                }
                near = next;
            }
        }
        for i in 0..w * h {
            if m[i] != 0 && on[i] {
                is[i] = m[i];
            }
        }
    }

    // 4. Both sides spread, always over the gentlest ground first.
    let level = |v: f32| (v * 10.0).min(255.0) as usize;
    let mut wait: Vec<VecDeque<u32>> = (0..256).map(|_| VecDeque::new()).collect();
    for i in 0..w * h {
        if is[i] != 0 && beside(i, w, h).any(|j| is[j] == 0) {
            wait[level(g[i])].push_back(i as u32);
        }
    }
    let mut at = 0;
    while at < 256 {
        let Some(i) = wait[at].pop_front() else {
            at += 1;
            continue;
        };
        let i = i as usize;
        for j in beside(i, w, h) {
            if is[j] == 0 {
                is[j] = is[i];
                wait[level(g[j]).max(at)].push_back(j as u32);
            }
        }
    }

    // 5. Drop hairs and specks, then follow each piece's edge.
    open_up(&mut is, w, h);
    let mut group = vec![0u32; w * h];
    let mut count = 0;
    let mut pieces = vec![];
    for s in 0..w * h {
        if is[s] != TOOL || group[s] != 0 {
            continue;
        }
        count += 1;
        group[s] = count;
        let (mut todo, mut size, mut clipped) = (vec![s], 0, false);
        while let Some(i) = todo.pop() {
            size += 1;
            let (x, y) = (i % w, i / w);
            clipped |= x < 2 || y < 2 || x + 3 > w || y + 3 > h;
            for j in beside(i, w, h) {
                clipped |= !on[j];
                if is[j] == TOOL && group[j] == 0 {
                    group[j] = count;
                    todo.push(j);
                }
            }
        }
        if (size as f64) < least {
            continue;
        }
        let edge = follow(&group, count, s, w, h);
        let fine = sharpen(&pic, &edge);
        let area = ol::area_of(&fine).abs();
        pieces.push(Piece {
            oval: oval(&fine),
            pts: thin(&fine, 0.12),
            area,
            clipped,
        });
    }
    pieces.sort_by(|a, b| b.area.total_cmp(&a.area));

    // The background itself may be a sheet on a bench.
    let mut quads: Vec<[P2; 4]> = pieces.iter().filter_map(|p| corners(&ol::hull(&p.pts), least * 6.0)).collect();
    if ask.inside.is_empty() {
        let mut rim = vec![];
        for y in (0..h).step_by(2) {
            let r = &is[y * w..(y + 1) * w];
            if let (Some(a), Some(b)) = (r.iter().position(|v| *v == BACK), r.iter().rposition(|v| *v == BACK)) {
                rim.push([a as f64, y as f64 + 0.5]);
                rim.push([b as f64 + 1.0, y as f64 + 0.5]);
            }
        }
        if rim.len() > 40
            && let Some(q) = corners(&ol::hull(&rim), least * 6.0)
        {
            quads.push(q);
        }
    }
    // The whole photo is not a sheet.
    let m = 4.0;
    quads.retain(|q| q.iter().filter(|p| p[0] < m || p[1] < m || p[0] > w as f64 - m || p[1] > h as f64 - m).count() < 2);
    quads.sort_by(|a, b| ol::area_of(b).abs().total_cmp(&ol::area_of(a).abs()));
    Ok(Found { pieces, quads, rough: n })
}

fn beside(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % w, i / w);
    [(x > 0).then(|| i - 1), (x + 1 < w).then_some(i + 1), (y > 0).then(|| i.wrapping_sub(w)), (y + 1 < h).then_some(i + w)].into_iter().flatten()
}

/// Forgets patches of background smaller than `least` pixels.
fn small(is: &mut [u8], on: &[bool], w: usize, h: usize, least: usize) {
    let mut seen = vec![false; w * h];
    for s in 0..w * h {
        if is[s] != BACK || seen[s] || !on[s] {
            continue;
        }
        seen[s] = true;
        let (mut patch, mut k) = (vec![s], 0);
        while k < patch.len() {
            for j in beside(patch[k], w, h) {
                if is[j] == BACK && on[j] && !seen[j] {
                    seen[j] = true;
                    patch.push(j);
                }
            }
            k += 1;
        }
        if patch.len() < least {
            for i in patch {
                is[i] = 0;
            }
        }
    }
}

/// Takes one pixel off all round and puts it back, which removes hairs.
fn open_up(is: &mut [u8], w: usize, h: usize) {
    let core: Vec<bool> = (0..w * h).map(|i| is[i] == TOOL && beside(i, w, h).all(|j| is[j] == TOOL)).collect();
    for i in 0..w * h {
        if is[i] == TOOL && !core[i] && !beside(i, w, h).any(|j| core[j]) {
            is[i] = BACK;
        }
    }
}

/// Walks along the outside of a group from its topmost pixel.
fn follow(group: &[u32], id: u32, first: usize, w: usize, h: usize) -> Vec<P2> {
    let has = |x: i64, y: i64| x >= 0 && y >= 0 && x < w as i64 && y < h as i64 && group[y as usize * w + x as usize] == id;
    let start = ((first % w) as i64, (first / w) as i64);
    let step = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    // The pixel to the right of travel and the one to the left.
    let right = [(0, 0), (-1, 0), (-1, -1), (0, -1)];
    let left = [(0, -1), (0, 0), (-1, 0), (-1, -1)];
    let (mut x, mut y, mut d) = (start.0, start.1, 0usize);
    let mut out = vec![];
    loop {
        let (sx, sy) = step[d];
        out.push([x as f64 + sx as f64 / 2.0, y as f64 + sy as f64 / 2.0]);
        x += sx;
        y += sy;
        d = if !has(x + right[d].0, y + right[d].1) {
            (d + 1) % 4
        } else if has(x + left[d].0, y + left[d].1) {
            (d + 3) % 4
        } else {
            d
        };
        if (x, y) == start && d == 0 || out.len() > 4 * w * h {
            return out;
        }
    }
}

fn smooth<const N: usize>(v: &[[f64; N]], sigma: f64) -> Vec<[f64; N]> {
    let r = ((sigma * 2.6).ceil() as usize).min(v.len() / 2);
    let k: Vec<f64> = (0..=r).map(|i| (-0.5 * (i as f64 / sigma).powi(2)).exp()).collect();
    let sum = k[0] + 2.0 * k[1..].iter().sum::<f64>();
    let n = v.len();
    (0..n)
        .map(|i| {
            let mut s = v[i].map(|x| x * k[0]);
            for j in 1..=r {
                let (a, b) = (v[(i + n - j) % n], v[(i + j) % n]);
                for c in 0..N {
                    s[c] += k[j] * (a[c] + b[c]);
                }
            }
            s.map(|x| x / sum)
        })
        .collect()
}

/// Moves the pixel edge to where color changes fastest, between pixels.
fn sharpen(pic: &Pic, edge: &[P2]) -> Vec<P2> {
    let n = edge.len();
    if n < 12 {
        return edge.to_vec();
    }
    let base = smooth(edge, 1.4);
    let way = smooth(edge, 2.6);
    const S: f64 = 0.5;
    const R: i32 = 6;
    let mut off: Vec<f64> = vec![0.0; n];
    for i in 0..n {
        let (a, b) = (way[(i + n - 2) % n], way[(i + 2) % n]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        let out = [(b[1] - a[1]) / l, -(b[0] - a[0]) / l];
        let c: Vec<[f32; 3]> = (-R..=R).map(|k| pic.at([base[i][0] + out[0] * k as f64 * S, base[i][1] + out[1] * k as f64 * S])).collect();
        let e: Vec<f64> = (1..c.len() - 1).map(|k| far(c[k + 1], c[k - 1]) as f64).collect();
        let m = (0..e.len()).max_by(|p, q| (e[*p] - 0.02 * e[*p] * (*p as f64 - (R - 1) as f64).abs()).total_cmp(&(e[*q] - 0.02 * e[*q] * (*q as f64 - (R - 1) as f64).abs()))).unwrap();
        if e[m] < 1.5 {
            continue;
        }
        let fine = if m > 0 && m + 1 < e.len() {
            let (p, q, r) = (e[m - 1], e[m], e[m + 1]);
            let d = p - 2.0 * q + r;
            if d.abs() > 1e-9 { ((p - r) / (2.0 * d)).clamp(-0.5, 0.5) } else { 0.0 }
        } else {
            0.0
        };
        off[i] = (m as f64 - (R - 1) as f64 + fine) * S;
    }
    // One wild pixel must not pull the edge.
    let calm: Vec<[f64; 1]> = (0..n)
        .map(|i| {
            let mut v: Vec<f64> = (0..7).map(|k| off[(i + n + k - 3) % n]).collect();
            v.sort_by(f64::total_cmp);
            [v[3]]
        })
        .collect();
    let calm = smooth(&calm, 1.5);
    let moved: Vec<P2> = (0..n)
        .map(|i| {
            let (a, b) = (way[(i + n - 2) % n], way[(i + 2) % n]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
            [base[i][0] + (b[1] - a[1]) / l * calm[i][0], base[i][1] - (b[0] - a[0]) / l * calm[i][0]]
        })
        .collect();
    smooth(&moved, 1.0)
}

/// Leaves out points that a straight line passes within `tol` of.
fn thin(p: &[P2], tol: f64) -> Vec<P2> {
    fn part(p: &[P2], a: usize, b: usize, tol: f64, keep: &mut [bool]) {
        let (mut far, mut at) = (tol, 0);
        for i in a + 1..b {
            let d = ol::to_line(p[i], p[a], p[b % p.len()]);
            if d > far {
                (far, at) = (d, i);
            }
        }
        if at > 0 {
            keep[at] = true;
            part(p, a, at, tol, keep);
            part(p, at, b, tol, keep);
        }
    }
    let n = p.len();
    if n < 8 {
        return p.to_vec();
    }
    let mut keep = vec![false; n];
    for q in 0..4 {
        keep[q * n / 4] = true;
    }
    for q in 0..4 {
        part(p, q * n / 4, (q + 1) * n / 4, tol, &mut keep);
    }
    (0..n).filter(|i| keep[*i]).map(|i| p[i]).collect()
}

/// The oval with the same area and spread as an outline.
pub(crate) fn oval(p: &[P2]) -> [f64; 6] {
    let o = p[0];
    let (mut a, mut x, mut y, mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        let (x0, y0, x1, y1) = (q[0] - o[0], q[1] - o[1], r[0] - o[0], r[1] - o[1]);
        let c = x0 * y1 - x1 * y0;
        a += c / 2.0;
        x += (x0 + x1) * c / 6.0;
        y += (y0 + y1) * c / 6.0;
        xx += (x0 * x0 + x0 * x1 + x1 * x1) * c / 12.0;
        yy += (y0 * y0 + y0 * y1 + y1 * y1) * c / 12.0;
        xy += (x0 * y1 + 2.0 * x0 * y0 + 2.0 * x1 * y1 + x1 * y0) * c / 24.0;
    }
    if a.abs() < 1.0 {
        return [0.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    }
    let (cx, cy) = (x / a, y / a);
    let (sx, sy, sc) = (xx / a - cx * cx, yy / a - cy * cy, xy / a - cx * cy);
    let (m, d) = ((sx + sy) / 2.0, ((sx - sy) / 2.0).hypot(sc));
    let (ra, rb) = (2.0 * (m + d).max(0.0).sqrt(), 2.0 * (m - d).max(0.0).sqrt());
    let rot = 0.5 * (2.0 * sc).atan2(sx - sy);
    let (s, c) = rot.sin_cos();
    let c0 = [cx + o[0], cy + o[1]];
    let miss = p
        .iter()
        .map(|q| {
            let (u, v) = (q[0] - c0[0], q[1] - c0[1]);
            ((((u * c + v * s) / ra).hypot((v * c - u * s) / rb.max(1e-6))) - 1.0).powi(2)
        })
        .sum::<f64>()
        / p.len() as f64;
    [c0[0], c0[1], ra, rb, rot, miss.sqrt()]
}

/// Four corners, if that is what a shape has. Clockwise from the back left.
fn corners(h: &[P2], least: f64) -> Option<[P2; 4]> {
    let all = ol::area_of(h).abs();
    if h.len() < 4 || all < least {
        return None;
    }
    // Take away the corner that matters least until four are left.
    let mut p = h.to_vec();
    while p.len() > 4 {
        let n = p.len();
        let cost = |i: usize| ol::area_of(&[p[(i + n - 1) % n], p[i], p[(i + 1) % n]]).abs();
        let i = (0..n).min_by(|a, b| cost(*a).total_cmp(&cost(*b)))?;
        p.remove(i);
    }
    if ol::area_of(&p).abs() < all * 0.93 {
        return None;
    }
    Some(order([p[0], p[1], p[2], p[3]]))
}

/// Clockwise as seen, starting at the corner nearest the top left.
pub fn order(mut p: [P2; 4]) -> [P2; 4] {
    // Y runs down in a photo, so a positive area is clockwise there.
    if ol::area_of(&p) < 0.0 {
        p.reverse();
    }
    let k = (0..4).min_by(|a, b| (p[*a][0] + p[*a][1]).total_cmp(&(p[*b][0] + p[*b][1]))).unwrap();
    p.rotate_left(k);
    p
}

/// Moves roughly placed corners onto the real ones, by finding each side's
/// edge between them.
pub fn settle(w: usize, h: usize, rgba: &[u8], pts: [P2; 4]) -> Result<[P2; 4], String> {
    if rgba.len() < w * h * 4 {
        return Err("That photo is too small.".into());
    }
    let pic = lab(rgba, w, h);
    let mut now = pts;
    for reach in [(w.max(h) as f64 / 90.0).max(8.0), 6.0] {
        let mut lines = vec![];
        for i in 0..4 {
            let (a, b) = (now[i], now[(i + 1) % 4]);
            let l = (b[0] - a[0]).hypot(b[1] - a[1]);
            if l < 20.0 {
                return Ok(pts);
            }
            let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            let out = [u[1], -u[0]];
            let mut hits: Vec<P2> = vec![];
            for k in 0..80 {
                // Cards have round corners, so stay off the ends.
                let t = l * (0.1 + 0.8 * k as f64 / 79.0);
                let c = [a[0] + u[0] * t, a[1] + u[1] * t];
                let m = (reach / 0.5) as i32;
                let line: Vec<[f32; 3]> = (-m - 1..=m + 1).map(|s| pic.at([c[0] + out[0] * s as f64 * 0.5, c[1] + out[1] * s as f64 * 0.5])).collect();
                let e: Vec<f64> = (1..line.len() - 1).map(|s| far(line[s + 1], line[s - 1]) as f64).collect();
                // Nearest strong edge, not merely the strongest.
                let top = e.iter().copied().fold(0.0, f64::max);
                if top < 2.0 {
                    continue;
                }
                let s = (0..e.len()).max_by(|p, q| {
                    let score = |s: usize| e[s] * (1.0 - 0.35 * (s as f64 - m as f64).abs() / m as f64);
                    score(*p).total_cmp(&score(*q))
                });
                let s = s.unwrap();
                let fine = if s > 0 && s + 1 < e.len() {
                    let d = e[s - 1] - 2.0 * e[s] + e[s + 1];
                    if d.abs() > 1e-9 { ((e[s - 1] - e[s + 1]) / (2.0 * d)).clamp(-0.5, 0.5) } else { 0.0 }
                } else {
                    0.0
                };
                let off = (s as f64 - m as f64 + fine) * 0.5;
                hits.push([t, off]);
            }
            // Best straight line, letting go of points that don't agree.
            let (mut k0, mut k1) = (0.0, 0.0);
            let mut tight = f64::MAX;
            for _ in 0..12 {
                let use_: Vec<&P2> = hits.iter().filter(|q| (q[1] - k0 - k1 * q[0]).abs() < tight).collect();
                if use_.len() < 20 {
                    break;
                }
                let n = use_.len() as f64;
                let (mt, mo) = (use_.iter().map(|q| q[0]).sum::<f64>() / n, use_.iter().map(|q| q[1]).sum::<f64>() / n);
                let (mut c, mut v) = (0.0, 0.0);
                for q in &use_ {
                    c += (q[0] - mt) * (q[1] - mo);
                    v += (q[0] - mt).powi(2);
                }
                k1 = c / v.max(1e-9);
                k0 = mo - k1 * mt;
                let mut left: Vec<f64> = hits.iter().map(|q| (q[1] - k0 - k1 * q[0]).abs()).collect();
                left.sort_by(f64::total_cmp);
                tight = (left[left.len() / 2] * 3.0).max(0.4);
            }
            let at = |t: f64| [a[0] + u[0] * t + out[0] * (k0 + k1 * t), a[1] + u[1] * t + out[1] * (k0 + k1 * t)];
            lines.push((at(0.0), at(l)));
        }
        let mut next = now;
        for i in 0..4 {
            let ((a, b), (c, d)) = (lines[(i + 3) % 4], lines[i]);
            let (r, s) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
            let x = r[0] * s[1] - r[1] * s[0];
            if x.abs() > 1e-6 {
                let t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / x;
                next[i] = [a[0] + r[0] * t, a[1] + r[1] * t];
            }
        }
        // A corner that jumped away was not a corner.
        for i in 0..4 {
            if (next[i][0] - pts[i][0]).hypot(next[i][1] - pts[i][1]) > w.max(h) as f64 / 40.0 {
                return Ok(pts);
            }
        }
        now = next;
    }
    Ok(now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::Outline;
    use crate::photo::{Known, Lens, shape, tests::camera, view};

    const W: usize = 2000;
    const H: usize = 1500;
    pub struct Thing {
        o: Outline,
        thick: f64,
        color: [f64; 3],
        /// Shine across it, as polished steel has.
        shine: f64,
    }

    /// A photo of things on a bench, with uneven light, soft shadows, a little
    /// blur and sensor noise.
    fn photo(see: &dyn Fn([f64; 3]) -> P2, bench: [f64; 3], sheet: Option<(Vec<P2>, [f64; 3])>, things: &[Thing], noise: f64) -> Vec<u8> {
        const S: usize = 3;
        let cover = |poly: &[P2]| {
            let big: Vec<P2> = poly.iter().map(|p| [p[0] * S as f64, p[1] * S as f64]).collect();
            let mut c = vec![0f32; W * H];
            paint(&big, W * S, H * S, |i| c[(i / (W * S)) / S * W + (i % (W * S)) / S] += 1.0 / (S * S) as f32);
            c
        };
        let blur = |c: &mut Vec<f32>, r: usize| {
            for _ in 0..2 {
                for (n, m, a, b) in [(H, W, W, 1), (W, H, 1, W)] {
                    for i in 0..n {
                        let line: Vec<f32> = (0..m).map(|j| c[i * a + j * b]).collect();
                        let mut s: f32 = line[..r.min(m)].iter().sum();
                        for j in 0..m {
                            s += if j + r < m { line[j + r] } else { 0.0 };
                            c[i * a + j * b] = s / (2 * r + 1) as f32;
                            s -= if j >= r { line[j - r] } else { 0.0 };
                        }
                    }
                }
            }
        };
        let mut px: Vec<[f64; 3]> = vec![bench; W * H];
        let mut lay = |c: &[f32], f: &dyn Fn(usize, [f64; 3]) -> [f64; 3]| {
            for i in 0..W * H {
                if c[i] > 0.0 {
                    let to = f(i, px[i]);
                    for k in 0..3 {
                        px[i][k] += (to[k] - px[i][k]) * c[i] as f64;
                    }
                }
            }
        };
        if let Some((s, color)) = &sheet {
            lay(&cover(s), &|_, _| *color);
        }
        for t in things {
            let at = |z: f64, d: P2| -> Vec<P2> { ol::flat(&t.o, 0.02).iter().map(|p| see([p[0] + d[0], p[1] + d[1], z])).collect() };
            let mut s = cover(&at(0.0, [t.thick * 0.35, -t.thick * 0.25]));
            blur(&mut s, (t.thick * 0.9) as usize + 3);
            lay(&s, &|_, c| c.map(|v| v * 0.62));
        }
        for t in things {
            // The coin is a straight cylinder, so both faces and the wall show.
            let coin = t.thick < 2.0;
            let level = |z: f64| -> Vec<P2> { ol::flat(&t.o, 0.02).iter().map(|p| see([p[0], p[1], z])).collect() };
            let p = if coin { ol::hull(&[level(0.0), level(t.thick)].concat()) } else { level(t.thick / 2.0) };
            lay(&cover(&p), &|i, _| {
                let k = 1.0 + t.shine * ((i % W) as f64 * 0.11 + (i / W) as f64 * 0.02).sin();
                t.color.map(|v| v * k)
            });
        }
        let mut seed = 1u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as f64 / u32::MAX as f64 - 0.5
        };
        let mut out = vec![255u8; W * H * 4];
        for y in 0..H {
            for x in 0..W {
                // Light falls off to one corner.
                let light = 1.0 - 0.28 * ((x as f64 / W as f64 - 0.3).powi(2) + (y as f64 / H as f64 - 0.35).powi(2));
                for k in 0..3 {
                    let v = px[y * W + x][k] * light;
                    let v = if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
                    out[(y * W + x) * 4 + k] = (v * 255.0 + (rnd() + rnd()) * noise).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        out
    }

    /// Saves the photo and what was found, to look at, when DUMP is a folder.
    fn dump(name: &str, img: &[u8], f: &Found) {
        if let Ok(d) = std::env::var("DUMP") {
            std::fs::write(format!("{d}/{name}.rgba"), img).unwrap();
            std::fs::write(format!("{d}/{name}.json"), serde_json::to_string(f).unwrap()).unwrap();
        }
    }

    fn put(o: Outline, x: f64, y: f64, turn: f64) -> Outline {
        ol::placed(&o, false, turn, x, y)
    }
    fn wrench(l: f64) -> Outline {
        let a = ol::joined(&ol::rect(10.0, l - 30.0, 2.0), &put(ol::round(26.0), 0.0, l / 2.0 - 13.0, 0.0)).unwrap().0;
        ol::joined(&a, &put(ol::round(30.0), 0.0, -l / 2.0 + 15.0, 0.0)).unwrap().0
    }
    const LENS: Lens = Lens { w: W as f64, h: H as f64, f35: Some(26.0), height: None };
    const PAPER: [f64; 3] = [0.82, 0.82, 0.80];
    const BENCH: [f64; 3] = [0.11, 0.12, 0.13];

    /// Compares every tool with its traced shape and returns the worst miss.
    fn check(name: &str, things: &[Thing], f: &Found, v: &crate::photo::View) -> f64 {
        let mut worst = 0f64;
        for t in things {
            let (c, l, w, _) = ol::snug(&ol::flat(&t.o, 0.02));
            let near = f.pieces.iter().filter_map(|p| shape(v, &p.pts, t.thick, 0.15, false).ok()).min_by(|a, b| {
                let d = |s: &crate::photo::Traced| (s.at[0] - c[0]).hypot(s.at[1] - c[1]);
                d(a).total_cmp(&d(b))
            });
            let s = near.unwrap_or_else(|| panic!("{name}: nothing traced"));
            // Scale from a coin has no idea where the sheet's middle is, so
            // only sizes are compared.
            let area = ol::area(&s.outline) / ol::area(&t.o).abs() - 1.0;
            eprintln!("{name}: {l:.1} x {w:.1} came out {:+.2} x {:+.2} mm, area {:+.1}%, {} pieces", s.length - l, s.width - w, area * 100.0, s.outline.len());
            worst = worst.max((s.length - l).abs()).max((s.width - w).abs());
        }
        worst
    }

    fn tools() -> Vec<Thing> {
        vec![
            Thing { o: put(wrench(180.0), -70.0, 0.0, 4.0), thick: 8.0, color: [0.34, 0.35, 0.36], shine: 0.35 },
            Thing { o: put(ol::rect(32.0, 110.0, 12.0), -20.0, -30.0, -8.0), thick: 30.0, color: [0.55, 0.06, 0.05], shine: 0.1 },
            Thing { o: put(ol::rect(7.0, 150.0, 1.0), 20.0, 10.0, 0.0), thick: 6.0, color: [0.03, 0.03, 0.035], shine: 0.2 },
            Thing { o: put(ol::rect(26.0, 160.0, 9.0), 60.0, 0.0, 12.0), thick: 20.0, color: [0.02, 0.10, 0.32], shine: 0.15 },
        ]
    }

    #[test]
    fn tools_on_a_sheet_of_paper_come_out_true() {
        let (sw, sl) = (215.9, 279.4);
        for (h, tilt, lean) in [(620.0, 0.0, 0.0), (700.0, 9.0, 30.0)] {
            let see = camera(h, tilt, lean);
            let sheet = [[-sw / 2.0, sl / 2.0], [sw / 2.0, sl / 2.0], [sw / 2.0, -sl / 2.0], [-sw / 2.0, -sl / 2.0]].map(|p| see([p[0], p[1], 0.0]));
            let img = photo(&see, BENCH, Some((sheet.to_vec(), PAPER)), &tools(), 5.0);
            let ask = Ask { w: W, h: H, sense: 0.5, ..Default::default() };
            let first = find(&ask, &img, None).unwrap();
            assert!(!first.quads.is_empty(), "no sheet");
            let pts = settle(W, H, &img, first.quads[0]).unwrap();
            for i in 0..4 {
                let d = (pts[i][0] - sheet[i][0]).hypot(pts[i][1] - sheet[i][1]);
                assert!(d < 0.5, "corner {i} is {d} px off");
            }
            let v = view(&Known::Rect { pts, w: sw, l: sl }, &LENS).unwrap();
            let f = find(&Ask { inside: pts.to_vec(), ..ask }, &img, None).unwrap();
            dump(&format!("sheet{tilt}"), &img, &f);
            assert_eq!(f.pieces.len(), 4, "tilt {tilt}");
            let worst = check(&format!("sheet, {tilt} deg"), &tools(), &f, &v);
            assert!(worst < 0.8, "{worst}");
        }
    }

    #[test]
    fn a_coin_beside_the_tools_is_enough() {
        for (name, bench) in [("light bench", [0.62, 0.60, 0.55]), ("blue mat", [0.10, 0.22, 0.45])] {
            let see = camera(600.0, 2.0, 0.0);
            let mut all = tools();
            if name == "blue mat" {
                all.pop();
            }
            let coin = Thing { o: put(ol::round(24.26), 110.0, 70.0, 0.0), thick: 1.75, color: [0.42, 0.41, 0.38], shine: 0.1 };
            all.push(coin);
            let img = photo(&see, bench, None, &all, 5.0);
            all.pop();
            let ask = Ask { w: W, h: H, sense: 0.5, ..Default::default() };
            let f = find(&ask, &img, None).unwrap();
            dump(name, &img, &f);
            assert_eq!(f.pieces.len(), all.len() + 1, "{name}");
            let c = f.pieces.iter().filter(|p| p.oval[5] < 0.02 && p.oval[3] / p.oval[2] > 0.9).collect::<Vec<_>>();
            assert_eq!(c.len(), 1, "{name}: coins");
            let [x, y, a, b, rot, _] = c[0].oval;
            let v = view(&Known::Coin { at: [x, y], a, b, rot, d: 24.26, t: 1.75 }, &LENS).unwrap();
            let worst = check(name, &all, &f, &v);
            assert!(worst < 1.6, "{worst}");
        }
    }

    #[test]
    fn brush_marks_add_and_take_away() {
        let see = camera(600.0, 0.0, 0.0);
        // A second tool so close in color to the paper that it is missed.
        let faint = Thing { o: put(ol::rect(30.0, 90.0, 4.0), 60.0, 0.0, 0.0), thick: 3.0, color: [0.70, 0.70, 0.68], shine: 0.0 };
        let dark = Thing { o: put(ol::rect(30.0, 90.0, 4.0), -60.0, 0.0, 0.0), thick: 3.0, color: [0.05, 0.05, 0.05], shine: 0.0 };
        let img = photo(&see, PAPER, None, &[dark, faint], 3.0);
        let ask = Ask { w: W, h: H, sense: 0.0, marks: true, ..Default::default() };
        let mut m = vec![0u8; W * H];
        let before = find(&ask, &img, Some(&m)).unwrap().pieces.len();
        assert!(before >= 1);
        // A stroke down the middle of it, and one that rubs out the dark tool.
        let (a, b) = (see([60.0, 30.0, 0.0]), see([60.0, -30.0, 0.0]));
        paint(&[[a[0] - 25.0, a[1]], [a[0] + 25.0, a[1]], [b[0] + 25.0, b[1]], [b[0] - 25.0, b[1]]], W, H, |i| m[i] = 1);
        let (a, b) = (see([-80.0, 50.0, 0.0]), see([-40.0, -50.0, 0.0]));
        paint(&[a, [b[0], a[1]], b, [a[0], b[1]]], W, H, |i| m[i] = 2);
        let f = find(&ask, &img, Some(&m)).unwrap();
        dump("brush", &img, &f);
        assert_eq!(f.pieces.len(), 1);
        let v = view(&Known::Line { pts: [see([-50.0, 0.0, 0.0]), see([50.0, 0.0, 0.0])], mm: 100.0 }, &LENS).unwrap();
        let s = shape(&v, &f.pieces[0].pts, 3.0, 0.2, false).unwrap();
        eprintln!("brushed: {:.1} x {:.1}", s.length, s.width);
        assert!((s.width - 30.0).abs() < 3.0 && (s.length - 90.0).abs() < 4.0);
    }
}
