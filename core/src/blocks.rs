//! Tools kept outside a rack of their own: wrenches in blocks of one
//! Gridfinity unit that link together, and sockets lying down in grooves.

use crate::cutter::Lane;
use crate::rails::{Seat, channel};
use crate::recipe::*;
use crate::split::{self, APART, PAD};
use crate::text;
use crate::tools::{Columns, EPS, Lanes, Out, Rack, Tag, swaps};
use crate::units::both;

/// Plastic right of the last slot in a block.
const WALL: f64 = 2.4;
/// Letters are not made smaller than this to get more slots in a block.
const SMALLEST: f64 = 4.0;
const NAMES: [&str; 3] = ["Large", "Medium", "Small"];

/// One block: its tools, and which row it stands in.
#[derive(Clone)]
pub(crate) struct Block {
    pub has: Vec<usize>,
    pub row: usize,
    pub col: usize,
}

/// Every block in its place. Rows stand whole units apart.
pub(crate) struct Stand {
    pub blocks: Vec<Block>,
    pub side: f64,
    pub w: f64,
    pub d: f64,
    step: Vec<f64>,
}

/// What one block is made of, measured from its middle.
pub(crate) struct Made {
    pub top: f64,
    pub cuts: Vec<Node>,
    pub tags: Vec<Tag>,
}

/// Which slot of how many, and where its walls are.
pub(crate) struct Cell {
    pub x: f64,
    /// Middle of the flat left of it, and how wide that is.
    pub tag: f64,
    pub post: f64,
}

impl Rack {
    pub(crate) fn block_side(&self) -> f64 {
        self.base.pitch - if self.base.grid() { self.base.clearance } else { APART }
    }

    /// Width of one of `n` slots in a block, with the flat its number is on.
    pub(crate) fn block_cell(&self, n: usize) -> f64 {
        (self.block_side() - WALL) / n as f64
    }

    /// The least flat a number needs beside its slot.
    pub(crate) fn block_post(&self) -> f64 {
        if self.label_style == "none" {
            0.8
        } else {
            self.label_size.min(SMALLEST) + 0.8 + 2.0 * self.tooth_edge().size()
        }
    }

    /// Slot `k` of `n`, `wide` across. A single one sits in the middle. More
    /// share the block evenly, each with its number on its left.
    pub(crate) fn slot_in(&self, k: usize, n: usize, wide: f64) -> Cell {
        let (side, cell) = (self.block_side(), self.block_cell(n));
        let (from, right) = if n == 1 {
            (-side / 2.0 + self.edges().most(1.2).size(), wide / 2.0)
        } else {
            (-side / 2.0 + cell * k as f64, -side / 2.0 + cell * (k + 1) as f64)
        };
        Cell {
            x: right - wide / 2.0,
            tag: (from + right - wide) / 2.0,
            post: right - wide - from - 2.0 * self.tooth_edge().size() - 0.6,
        }
    }

    /// Puts as many tools in each block as fit, in order.
    pub(crate) fn fill_blocks(&self, order: &[usize], fits: &dyn Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
        let most = if self.each == 0 { 3 } else { self.each.min(3) };
        let (mut groups, mut k) = (vec![], 0);
        while k < order.len() {
            let rest = &order[k..];
            let n = (1..=most.min(rest.len()))
                .rev()
                .find(|n| rest[..*n].iter().all(|i| fits(*i, *n)))
                .unwrap_or(1);
            groups.push(rest[..n].to_vec());
            k += n;
        }
        groups
    }

    /// Stands the blocks in rows. `reach` is how far a tool goes from the
    /// middle of its block, to the front or the back.
    pub(crate) fn stand(&self, mut groups: Vec<Vec<usize>>, reach: &dyn Fn(usize) -> f64) -> Stand {
        if !self.small_first {
            groups.iter_mut().for_each(|g| g.reverse());
        }
        let per = groups.len().div_ceil(self.lines.clamp(1, groups.len()));
        let mut blocks: Vec<Block> = vec![];
        for (row, line) in groups.chunks(per).enumerate() {
            let mut line = line.to_vec();
            if !self.small_first {
                line.reverse();
            }
            blocks.extend(line.into_iter().enumerate().map(|(col, has)| Block { has, row, col }));
        }
        let rows = blocks.last().unwrap().row + 1;
        let far: Vec<f64> = (0..rows)
            .map(|r| {
                blocks
                    .iter()
                    .filter(|b| b.row == r)
                    .flat_map(|b| &b.has)
                    .map(|i| reach(*i))
                    .fold(0.0, f64::max)
            })
            .collect();
        let (pitch, side) = (self.base.pitch, self.block_side());
        let mut step = vec![0.0];
        for r in 1..rows {
            step.push(step[r - 1] + ((far[r - 1] + far[r] + 3.0) / pitch).ceil());
        }
        let (w, d) = (per as f64 * pitch - (pitch - side), (step[rows - 1] + 1.0) * pitch - (pitch - side));
        Stand { blocks, side, w, d, step }
    }

    /// Letters a tool's name beside its slot, at the front and maybe the back.
    pub(crate) fn block_tags(&self, i: usize, c: &Cell, top: f64) -> Vec<Tag> {
        let (side, e) = (self.block_side(), self.edges().most(1.2).size());
        let text = self.sizes[i].text().to_string();
        let Some(t) = text::layout(&self.font, &text, self.label_size) else {
            return vec![];
        };
        let across = match self.label_turn.as_str() {
            "along" => false,
            "across" => true,
            _ => t.width <= c.post,
        };
        let size = if across {
            self.label_size
        } else {
            self.label_size.min(self.label_size * c.post / t.tall)
        };
        let half = if across {
            t.tall
        } else {
            (t.width * size / self.label_size).min(side - 8.0)
        } / 2.0;
        (if self.label_back { vec![-1.0, 1.0] } else { vec![-1.0] })
            .into_iter()
            .map(|on| Tag {
                text: text.clone(),
                x: c.tag,
                y: on * (side / 2.0 - e - 1.6 - half),
                z: top,
                room: if across { c.post } else { side - 8.0 },
                turn: if across { 0.0 } else { std::f64::consts::FRAC_PI_2 },
                size,
            })
            .collect()
    }

    /// Builds the blocks and their links, and says what there is to print.
    pub(crate) fn linked(&self, s: &Stand, link: f64, make: &dyn Fn(&Block) -> Made, notes: &mut Vec<Note>) -> (Vec<Part>, Vec<f64>) {
        let (grid, side, e) = (self.base.grid(), s.side, self.edges().most(1.2));
        let one = if grid { 1.0 } else { 0.0 };
        let (mut parts, mut heights) = (vec![], vec![]);
        for b in &s.blocks {
            let m = make(b);
            let (mut feet, mut cuts) = self.base.build(one, one, notes);
            feet.push(if grid {
                capped(0.0, 0.0, side, side, 3.75, self.base.z0(), m.top, e)
            } else {
                cuts.extend([-1.0, 1.0].map(|on| split::socket(side, on, 0.0, link + 0.3)));
                standing(side, side, 3.75, m.top, e, 0.6)
            });
            let doors = [-1.0, 1.0].map(|on| [on * side / 2.0, 0.0, split::DOOR]);
            cuts.extend(self.glued(side, side, &doors, notes));
            cuts.extend(m.cuts);
            let tags = self.fitting(m.tags, f64::MAX, notes);
            heights.extend(tags.iter().map(|t| t.z));
            let n = b.has.len();
            let (a, z) = (self.sizes[b.has[0]].text(), self.sizes[b.has[n - 1]].text());
            let name = format!(
                "{} block, {a}{}",
                NAMES[self.block_kind(b) - 1],
                if n > 1 { format!(" to {z}") } else { String::new() }
            );
            let [x, y] = s.place(b, self.base.pitch);
            for mut p in self.finish(cut(fuse(feet), cuts), tags, notes) {
                p.name = if p.role == "label" {
                    format!("Labels, {}", name.to_lowercase())
                } else {
                    name.clone()
                };
                p.node = Node::At {
                    item: Box::new(p.node),
                    at: vec![[x, y, 0.0]],
                };
                parts.push(p);
            }
        }
        if !grid {
            let at: Vec<P2> = s
                .blocks
                .windows(2)
                .filter(|b| b[0].row == b[1].row)
                .map(|b| [0, 1].map(|k| (s.place(&b[0], self.base.pitch)[k] + s.place(&b[1], self.base.pitch)[k]) / 2.0))
                .collect();
            parts.extend(split::links(&at, link));
        }
        let count = |n: usize| s.blocks.iter().filter(|b| self.block_kind(b) == n).count();
        let say: Vec<String> = [3, 2, 1]
            .into_iter()
            .filter(|n| count(*n) > 0)
            .map(|n| format!("{} {}", count(n), NAMES[n - 1].to_lowercase()))
            .collect();
        notes.push(info(format!(
            "{} block{}: {}. Each is one {} square{}.",
            s.blocks.len(),
            if s.blocks.len() == 1 { "" } else { "s" },
            say.join(", "),
            both(self.base.pitch),
            if grid {
                ", and the baseplate holds them in line"
            } else {
                ", and the printed links join any two of them underneath"
            }
        )));
        (parts, heights)
    }

    /// 3 for a small block, 2 for a medium one and 1 for a large one.
    pub(crate) fn block_kind(&self, b: &Block) -> usize {
        if self.each == 1 { 1 } else { b.has.len() }
    }

    /// Wrenches on edge across blocks one unit square, three small ones to a
    /// block down to one large one.
    pub(crate) fn wrench_blocks(&self, nom: Vec<f64>, cols: Columns, plate: f64, mut notes: Vec<Note>) -> Result<Out, String> {
        let v = |k: &str, i: usize| cols[k][i].v;
        let side = self.block_side();
        let thick = |i: usize| v("head_t", i).max(v("box_t", i));
        let slot = |i: usize| v("head_t", i) + self.fit;
        let edge = self.tooth_edge();
        let least = self.block_post();
        let fits = |i: usize, n: usize| slot(i) + least <= self.block_cell(n) && (n == 1 || thick(i) + self.gap <= self.block_cell(n));
        let mut order: Vec<usize> = (0..nom.len()).collect();
        order.sort_by(|a, b| nom[*a].total_cmp(&nom[*b]));
        if let Some(&i) = order
            .iter()
            .find(|i| v("length", **i) / 2.0 - v("head_w", **i).max(v("box_od", **i)) * 1.15 < side / 2.0 + 0.5)
        {
            return Err(format!(
                "Size {} is too short to lie across a block. Use one rack for it.",
                self.sizes[i].size
            ));
        }
        if let Some(&i) = order.iter().find(|i| !fits(**i, 1)) {
            return Err(format!(
                "Size {} is too thick for one block. Use one rack for it.",
                self.sizes[i].size
            ));
        }
        let reach = |i: usize| v("length", i) / 2.0;
        let s = self.stand(self.fill_blocks(&order, &fits), &reach);
        if self.sizing {
            return Ok(Out::sized(s.w, s.d));
        }
        let flat = vec![false; nom.len()];
        // Blocks of one kind share a height, so they line up.
        let levels: Vec<(usize, (f64, f64, f64))> = [3, 2, 1]
            .into_iter()
            .filter_map(|n| {
                let l: Vec<usize> = s
                    .blocks
                    .iter()
                    .filter(|b| self.block_kind(b) == n)
                    .flat_map(|b| b.has.clone())
                    .collect();
                if l.is_empty() {
                    return None;
                }
                let (top, tall, axis) = self.heights(&[l], &v, plate, &flat, 0.0);
                Some((n, (top, tall, axis[0])))
            })
            .collect();
        let level = |b: &Block| levels.iter().find(|l| l.0 == self.block_kind(b)).unwrap().1;
        let low = |b: &Block| {
            b.has
                .iter()
                .map(|i| level(b).2 - v("shank_w", *i) / 2.0 - 0.2)
                .fold(f64::MAX, f64::min)
        };
        let link = s.blocks.iter().map(|b| low(b) - 1.5).fold(5.0, f64::min).max(1.6);
        let seat = |b: &Block, k: usize| {
            let i = b.has[k];
            let c = self.slot_in(k, b.has.len(), slot(i));
            (
                Seat {
                    i,
                    a: 0.0,
                    x: c.x,
                    z: level(b).2,
                    slot: slot(i),
                    sill: v("shank_w", i) / 2.0 + 0.2,
                    tag: c.tag,
                },
                c,
            )
        };
        let make = |b: &Block| {
            let top = level(b).0;
            let (mut cuts, mut tags) = (vec![], vec![]);
            for k in 0..b.has.len() {
                let (at, c) = seat(b, k);
                cuts.push(prism(Axis::Y, -side / 2.0 - 0.5, side + 1.0, channel(&at, top, edge)));
                tags.extend(self.block_tags(at.i, &c, top));
            }
            Made { top, cuts, tags }
        };
        let (parts, heights) = self.linked(&s, link, &make, &mut notes);
        let mut refs = vec![];
        for b in &s.blocks {
            let [x, y] = s.place(b, self.base.pitch);
            for k in 0..b.has.len() {
                let (at, _) = seat(b, k);
                refs.push(self.wrench_at(&at, x, y, nom[at.i], &|k| v(k, at.i)));
            }
        }
        if (0..nom.len()).any(|i| v("length", i) > 300.0) {
            notes.push(info(
                "Wrenches over 300 mm (11.811 in) balance on one block. One rack holds them more firmly.",
            ));
        }
        let top = levels.iter().map(|l| l.1.0).fold(0.0, f64::max);
        let tall = levels.iter().map(|l| l.1.1).fold(0.0, f64::max);
        let long = |row: usize| {
            s.blocks
                .iter()
                .filter(|b| b.row == row)
                .flat_map(|b| &b.has)
                .map(|i| reach(*i))
                .fold(0.0, f64::max)
        };
        let ends = long(0) + long(s.blocks.last().unwrap().row) + s.d - side;
        notes.push(info(format!(
            "Needs {} of height and {} front to back, because the wrench ends stick out past the blocks.",
            both((tall * 10.0).ceil() / 10.0),
            both((ends * 10.0).ceil() / 10.0)
        )));
        let at: Vec<(usize, f64)> = levels.iter().map(|(n, l)| (*n, l.0)).collect();
        let swap = self.block_swaps(&at, &heights, top, &mut notes);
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
            tall: Some(tall),
        })
    }

    /// Where the filament changes that color the numbers go.
    pub(crate) fn block_swaps(&self, levels: &[(usize, f64)], heights: &[f64], top: f64, notes: &mut Vec<Note>) -> Option<f64> {
        let swap = swaps(&self.label_style, heights, top, notes);
        if swap.is_none() && self.height(0.0, heights) > 0.0 {
            let at: Vec<String> = levels
                .iter()
                .map(|(n, z)| format!("{} for {} blocks", both(*z), NAMES[n - 1].to_lowercase()))
                .collect();
            notes.push(info(format!(
                "Print each size of block on its own to color its numbers with one filament change: at {}.",
                at.join(", ")
            )));
        }
        swap
    }

    /// Sockets lying side by side in grooves, their numbers in front.
    pub(crate) fn laid(&self, nom: Vec<f64>, cols: Columns, mut notes: Vec<Note>) -> Out {
        let v = |k: &str, i: usize| cols[k][i].v;
        let across = |i: usize| v("od", i).max(v("drive_od", i));
        let wide = |i: usize| across(i) + self.fit;
        let sunk = if self.sunk.is_finite() { self.sunk.clamp(0.25, 0.9) } else { 0.5 };
        let deep = |i: usize| across(i) * sunk;
        let gap = self.gap.max(0.8);
        let Lanes {
            along,
            strip,
            wide: cells,
            lines,
        } = self.lanes(&nom, &wide, gap, true);
        let e = self.edges();
        let lip = e.most((gap - 0.6) / 2.0).most(1.1);
        let edge = 3f64.max(2.0 * e.size() + 0.8);
        let text = if self.label_style == "none" { 0.0 } else { strip + 2.4 };
        let line_w = |l: &[usize]| l.iter().map(|i| cells[*i]).sum::<f64>() + gap * (l.len() - 1) as f64;
        // Room at both ends of the longest, so a finger can start it.
        let line_d = |l: &[usize]| l.iter().map(|i| v("length", *i)).fold(0.0, f64::max) + 1.6;
        let (head, title) = self.heading();
        let d0 = lines.iter().map(|l| line_d(l) + text).sum::<f64>() + 2.0 * (lines.len() - 1) as f64 + 2.0 * edge + head;
        let need = |k: usize, a: usize, b: usize| (line_w(&lines[k][a..b]) + 2.0 * edge).max(20.0);
        let all = self.pieces(&lines, &need, d0.max(20.0), PAD);
        let d = all.d;
        if self.sizing {
            return Out::sized(all.w, d);
        }
        let floor = self.ground(1.6);
        let top = floor + (0..nom.len()).map(deep).fold(0.0, f64::max);
        let (ys, link) = (split::spots(d), (top * 0.6).clamp(2.4, 6.0));
        let at = if self.base.grid() { vec![] } else { split::joints(&all, &ys) };
        self.say_split(&all, at.len(), &mut notes);
        let spare = (d - d0) / (lines.len() + 1) as f64;
        let (mut made, mut refs, mut heights) = (vec![], vec![], vec![]);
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
                let l = &whole[piece.runs[k].0..piece.runs[k].1];
                if !l.is_empty() {
                    let spread = if self.width > 0.0 {
                        ((piece.w - 2.0 * edge - 2.0 * piece.shift.abs() - line_w(l)) / l.len() as f64).max(0.0)
                    } else {
                        0.0
                    };
                    let mut x = piece.shift - (line_w(l) + spread * (l.len() - 1) as f64) / 2.0;
                    let mut mid = vec![];
                    let front = y + text;
                    for &i in l {
                        let (cx, len) = (x + cells[i] / 2.0, v("length", i));
                        let (half, low) = (wide(i) / 2.0, deep(i));
                        let main = Lane {
                            half,
                            deep: low,
                            round: true,
                        };
                        // The slimmer end rests on a groove of its own. Where
                        // it starts isn't published, so only the tip does.
                        let (a, z) = if self.hex == "down" {
                            (v("od", i), v("drive_od", i))
                        } else {
                            (v("drive_od", i), v("od", i))
                        };
                        let slim = a.min(z) / 2.0 + self.fit / 2.0;
                        let rest = low - half + slim;
                        let (from, to) = (front, front + len + 1.6);
                        if half - slim > 0.4 && rest > 1.0 {
                            let tip = len * 0.2 + 0.8;
                            let small = Lane {
                                half: slim,
                                deep: rest,
                                round: true,
                            };
                            let (big, end) = if a < z {
                                ((from + tip, to), (from, from + tip + 0.2))
                            } else {
                                ((from, to - tip), (to - tip - 0.2, to))
                            };
                            cuts.push(prism(Axis::Y, big.0, big.1 - big.0, main.outline(cx, top, lip)));
                            cuts.push(prism(Axis::Y, end.0, end.1 - end.0, small.outline(cx, top, lip)));
                        } else {
                            cuts.push(prism(Axis::Y, from, to - from, main.outline(cx, top, lip)));
                        }
                        let tool = self.socket(0.0, 0.0, 0.0, nom[i], v("od", i), v("drive_od", i), len, v("bolt", i));
                        refs.push(Reference {
                            name: format!("Socket {}", self.sizes[i].size),
                            row: i,
                            node: Node::Place {
                                item: Box::new(tool),
                                m: [
                                    1.0,
                                    0.0,
                                    0.0,
                                    piece.x + cx,
                                    0.0,
                                    0.0,
                                    1.0,
                                    front + 0.8,
                                    0.0,
                                    -1.0,
                                    0.0,
                                    top - low + across(i) / 2.0 + 5.0 * EPS,
                                ],
                            },
                        });
                        mid.push(cx);
                        x += cells[i] + gap + spread;
                    }
                    if text > 0.0 {
                        tags.extend(self.numbers(l, &mid, y + 1.2 + strip / 2.0, top, along, strip, &|i| cells[i] + gap));
                    }
                }
                y += text + line_d(whole) + 2.0 + spare;
            }
            let tags = self.fitting(tags, piece.w - 2.0 * e.size(), &mut notes);
            heights.extend(tags.iter().map(|t| t.z));
            made.push((piece.x, format!("Piece {}", p + 1), cut(fuse(feet), cuts), tags));
        }
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        let mut parts = self.pieced(made, &mut notes);
        parts.extend(split::links(&at, link));
        let rows = self.resolved(&nom, &cols);
        Out {
            parts,
            refs,
            rows,
            size: [all.w, d, self.height(top, &heights)],
            top,
            notes,
            swap,
            tall: None,
        }
    }
}

impl Stand {
    /// The middle of a block.
    pub(crate) fn place(&self, b: &Block, pitch: f64) -> P2 {
        [
            -self.w / 2.0 + self.side / 2.0 + b.col as f64 * pitch,
            -self.d / 2.0 + self.side / 2.0 + self.step[b.row] * pitch,
        ]
    }
}
