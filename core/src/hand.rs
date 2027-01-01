//! Screwdrivers, extensions, ratchets and other long hand tools, lying in a
//! tray cut to their shape or across blocks that link together.

use crate::blocks::{Block, Made};
use crate::cutter::Lane;
use crate::recipe::*;
use crate::split::{self, PAD};
use crate::tools::{Columns, Out, Rack, Tag, swaps};
use crate::units::both;
use serde::Serialize;

/// Room past each end of a tool.
const ENDS: f64 = 0.8;
/// Width of the finger channel.
const CHANNEL: f64 = 24.0;
/// Lift that keeps a tool from touching the groove it lies in.
const REST: f64 = 0.05;

/// A usual hand tool. The sizes are typical, not any maker's.
#[derive(Serialize)]
pub struct Form {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    /// Length, thick end diameter and length, shaft diameter, and the other
    /// end's width, length and thickness.
    pub dims: [f64; 7],
}

const fn form(id: &'static str, group: &'static str, name: &'static str, dims: [f64; 7]) -> Form {
    Form { id, group, name, dims }
}

pub const FORMS: [Form; 31] = [
    form("precision", "Screwdrivers", "Precision", [150.0, 11.0, 90.0, 3.0, 3.0, 10.0, 3.0]),
    form("small", "Screwdrivers", "Small", [170.0, 24.0, 85.0, 4.0, 4.0, 10.0, 4.0]),
    form("medium", "Screwdrivers", "Medium", [210.0, 30.0, 105.0, 6.0, 6.0, 10.0, 6.0]),
    form("large", "Screwdrivers", "Large", [270.0, 36.0, 115.0, 8.0, 8.0, 12.0, 8.0]),
    form("stubby", "Screwdrivers", "Stubby", [90.0, 32.0, 55.0, 6.0, 6.0, 10.0, 6.0]),
    form("nut", "Screwdrivers", "Nut driver", [190.0, 30.0, 100.0, 6.5, 13.0, 18.0, 13.0]),
    form("e14x2", "Extensions", "1/4 x 2", [50.0, 12.5, 16.0, 8.0, 8.0, 10.0, 8.0]),
    form("e14x3", "Extensions", "1/4 x 3", [75.0, 12.5, 16.0, 8.0, 8.0, 10.0, 8.0]),
    form("e14x6", "Extensions", "1/4 x 6", [150.0, 12.5, 16.0, 8.0, 8.0, 10.0, 8.0]),
    form("e14x10", "Extensions", "1/4 x 10", [250.0, 12.5, 16.0, 8.0, 8.0, 10.0, 8.0]),
    form("e38x15", "Extensions", "3/8 x 1.5", [45.0, 17.5, 21.0, 12.5, 12.5, 14.0, 12.5]),
    form("e38x3", "Extensions", "3/8 x 3", [75.0, 17.5, 21.0, 12.5, 12.5, 14.0, 12.5]),
    form("e38x6", "Extensions", "3/8 x 6", [150.0, 17.5, 21.0, 12.5, 12.5, 14.0, 12.5]),
    form("e38x10", "Extensions", "3/8 x 10", [250.0, 17.5, 21.0, 12.5, 12.5, 14.0, 12.5]),
    form("e12x3", "Extensions", "1/2 x 3", [75.0, 24.0, 30.0, 17.0, 17.0, 18.0, 17.0]),
    form("e12x5", "Extensions", "1/2 x 5", [125.0, 24.0, 30.0, 17.0, 17.0, 18.0, 17.0]),
    form("e12x10", "Extensions", "1/2 x 10", [250.0, 24.0, 30.0, 17.0, 17.0, 18.0, 17.0]),
    form("u14", "Extensions", "1/4 Swivel", [38.0, 12.5, 15.0, 10.0, 12.5, 15.0, 12.5]),
    form("u38", "Extensions", "3/8 Swivel", [50.0, 19.0, 20.0, 15.0, 19.0, 20.0, 19.0]),
    form("u12", "Extensions", "1/2 Swivel", [68.0, 25.0, 27.0, 20.0, 25.0, 27.0, 25.0]),
    form("r14", "Ratchets", "1/4", [130.0, 17.0, 70.0, 10.0, 26.0, 32.0, 22.0]),
    form("r38", "Ratchets", "3/8", [200.0, 24.0, 105.0, 13.0, 34.0, 44.0, 28.0]),
    form("r12", "Ratchets", "1/2", [260.0, 30.0, 130.0, 17.0, 44.0, 56.0, 35.0]),
    form("r38s", "Ratchets", "3/8 Stubby", [115.0, 26.0, 50.0, 14.0, 34.0, 44.0, 28.0]),
    form("r38l", "Ratchets", "3/8 Long", [280.0, 24.0, 115.0, 13.0, 34.0, 44.0, 28.0]),
    form("r38f", "Ratchets", "3/8 Flex", [250.0, 24.0, 110.0, 13.0, 34.0, 52.0, 28.0]),
    form("r12l", "Ratchets", "1/2 Long", [380.0, 30.0, 135.0, 17.0, 44.0, 56.0, 35.0]),
    form("spin", "Ratchets", "1/4 Spinner", [150.0, 26.0, 90.0, 8.0, 8.0, 10.0, 8.0]),
    form("bar", "Ratchets", "Breaker bar", [380.0, 28.0, 120.0, 17.0, 24.0, 32.0, 24.0]),
    form("t38", "Ratchets", "3/8 Torque", [370.0, 34.0, 130.0, 22.0, 38.0, 60.0, 30.0]),
    form("t12", "Ratchets", "1/2 Torque", [500.0, 38.0, 145.0, 26.0, 46.0, 70.0, 38.0]),
];

/// One stretch of a tool: from, to, half its width and half its thickness.
type Stretch = (f64, f64, f64, f64);

/// A round outline in the plane a prism is swept from.
pub(crate) fn disc(x: f64, z: f64, r: f64) -> Loop {
    Loop {
        start: [x - r, z],
        segs: vec![Seg::Arc([x, z - r], [x + r, z]), Seg::Arc([x, z + r], [x - r, z])],
    }
}

impl Rack {
    fn hand_table(&self) -> Result<(Vec<f64>, Columns), String> {
        let f = |i: usize, k: usize| FORMS.iter().find(|f| f.id == self.sizes[i].form).unwrap_or(&FORMS[2]).dims[k];
        // A length that was typed moves the parts nobody measured with it.
        let part = |i: usize, c: &Columns, k: usize| f(i, k) * (c["length"][i].v / f(i, 0)).min(1.0);
        let same = |i: usize, c: &Columns, k: usize| if f(i, k) <= f(i, 3) { c["shaft_d"][i].v } else { f(i, k) };
        let (nom, cols) = self.named_table(&[
            ("length", &|i, _| f(i, 0)),
            ("handle_d", &|i, _| f(i, 1)),
            ("handle_l", &|i, c| part(i, c, 2)),
            ("shaft_d", &|i, _| f(i, 3)),
            ("head_d", &|i, c| same(i, c, 4)),
            ("head_l", &|i, c| part(i, c, 5)),
            ("head_t", &|i, c| if f(i, 6) == f(i, 4) { c["head_d"][i].v } else { f(i, 6) }),
        ])?;
        for i in 0..nom.len() {
            if cols["handle_l"][i].v + cols["head_l"][i].v > cols["length"][i].v - 1.0 {
                return Err(format!(
                    "The two ends of {} are longer than the whole tool. Check its lengths.",
                    self.sizes[i].text()
                ));
            }
        }
        Ok((nom, cols))
    }

    /// Tool `i` from the end of its handle to its tip.
    fn stretches(&self, i: usize, c: &Columns) -> [Stretch; 3] {
        let v = |k: &str| c[k][i].v;
        let (l, a, b) = (v("length"), v("handle_l"), v("length") - v("head_l"));
        let round = |k: &str| (v(k) / 2.0, v(k) / 2.0);
        let ((hw, ht), (sw, st)) = (round("handle_d"), round("shaft_d"));
        [(0.0, a, hw, ht), (a, b, sw, st), (b, l, v("head_d") / 2.0, v("head_t") / 2.0)]
    }

    /// The tool itself, lying along Y about `x`, `z`. `at` turns a distance
    /// from its handle into a place.
    fn hand_tool(&self, t: &[Stretch; 3], x: f64, z: f64, at: &dyn Fn(f64) -> f64) -> Node {
        fuse(
            t.iter()
                .enumerate()
                .map(|(k, &(a, b, w, h))| {
                    // Starts inside the stretch before it.
                    let (p, q) = (at(if k > 0 { a - 0.5 } else { a }), at(b));
                    let (y, l) = (p.min(q), (p - q).abs());
                    if (w - h).abs() < 0.01 {
                        prism(Axis::Y, y, l, disc(x, z, w))
                    } else {
                        slab(x, y + l / 2.0, 2.0 * w, l, (w.min(l / 2.0) - 0.05).max(0.1), z - h, 2.0 * h)
                    }
                })
                .collect(),
        )
    }

    pub fn hand_tools(&self) -> Result<Out, String> {
        self.several(Rack::hand_holder)
    }

    fn hand_holder(&self) -> Result<Out, String> {
        let (nom, cols) = self.hand_table()?;
        let mut notes = vec![];
        let guessed: Vec<usize> = (0..nom.len())
            .filter(|i| {
                ["length", "handle_d", "handle_l", "shaft_d"]
                    .iter()
                    .any(|k| cols[k][*i].s == crate::sizing::Source::Estimated)
            })
            .collect();
        if !guessed.is_empty() {
            notes.push(Note {
                level: "info",
                text: "Sizes shown as estimates are typical, not your tools. Measure yours before you print.".into(),
                rows: guessed,
            });
        }
        if self.hold == "blocks" {
            self.hand_blocks(nom, cols, notes)
        } else {
            self.hand_tray(nom, cols, notes)
        }
    }

    fn hand_tray(&self, nom: Vec<f64>, cols: Columns, mut notes: Vec<Note>) -> Result<Out, String> {
        let shape: Vec<[Stretch; 3]> = (0..nom.len()).map(|i| self.stretches(i, &cols)).collect();
        let long = |i: usize| cols["length"][i].v;
        let loose = self.fit / 2.0;
        let gap = self.gap.max(1.2);
        let sunk = if self.sunk.is_finite() { self.sunk.clamp(0.3, 0.95) } else { 0.5 };
        let fat = |i: usize| shape[i].iter().map(|s| s.3).fold(0.0, f64::max);
        let deep = |i: usize| 2.0 * fat(i) * sunk;
        let turned = |k: usize| self.nest && k % 2 == 1;
        let line_l = |l: &[usize]| {
            let plain = l.iter().map(|i| long(*i)).fold(0.0, f64::max) + 2.0 * ENDS;
            // A little longer, when that lets two handles that face each other
            // pass, so each can lie beside the other's shaft.
            let handle = |i: usize| shape[i][0].1 + 2.0 * ENDS;
            let pass = |w: &[usize]| handle(w[0]) + handle(w[1]) + gap + 0.01;
            let more = l.windows(2).map(pass).filter(|p| self.nest && *p <= plain * 1.15);
            more.fold(plain, f64::max)
        };
        // Where the grooves of tool `i` run in a line `l` deep, and how wide.
        let grooves = |i: usize, back: bool, l: f64| {
            shape[i].map(|(a, b, w, _)| {
                let (p, q) = (a, b + 2.0 * ENDS);
                let (p, q) = if back { (l - q, l - p) } else { (p, q) };
                (p, q, w + loose)
            })
        };
        // Middles of tools side by side, as close as their shapes allow, and
        // the left and right limits of them all.
        let place = |l: &[usize], first: usize, line: f64| -> (Vec<f64>, f64, f64) {
            let g: Vec<_> = l.iter().enumerate().map(|(k, i)| grooves(*i, turned(first + k), line)).collect();
            let mut at: Vec<f64> = vec![];
            for k in 0..l.len() {
                let mut x: f64 = 0.0;
                for j in 0..k {
                    let mut need: f64 = 0.0;
                    for a in &g[j] {
                        for b in &g[k] {
                            if a.0 - gap < b.1 && b.0 - gap < a.1 {
                                need = need.max(a.2 + b.2 + gap);
                            }
                        }
                    }
                    x = x.max(at[j] + need);
                }
                at.push(x);
            }
            let half = |k: usize| g[k].iter().map(|s| s.2).fold(0.0, f64::max);
            let lo = (0..l.len()).map(|k| at[k] - half(k)).fold(f64::MAX, f64::min);
            let hi = (0..l.len()).map(|k| at[k] + half(k)).fold(f64::MIN, f64::max);
            (at, lo, hi)
        };
        let lines = self.arrange(&nom, &|i| shape[i][0].2 + shape[i][1].2 + gap);
        let e = self.edges();
        let lip = e.most((gap - 0.6) / 2.0).most(1.1);
        let edge = 3f64.max(2.0 * e.size() + 0.8);
        // The names stand in a strip in front of each line.
        let spots: Vec<Vec<f64>> = lines.iter().map(|l| place(l, 0, line_l(l)).0).collect();
        let mut room = vec![f64::MAX; nom.len()];
        for (l, at) in lines.iter().zip(&spots) {
            for (k, i) in l.iter().enumerate() {
                let left = if k > 0 { at[k] - at[k - 1] } else { 2.0 * shape[*i][0].2 + gap };
                let right = if k + 1 < l.len() { at[k + 1] - at[k] } else { left };
                // Any tool can end up at the edge of a piece.
                let own = 2.0 * shape[*i].iter().map(|s| s.2).fold(0.0, f64::max);
                room[*i] = left.min(right).min(own + 2.0 * edge - 1.5);
            }
        }
        let (along, strip) = self.lettering_strip(&|i| room[i]);
        let text = if strip > 0.0 { strip + 2.4 } else { 0.0 };
        let (head, title) = self.heading();
        let d0 = lines.iter().map(|l| line_l(l) + text).sum::<f64>() + gap * (lines.len() - 1) as f64 + 2.0 * edge + head;
        let need = |k: usize, a: usize, b: usize| {
            let (_, lo, hi) = place(&lines[k][a..b], a, line_l(&lines[k]));
            (hi - lo + 2.0 * edge).max(24.0)
        };
        let all = self.pieces(&lines, &need, d0.max(24.0), PAD);
        let d = all.d;
        if self.sizing {
            return Ok(Out::sized(all.w, d));
        }
        let floor = self.ground(1.6);
        let deepest = (0..nom.len()).map(deep).fold(0.0, f64::max);
        let top = floor + deepest;
        let (ys, link) = (split::spots(d), (top * 0.6).clamp(2.4, 6.0));
        let at = if self.base.grid() { vec![] } else { split::joints(&all, &ys) };
        self.say_split(&all, at.len(), &mut notes);
        let spare = (d - d0) / (lines.len() + 1) as f64;
        let (mut made, mut refs, mut heights, mut tall) = (vec![], vec![], vec![], top);
        for (p, piece) in all.list.iter().enumerate() {
            let (mut feet, mut cuts) = piece.base.build(piece.nx, all.ny, &mut notes);
            feet.extend(self.block(piece.w, d, &[(-d / 2.0, top)], self.base.z0()));
            if !self.base.grid() {
                cuts.extend(split::sockets(&all, p, &ys, link + 0.3));
            }
            cuts.extend(self.glued(piece.w, d, &split::doors(&all, p, &ys), &mut notes));
            let mut y = -d / 2.0 + edge + spare + head;
            let mut tags = vec![];
            if head > 0.0 && p == 0 {
                tags.push(Tag {
                    text: title.clone(),
                    x: 0.0,
                    y: y - head / 2.0 - 0.4,
                    z: top,
                    room: piece.w - 2.0 * edge,
                    turn: 0.0,
                    size: self.title_size(),
                });
            }
            for (k, whole) in lines.iter().enumerate() {
                let (a, b) = piece.runs[k];
                let line = line_l(whole);
                if b > a {
                    let l = &whole[a..b];
                    let (at, lo, hi) = place(l, a, line);
                    let more = if self.width > 0.0 && l.len() > 1 {
                        ((piece.w - 2.0 * edge - 2.0 * piece.shift.abs() - (hi - lo)) / (l.len() - 1) as f64).max(0.0)
                    } else {
                        0.0
                    };
                    let mid = piece.shift - (lo + hi) / 2.0 - more * (l.len() - 1) as f64 / 2.0;
                    let front = y + text;
                    for (n, &i) in l.iter().enumerate() {
                        let x = at[n] + mid + more * n as f64;
                        let back = turned(a + n);
                        let sink = deep(i) - fat(i);
                        for (g, s) in grooves(i, back, line).iter().zip(&shape[i]) {
                            // A slim shaft that lies clear above the top gets no groove.
                            let low = sink + s.3 + if (s.2 - s.3).abs() < 0.01 { loose } else { 0.0 };
                            if sink + s.3 > 0.0 {
                                let low = low.max(0.4);
                                let lane = Lane {
                                    half: g.2,
                                    deep: low,
                                    round: (s.2 - s.3).abs() < 0.01,
                                };
                                cuts.push(prism(Axis::Y, front + g.0, g.1 - g.0, lane.outline(x, top, lip)));
                            }
                        }
                        let place = |v: f64| if back { front + line - ENDS - v } else { front + ENDS + v };
                        let z = top - sink + REST;
                        tall = tall.max(z + fat(i));
                        refs.push(Reference {
                            name: self.sizes[i].text().to_string(),
                            row: i,
                            node: self.hand_tool(&shape[i], piece.x + x, z, &place),
                        });
                        if text > 0.0 {
                            tags.push(Tag {
                                text: self.sizes[i].text().to_string(),
                                x,
                                y: y + 1.2 + strip / 2.0,
                                z: top,
                                room: if along { strip } else { room[i] - 1.0 },
                                turn: if along { std::f64::consts::FRAC_PI_2 } else { 0.0 },
                                size: self.label_size,
                            });
                        }
                    }
                    if self.trough {
                        let deep = (deepest * 0.8).max(3.0).min(deepest);
                        cuts.push(Node::Pocket {
                            x: 0.0,
                            y: front + line / 2.0,
                            z: top - deep,
                            w: piece.w - 2.0 * edge,
                            d: CHANNEL.min(line * 0.3),
                            h: deep + 1.0,
                            r: 4.0,
                            rb: 2.0,
                        });
                    }
                }
                y += text + line + gap + spare;
            }
            let tags = self.fitting(tags, piece.w - 2.0 * e.size(), &mut notes);
            heights.extend(tags.iter().map(|t| t.z));
            made.push((piece.x, format!("Piece {}", p + 1), cut(fuse(feet), cuts), tags));
        }
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        let mut parts = self.pieced(made, &mut notes);
        parts.extend(split::links(&at, link));
        notes.push(info(format!(
            "Needs {} of height with the tools in it.",
            both((tall * 10.0).ceil() / 10.0)
        )));
        let rows = self.resolved(&nom, &cols);
        Ok(Out {
            parts,
            refs,
            rows,
            size: [all.w, d, self.height(top, &heights)],
            top,
            notes,
            swap,
            tall: Some(tall),
        })
    }

    /// Shafts lying across a row of blocks, handles front and back in turn.
    fn hand_blocks(&self, nom: Vec<f64>, cols: Columns, mut notes: Vec<Note>) -> Result<Out, String> {
        let shape: Vec<[Stretch; 3]> = (0..nom.len()).map(|i| self.stretches(i, &cols)).collect();
        let side = self.block_side();
        let slot = |i: usize| 2.0 * shape[i][1].2 + self.fit;
        let ends = |i: usize| shape[i][0].2.max(shape[i][2].2);
        let thin = (0..nom.len()).map(|i| shape[i][1].2).fold(0.0, f64::max);
        let fits = |i: usize, n: usize| {
            let cell = self.block_cell(n);
            let beside = if self.nest {
                ends(i) + thin.max(shape[i][2].2)
            } else {
                2.0 * ends(i)
            };
            let same = if self.nest { cell * 2.0 } else { cell };
            slot(i) + self.block_post() <= cell && (n == 1 || beside + self.gap <= cell && 2.0 * ends(i) + self.gap <= same)
        };
        for i in 0..nom.len() {
            let name = self.sizes[i].text();
            if shape[i][1].1 - shape[i][1].0 < side + 1.0 {
                return Err(format!(
                    "The shaft of {name} is too short to lie across a block. Use a tray for it."
                ));
            }
            if !fits(i, 1) || ends(i) * 2.0 + 1.0 > self.base.pitch * if self.nest { 2.0 } else { 1.0 } {
                return Err(format!("{name} is too thick for one block. Use a tray for it."));
            }
        }
        // From the middle of its shaft, which lies on the block, to each end.
        let mid = |i: usize| (shape[i][1].0 + shape[i][1].1) / 2.0;
        let reach = |i: usize| mid(i).max(shape[i][2].1 - mid(i));
        let order: Vec<usize> = (0..nom.len()).collect();
        // How far apart two neighbors must be, lying the same way or not.
        let apart = |i: usize, j: usize, same: bool| {
            let mut need: f64 = 0.0;
            for a in &shape[i] {
                for b in &shape[j] {
                    let (a0, a1) = (a.0 - mid(i), a.1 - mid(i));
                    let (b0, b1) = if same {
                        (b.0 - mid(j), b.1 - mid(j))
                    } else {
                        (mid(j) - b.1, mid(j) - b.0)
                    };
                    if a0 - 1.0 < b1 && b0 - 1.0 < a1 {
                        need = need.max(a.2 + b.2 + 0.8);
                    }
                }
            }
            need
        };
        let mut groups = self.fill_blocks(&order, &fits);
        // Thick tools in blocks side by side can still meet. The fuller block
        // then gives one of its tools a block of its own.
        let s = loop {
            let s = self.stand(groups.clone(), &reach);
            let all: Vec<(usize, usize, usize, f64)> = s
                .blocks
                .iter()
                .enumerate()
                .flat_map(|(n, b)| {
                    let x = s.place(b, self.base.pitch)[0];
                    b.has
                        .iter()
                        .enumerate()
                        .map(move |(k, &i)| (n, b.row, i, x + self.slot_in(k, b.has.len(), slot(i)).x))
                        .collect::<Vec<_>>()
                })
                .collect();
            let hit = (0..all.len()).find_map(|a| {
                (a + 1..all.len().min(a + 7))
                    .find(|b| {
                        let (p, q) = (&all[a], &all[*b]);
                        p.1 == q.1 && (q.3 - p.3).abs() < apart(p.2, q.2, !self.nest || (b - a) % 2 == 0)
                    })
                    .map(|b| (all[a], all[b]))
            });
            let Some((p, q)) = hit else { break s };
            let most = if s.blocks[p.0].has.len() >= s.blocks[q.0].has.len() { p } else { q };
            let at = groups.iter().position(|g| g.contains(&most.2)).unwrap();
            if groups[at].len() < 2 {
                return Err(format!(
                    "{} and {} are too thick to lie in blocks side by side. Use a tray, or put a slim tool between them.",
                    self.sizes[p.2].text(),
                    self.sizes[q.2].text()
                ));
            }
            let last = groups[at].pop().unwrap();
            groups.insert(at + 1, vec![last]);
        };
        if self.sizing {
            return Ok(Out::sized(s.w, s.d));
        }
        // Handles rest on the drawer floor, or on the baseplate.
        let (ground, least) = if self.base.grid() { (5.0, 8.2) } else { (0.0, self.ground(4.0)) };
        let axis = |i: usize| (ground + shape[i].iter().map(|t| t.3).fold(0.0, f64::max)).max(least + shape[i][1].2) + REST;
        let level = |n: usize| {
            s.blocks
                .iter()
                .filter(|b| self.block_kind(b) == n)
                .flat_map(|b| &b.has)
                .map(|i| axis(*i) + shape[*i][1].2 + 1.0)
                .fold(0.0, f64::max)
        };
        let link = (0..nom.len()).map(|i| axis(i) - slot(i) / 2.0 - 1.5).fold(5.0, f64::min).max(1.6);
        let lip = self.tooth_edge();
        let make = |b: &Block| {
            let top = level(self.block_kind(b));
            let (mut cuts, mut tags) = (vec![], vec![]);
            for (k, &i) in b.has.iter().enumerate() {
                let c = self.slot_in(k, b.has.len(), slot(i));
                let lane = Lane {
                    half: slot(i) / 2.0,
                    deep: top - axis(i) + REST + slot(i) / 2.0,
                    round: true,
                };
                cuts.push(prism(Axis::Y, -side / 2.0 - 0.5, side + 1.0, lane.outline(c.x, top, lip)));
                tags.extend(self.block_tags(i, &c, top));
            }
            Made { top, cuts, tags }
        };
        let (parts, heights) = self.linked(&s, link, &make, &mut notes);
        let (mut refs, mut tall) = (vec![], 0f64);
        let mut nth = vec![0usize; s.blocks.last().unwrap().row + 1];
        for b in &s.blocks {
            let [x, y] = s.place(b, self.base.pitch);
            for (k, &i) in b.has.iter().enumerate() {
                let c = self.slot_in(k, b.has.len(), slot(i));
                let back = self.nest && nth[b.row] % 2 == 1;
                nth[b.row] += 1;
                let at = |v: f64| if back { y + mid(i) - v } else { y - mid(i) + v };
                tall = tall.max(axis(i) + shape[i].iter().map(|t| t.3).fold(0.0, f64::max));
                refs.push(Reference {
                    name: self.sizes[i].text().to_string(),
                    row: i,
                    // Rests on the bottom of its slot.
                    node: self.hand_tool(&shape[i], x + c.x, axis(i) - self.fit / 2.0 + REST, &at),
                });
            }
        }
        let levels: Vec<(usize, f64)> = [3, 2, 1].into_iter().map(|n| (n, level(n))).filter(|l| l.1 > 0.0).collect();
        let top = levels.iter().map(|l| l.1).fold(0.0, f64::max);
        notes.push(info(format!(
            "Needs {} of height. Handles and tips stick out past the blocks.",
            both((tall * 10.0).ceil() / 10.0)
        )));
        let swap = self.block_swaps(&levels, &heights, top, &mut notes);
        let size = [s.w, s.d, self.height(top, &heights)];
        let rows = self.resolved(&nom, &cols);
        Ok(Out {
            parts,
            refs,
            rows,
            size,
            top,
            notes,
            swap,
            tall: Some(tall.max(top)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sizing::{Pin, Row};
    use crate::{Design, build};

    fn rack(forms: &[&str]) -> Rack {
        let sizes = forms
            .iter()
            .map(|f| Row {
                size: f.to_string(),
                form: f.to_string(),
                ..Row::default()
            })
            .collect();
        Rack { sizes, ..Rack::default() }
    }

    #[test]
    fn turning_every_other_one_makes_a_narrower_tray() {
        let mut r = rack(&["medium", "medium", "medium", "medium"]);
        r.base.kind = "flat".into();
        let nested = build(&Design::Hand(r.clone())).unwrap().size[0];
        r.nest = false;
        let straight = build(&Design::Hand(r)).unwrap().size[0];
        assert!(nested + 20.0 < straight, "{nested} and {straight}");
    }

    #[test]
    fn a_typed_length_replaces_the_estimate() {
        let mut r = rack(&["small"]);
        r.sizes[0].pins.insert(
            "length".into(),
            Pin {
                v: 140.0,
                published: false,
            },
        );
        let o = build(&Design::Hand(r)).unwrap();
        let c = &o.rows[0].dims;
        assert_eq!(c["length"].v, 140.0);
        assert!(c["handle_l"].v < 85.0, "the handle is shorter too");
    }

    #[test]
    fn a_stubby_is_refused_by_blocks_and_fits_a_tray() {
        let mut r = rack(&["stubby"]);
        assert!(build(&Design::Hand(r.clone())).is_ok());
        r.hold = "blocks".into();
        assert!(build(&Design::Hand(r)).is_err());
    }

    #[test]
    fn flat_blocks_come_with_links() {
        let mut r = rack(&["small", "medium", "small"]);
        r.hold = "blocks".into();
        r.each = 1;
        r.base.kind = "flat".into();
        let o = build(&Design::Hand(r)).unwrap();
        assert_eq!(o.parts.iter().filter(|p| p.role == "print").count(), 3);
        assert!(o.parts.iter().any(|p| p.role == "part"));
    }
}
