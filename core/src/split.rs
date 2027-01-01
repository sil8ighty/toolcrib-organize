//! Long holders printed in pieces. The tools are shared out over the pieces, so
//! no joint runs through a tool or its number, and everything else lines up.

use crate::bin::Base;
use crate::recipe::*;
use crate::tools::{Rack, Tag};
use crate::units::both;

/// Space between two pieces that stand side by side on a flat base.
pub const APART: f64 = 0.2;
/// How far a link reaches into each piece, and half its width at the joint and
/// at its end.
const DEEP: f64 = 3.6;
const NECK: f64 = 2.6;
const TAIL: f64 = 4.2;
/// Room around a link.
const LOOSE: f64 = 0.15;
/// Added beside each joint when a pocket would otherwise be too close to it.
pub const PAD: f64 = 3.0;

/// One piece of a holder. `x` is its middle, seen from the middle of them all.
pub struct Piece {
    pub x: f64,
    pub w: f64,
    pub nx: f64,
    /// How far its tools move over to stay clear of the joints.
    pub shift: f64,
    pub base: Base,
    /// Which tools of each line it takes: first, and one past the last.
    pub runs: Vec<(usize, usize)>,
}

pub struct Pieces {
    pub list: Vec<Piece>,
    pub w: f64,
    pub d: f64,
    pub ny: f64,
}

impl Rack {
    /// The longest piece the printer can make when it is `d` deep.
    fn longest(&self, d: f64) -> f64 {
        let [a, b] = self.bed;
        if !self.split || !(a.is_finite() && b.is_finite() && a.min(b) >= 40.0) {
            return f64::MAX;
        }
        // Turned whichever way takes the longer piece.
        if d <= a.min(b) || d > a.max(b) { a.max(b) } else { a.min(b) }
    }

    /// Shares lines of tools out over as few pieces as the printer allows.
    /// `need` is the width that tools `a..b` of a line take, edges included.
    pub fn pieces(&self, lines: &[Vec<usize>], need: &dyn Fn(usize, usize, usize) -> f64, d0: f64, pad: f64) -> Pieces {
        let whole: Vec<(usize, usize)> = lines.iter().map(|l| (0, l.len())).collect();
        let widest = |runs: &[(usize, usize)]| {
            runs.iter()
                .enumerate()
                .filter(|(_, r)| r.1 > r.0)
                .map(|(k, r)| need(k, r.0, r.1))
                .fold(0.0, f64::max)
        };
        let (w, d, nx, ny) = self.outline(widest(&whole), d0);
        let cap = self.longest(d);
        let grid = self.base.grid();
        let one = || Pieces {
            list: vec![Piece {
                x: 0.0,
                w,
                nx,
                shift: 0.0,
                base: self.base.clone(),
                runs: whole.clone(),
            }],
            w,
            d,
            ny,
        };
        if w <= cap + 0.001 {
            return one();
        }
        let pad = if grid { 0.0 } else { pad };
        let (pitch, clear) = (self.base.pitch, self.base.clearance);
        let over = self.base.extra().0;
        // The most one piece may need, with whole feet and what hangs past them.
        let most = if grid {
            ((cap - over + clear) / pitch + 1e-6).floor().max(1.0) * pitch - clear
        } else {
            cap - 2.0 * pad
        };
        let share = |limit: f64| -> Vec<Vec<(usize, usize)>> {
            lines
                .iter()
                .enumerate()
                .map(|(k, l)| {
                    let (mut out, mut a) = (vec![], 0);
                    for b in 1..=l.len() {
                        if b == l.len() || need(k, a, b + 1) > limit {
                            out.push((a, b));
                            a = b;
                        }
                    }
                    out
                })
                .collect()
        };
        let count = |limit: f64| share(limit).iter().map(Vec::len).max().unwrap_or(1);
        // A width that was asked for may take more pieces than the tools do.
        let asked = if self.width.is_finite() {
            self.width.clamp(0.0, 1000.0)
        } else {
            0.0
        };
        let long = lines.iter().map(Vec::len).max().unwrap_or(1);
        let n = count(most).max((asked / (most + 2.0 * pad)).ceil() as usize).min(long);
        if n < 2 {
            return one();
        }
        let (mut lo, mut hi) = (0.0, most.max(w));
        for _ in 0..24 {
            let mid = (lo + hi) / 2.0;
            if count(mid) <= n { hi = mid } else { lo = mid }
        }
        let shares = share(hi.min(most));
        let n = shares.iter().map(Vec::len).max().unwrap_or(1);
        let runs: Vec<Vec<(usize, usize)>> = (0..n)
            .map(|p| {
                shares
                    .iter()
                    .zip(lines)
                    .map(|(s, l)| s.get(p).copied().unwrap_or((l.len(), l.len())))
                    .collect()
            })
            .collect();
        let pads = |p: usize| (if p > 0 { pad } else { 0.0 }, if p + 1 < n { pad } else { 0.0 });
        let mut wide: Vec<f64> = runs.iter().enumerate().map(|(p, r)| widest(r) + pads(p).0 + pads(p).1).collect();
        let gap = if grid { clear } else { APART };
        let mut cells = vec![0.0; n];
        if grid {
            // Only the last piece may end on half a foot, so the rest still
            // meet the baseplate cell for cell.
            let step = |p: usize| if self.base.half && p + 1 == n { 0.5 } else { 1.0 };
            for p in 0..n {
                cells[p] = ((wide[p] + clear) / pitch / step(p) - 1e-9).ceil() * step(p);
            }
            let want = ((asked + 0.5 + clear) / pitch + 1e-6).floor();
            while cells.iter().sum::<f64>() + 1.0 <= want + 1e-6 {
                let p = (0..n).min_by(|a, b| cells[*a].total_cmp(&cells[*b])).unwrap();
                cells[p] += 1.0;
            }
            for p in 0..n {
                wide[p] = cells[p] * pitch - clear;
            }
        } else if asked > 0.0 {
            let total = |level: f64| wide.iter().map(|w| w.max(level)).sum::<f64>() + gap * (n - 1) as f64;
            let (mut lo, mut hi) = (0.0, asked);
            for _ in 0..50 {
                let mid = (lo + hi) / 2.0;
                if total(mid) <= asked { lo = mid } else { hi = mid }
            }
            wide.iter_mut().for_each(|w| *w = w.max(lo));
        }
        let mut list = vec![];
        let mut at = 0.0;
        for (p, runs) in runs.into_iter().enumerate() {
            let mut base = self.base.clone();
            if p > 0 {
                base.over[0] = 0.0;
            }
            if p + 1 < n {
                base.over[2] = 0.0;
            }
            let w = wide[p] + base.extra().0;
            list.push(Piece {
                x: at + w / 2.0,
                w,
                nx: cells[p],
                shift: (pads(p).0 - pads(p).1) / 2.0,
                base,
                runs,
            });
            at += w + gap;
        }
        let w = at - gap;
        list.iter_mut().for_each(|p| p.x -= w / 2.0);
        Pieces { list, w, d, ny }
    }

    /// Turns the pieces into parts, each followed by its own labels.
    pub(crate) fn pieced(&self, made: Vec<(f64, String, Node, Vec<Tag>)>, notes: &mut Vec<Note>) -> Vec<Part> {
        if made.len() == 1 {
            let (_, _, body, tags) = made.into_iter().next().unwrap();
            return self.finish(body, tags, notes);
        }
        let mut out = vec![];
        for (x, name, body, tags) in made {
            for mut p in self.finish(body, tags, notes) {
                p.name = if p.role == "label" {
                    format!("Labels, {}", name.to_lowercase())
                } else {
                    name.clone()
                };
                p.node = p.node.across(x);
                out.push(p);
            }
        }
        out
    }

    /// Says how a split holder goes together.
    pub fn say_split(&self, all: &Pieces, links: usize, notes: &mut Vec<Note>) {
        if self.split && all.list.len() > 1 {
            let long = all.list.iter().map(|p| p.w).fold(0.0, f64::max);
            let how = if self.base.grid() {
                "The baseplate holds them in line.".to_string()
            } else {
                format!("{links} printed links join them underneath.")
            };
            notes.push(info(format!(
                "Prints in {} pieces, the longest {}. {how}",
                all.list.len(),
                both(long)
            )));
        }
    }
}

/// Room for a link in the right side (`on` = 1) or left side (-1) of a piece
/// `w` wide, from the bottom up to `h`.
pub fn socket(w: f64, on: f64, y: f64, h: f64) -> Node {
    let (x, slope) = (on * w / 2.0, (TAIL - NECK) / DEEP);
    let end = DEEP + 0.2;
    let (near, far) = (NECK + LOOSE - slope, NECK + LOOSE + slope * end);
    prism(
        Axis::Z,
        -1.0,
        h + 1.0,
        Loop::poly(&turned(
            on,
            &[
                [x + on, y - near],
                [x + on, y + near],
                [x - on * end, y + far],
                [x - on * end, y - far],
            ],
        )),
    )
}

/// Keeps an outline running the same way after it is mirrored.
fn turned(on: f64, p: &[P2]) -> Vec<P2> {
    if on > 0.0 { p.to_vec() } else { p.iter().rev().copied().collect() }
}

/// The loose links, one at each place in `at`.
pub fn links(at: &[P2], h: f64) -> Option<Part> {
    let first = *at.first()?;
    let (l, [x, y]) = (DEEP + APART / 2.0, first);
    let shape = [[l, -TAIL], [l, TAIL], [0.0, NECK], [-l, TAIL], [-l, -TAIL], [0.0, -NECK]].map(|p| [p[0] + x, p[1] + y]);
    Some(Part {
        name: "Link".into(),
        role: "part",
        count: at.len(),
        copies: at[1..].iter().map(|p| [p[0] - x, p[1] - y, 0.0]).collect(),
        node: prism(Axis::Z, 0.0, h, Loop::poly(&shape)),
        zone: "",
        color: None,
        bed: None,
        motion: None,
    })
}

/// Where links go between neighbouring pieces, given their places front to back.
pub fn joints(all: &Pieces, ys: &[f64]) -> Vec<P2> {
    all.list
        .windows(2)
        .flat_map(|p| {
            let x = (p[0].x + p[0].w / 2.0 + p[1].x - p[1].w / 2.0) / 2.0;
            ys.iter().map(move |y| [x, *y])
        })
        .collect()
}

/// The room for those links in piece `k`.
pub fn sockets(all: &Pieces, k: usize, ys: &[f64], h: f64) -> Vec<Node> {
    let mut out = vec![];
    for (on, there) in [(-1.0, k > 0), (1.0, k + 1 < all.list.len())] {
        if there {
            out.extend(ys.iter().map(|y| socket(all.list[k].w, on, *y, h)));
        }
    }
    out
}

/// A circle around each of those, from the middle of its opening.
pub const DOOR: f64 = 6.0;

/// Where nothing else can go in the bottom of piece `k`: x, y and radius.
pub fn doors(all: &Pieces, k: usize, ys: &[f64]) -> Vec<[f64; 3]> {
    let w = all.list[k].w / 2.0;
    [(-w, k > 0), (w, k + 1 < all.list.len())]
        .iter()
        .filter(|s| s.1)
        .flat_map(|s| ys.iter().map(|y| [s.0, *y, DOOR]))
        .collect()
}

/// Two links on a deep holder, one on a shallow one.
pub fn spots(d: f64) -> Vec<f64> {
    if d > 45.0 { vec![-d / 4.0, d / 4.0] } else { vec![0.0] }
}
