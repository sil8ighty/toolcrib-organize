//! Drawing, stretching and filling bins by hand.
//!
//! On a baseplate every side lands on a cell line. Without one, bins can be any
//! size: sides stick to walls and neighbours when they come close, and
//! otherwise round to a tidy size. Rectangles are left, front, right, back.

use crate::drawer::{Drawer, Item, Rect, Side, hits, seats, within};
use crate::recipe::P2;
use serde::{Deserialize, Serialize};

/// Gap between two bins that share a side.
const BETWEEN: f64 = 0.5;
/// Smallest bin side worth making.
const LEAST: f64 = 20.0;
/// How close a side must come before it sticks.
const PULL: f64 = 4.0;

#[derive(Clone, Debug, Deserialize)]
pub struct Stretch {
    pub id: String,
    /// Where the moving sides should go. The others are ignored.
    pub to: Rect,
    pub sides: [bool; 4],
    /// Neighbours give way, and follow a side that moves away from them.
    pub link: bool,
    /// Sizes round to this when nothing is near.
    pub step: f64,
}

/// An organizer's new outline in the drawer.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Moved {
    pub id: String,
    pub at: Rect,
}

/// What sides may do along one axis.
struct Track {
    lines: Option<Vec<f64>>,
    /// Where the first and last cells end, when a wall is further out.
    cells: (f64, f64),
    between: f64,
    lo: f64,
    hi: f64,
    least: f64,
}

fn grown(r: Rect, by: f64) -> Rect {
    [r[0] - by, r[1] - by, r[2] + by, r[3] + by]
}

/// The largest open rectangle, or the largest around `keep`.
fn largest(all: Rect, blocks: &[Rect], keep: Option<Rect>) -> Option<Rect> {
    let mut ls: Vec<f64> = blocks.iter().map(|b| b[2]).filter(|v| *v > all[0]).chain([all[0]]).collect();
    let mut rs: Vec<f64> = blocks.iter().map(|b| b[0]).filter(|v| *v < all[2]).chain([all[2]]).collect();
    for v in [&mut ls, &mut rs] {
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    }
    let mut best: Option<(f64, Rect)> = None;
    for &l in ls.iter().filter(|l| keep.is_none_or(|k| **l <= k[0] + 1e-6)) {
        for &r in rs.iter().filter(|r| keep.is_none_or(|k| **r >= k[2] - 1e-6)) {
            let most = (r - l) * (all[3] - all[1]);
            if r - l < LEAST - 1e-6 || best.is_some_and(|b| most <= b.0 + 1e-6) {
                continue;
            }
            let mut runs: Vec<(f64, f64)> = blocks
                .iter()
                .filter(|b| b[0] < r - 1e-6 && b[2] > l + 1e-6)
                .map(|b| (b[1], b[3]))
                .collect();
            runs.push((all[3], all[3]));
            runs.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut from = all[1];
            for (a, b) in runs {
                let to = a.min(all[3]);
                let holds = keep.is_none_or(|k| from <= k[1] + 1e-6 && to >= k[3] - 1e-6);
                let area = (r - l) * (to - from);
                if to - from >= LEAST - 1e-6 && holds && best.is_none_or(|b| area > b.0 + 1e-6) {
                    best = Some((area, [l, from, r, to]));
                }
                from = from.max(b);
            }
        }
    }
    best.map(|b| b.1)
}

/// Even pieces of a run, each about `want` and no longer than `most`.
fn even(lo: f64, hi: f64, want: f64, most: f64) -> Vec<(f64, f64)> {
    let all = hi - lo;
    let count = |v: f64| ((all + BETWEEN) / (v + BETWEEN) - 1e-9).max(1.0);
    let n = count(want.max(LEAST)).round().max(count(most.max(LEAST)).ceil());
    let n = n.min(((all + BETWEEN) / (LEAST + BETWEEN)).floor().max(1.0));
    let each = (all - (n - 1.0) * BETWEEN) / n;
    (0..n as usize)
        .map(|k| {
            let a = lo + k as f64 * (each + BETWEEN);
            (a, a + each)
        })
        .collect()
}

impl Drawer {
    fn track(&self, on_plate: bool, axis: usize, half: bool, clearance: f64, least: f64) -> Track {
        let size = [self.width, self.depth][axis];
        if !on_plate {
            return Track {
                lines: None,
                between: BETWEEN,
                cells: (self.gap, size - self.gap),
                lo: self.gap,
                hi: size - self.gap,
                least,
            };
        }
        let sides = self.sides();
        let side = [sides.0, sides.1].into_iter().nth(axis).unwrap();
        let (mut lines, mut at) = (vec![side.start], side.start);
        for c in &side.cells {
            if half && *c > 0.75 {
                lines.push(at + c * self.pitch / 2.0);
            }
            at += c * self.pitch;
            lines.push(at);
        }
        let least = lines.windows(2).map(|w| w[1] - w[0]).fold(f64::MAX, f64::min) - clearance;
        let cells = (side.start + clearance / 2.0, at - clearance / 2.0);
        let (lo, hi) = self.walls(&side, size);
        Track {
            between: clearance,
            cells,
            lo: lo.unwrap_or(cells.0),
            hi: hi.unwrap_or(cells.1),
            least,
            lines: Some(lines),
        }
    }

    /// The walls beside the plate's cells, where there is space left to reach into.
    /// A plate kept small on purpose leaves more than a cell, and that is for trays.
    fn walls(&self, side: &Side, size: f64) -> (Option<f64>, Option<f64>) {
        let end = side.start + side.cells.iter().sum::<f64>() * self.pitch;
        let (lo, hi) = (self.gap, size - self.gap);
        let near = |v: f64| v > 1.0 && v <= self.pitch;
        (near(side.start - lo).then_some(lo), near(hi - end).then_some(hi))
    }

    fn plated(&self) -> bool {
        let (x, y) = self.sides();
        self.has_plate(&x, &y)
    }

    fn sits(&self, i: &Item) -> bool {
        self.plated() && i.grid && (i.pitch - self.pitch).abs() < 0.01
    }

    /// Moves some sides of one organizer. Returns everything that changed.
    pub fn stretch(&self, items: &[Item], ask: &Stretch) -> Result<Vec<Moved>, String> {
        self.check()?;
        let me = items.iter().position(|i| i.id == ask.id).ok_or("That organizer is gone.")?;
        // A flat tray beside the baseplate can't be pulled over it.
        let (x, y) = self.sides();
        let plate = [x.ends.0, y.ends.0, x.ends.1, y.ends.1];
        let mut all = items.to_vec();
        if self.plated() && !self.sits(&items[me]) && !hits(items[me].body(), plate) {
            all.push(Item {
                id: String::from("baseplate"),
                grid: false,
                ..self.blank(plate, BETWEEN)
            });
        }
        Ok(self.pull(&all, me, ask, LEAST))
    }

    fn pull(&self, items: &[Item], me: usize, ask: &Stretch, least: f64) -> Vec<Moved> {
        let (mine, on_plate) = (&items[me], self.sits(&items[me]));
        let soft: Vec<bool> = items
            .iter()
            .map(|o| ask.link && o.soft && self.sits(o) == on_plate && (!on_plate || o.half || !mine.half))
            .collect();
        let start: Vec<Rect> = items.iter().map(|i| i.body()).collect();
        let mut now = start.clone();
        let step = if ask.step > 0.0 { ask.step } else { 1.0 };
        for side in 0..4 {
            if !ask.sides[side] || !ask.to[side].is_finite() {
                continue;
            }
            // Work as if the side always moves towards larger numbers.
            let (axis, cross) = (side % 2, 1 - side % 2);
            let sign = if side > 1 { 1.0 } else { -1.0 };
            let (ahead, behind) = (side, (side + 2) % 4);
            let track = self.track(on_plate, axis, mine.half, mine.clearance, least);
            // On a plate each bin keeps its own distance from the cell line.
            let gap = |k: usize| {
                if on_plate {
                    (mine.clearance + items[k].clearance) / 2.0
                } else {
                    BETWEEN
                }
            };
            let (cur, back, want) = (sign * now[me][ahead], sign * now[me][behind], sign * ask.to[side]);
            // Neighbours this close would lose their gap if the side went past.
            let slack = track.between - 0.01;
            let level = |a: &Rect, b: &Rect| a[cross] < b[cross + 2] + slack && b[cross] < a[cross + 2] + slack;
            let mut most = if sign > 0.0 { track.hi } else { -track.lo };
            let mut push = vec![];
            for (k, o) in items.iter().enumerate() {
                let body = now[k];
                if k == me {
                    continue;
                }
                let mut near = sign * body[behind];
                let mut faces = level(&now[me], &body);
                if !soft[k] {
                    // Tools that stick out need their room too.
                    let c = o.claim();
                    if sign * c[behind] >= cur - 0.01 {
                        near = sign * c[behind];
                        faces = level(&now[me], &c);
                    }
                }
                if !faces || near < cur - 0.01 {
                    continue;
                }
                if soft[k] {
                    let far = (sign * body[ahead]).min(if sign > 0.0 { track.cells.1 } else { -track.cells.0 });
                    let own = if on_plate {
                        track.least + mine.clearance - items[k].clearance
                    } else {
                        LEAST
                    };
                    most = most.min((far - own - gap(k)).max(near - gap(k)));
                    push.push(k);
                } else {
                    most = most.min(near - track.between);
                }
            }
            // A bin always keeps a whole cell, so the part past the cells doesn't count.
            let low = back.max(if sign > 0.0 { track.cells.0 } else { -track.cells.1 }) + track.least;
            if most < low - 0.01 {
                continue;
            }
            let near = |list: Vec<f64>| list.into_iter().min_by(|a, b| (a - want).abs().total_cmp(&(b - want).abs()));
            let v = match &track.lines {
                Some(lines) => {
                    let wall = if sign > 0.0 { track.hi } else { -track.lo };
                    let ends = lines.iter().map(|l| sign * l - track.between / 2.0).chain([wall]);
                    near(ends.filter(|v| *v >= low - 0.01 && *v <= most + 0.01).collect()).unwrap_or(cur)
                }
                None => {
                    let mut at = vec![if sign > 0.0 { track.hi } else { -track.lo }];
                    for (k, r) in now.iter().enumerate().filter(|r| r.0 != me) {
                        // Line up with a neighbour's far side, or meet its near one.
                        at.push(sign * r[ahead]);
                        at.push(sign * r[behind] - track.between);
                        if !soft[k] {
                            at.push(sign * items[k].claim()[behind] - track.between);
                        }
                    }
                    let stick = near(at).filter(|v| step >= 0.1 && (v - want).abs() < PULL);
                    let v = stick.unwrap_or(back + ((want - back) / step).round() * step);
                    v.min(most).max(low)
                }
            };
            now[me][ahead] = sign * v;
            for k in push {
                if sign * now[k][behind] < v + gap(k) - 1e-9 {
                    now[k][behind] = sign * (v + gap(k));
                }
            }
            if v < cur - 1e-9 {
                for k in 0..items.len() {
                    let r = now[k];
                    let old = sign * r[behind];
                    if k == me || !soft[k] || !level(&now[me], &r) || (old - cur - gap(k)).abs() > 0.6 {
                        continue;
                    }
                    // Only into space that is really open.
                    let mut strip = r;
                    strip[ahead] = sign * (old - 0.02);
                    strip[behind] = sign * (v + 0.02);
                    strip[cross] -= track.between - 0.02;
                    strip[cross + 2] += track.between - 0.02;
                    let taken = |j: usize| hits(strip, now[j]) || (!soft[j] && hits(strip, items[j].claim()));
                    if !(0..items.len()).any(|j| j != k && j != me && taken(j)) {
                        now[k][behind] = sign * (v + gap(k));
                    }
                }
            }
        }
        now.iter()
            .zip(&start)
            .zip(items)
            .filter(|((a, b), _)| a.iter().zip(*b).any(|(a, b)| (a - b).abs() > 1e-6))
            .map(|((a, _), i)| Moved { id: i.id.clone(), at: *a })
            .collect()
    }

    fn blank(&self, r: Rect, clearance: f64) -> Item {
        let (w, d) = (r[2] - r[0], r[3] - r[1]);
        Item {
            id: String::new(),
            name: String::new(),
            w,
            d,
            top: 0.0,
            reach: [-w / 2.0, -d / 2.0, w / 2.0, d / 2.0],
            grid: true,
            half: false,
            soft: false,
            over: [0.0; 4],
            pitch: self.pitch,
            clearance,
            x: r[0],
            y: r[1],
            turn: 0,
        }
    }

    /// The plate cell under a point.
    fn cell(&self, p: P2, clearance: f64) -> Rect {
        let run = |axis: usize| {
            let t = self.track(true, axis, false, clearance, 0.0);
            let l = t.lines.unwrap();
            let k = l[1..l.len() - 1].iter().filter(|v| **v <= p[axis]).count();
            (l[k] + clearance / 2.0, l[k + 1] - clearance / 2.0)
        };
        let (x, y) = (run(0), run(1));
        [x.0, y.0, x.1, y.1]
    }

    /// A new outline dragged from one point to another. `None` when the drag
    /// starts on something.
    pub fn draw(&self, items: &[Item], from: P2, to: P2, clearance: f64, step: f64) -> Result<Option<Rect>, String> {
        self.check()?;
        let on_plate = self.plated();
        let busy = |r: Rect| items.iter().any(|o| hits(r, o.claim()) || hits(r, o.body()));
        let (first, goal) = if on_plate {
            let (a, b) = (self.cell(from, clearance), self.cell(to, clearance));
            let mut goal = [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
            // Drawing into the leftover edge takes the bin to the wall.
            for axis in 0..2 {
                let t = self.track(true, axis, false, clearance, 0.0);
                if from[axis].min(to[axis]) < t.cells.0 {
                    goal[axis] = t.lo;
                }
                if from[axis].max(to[axis]) > t.cells.1 {
                    goal[axis + 2] = t.hi;
                }
            }
            (a, goal)
        } else {
            let mut p = [0.0; 2];
            for axis in 0..2 {
                let t = self.track(false, axis, false, 0.0, 0.0);
                let v = from[axis].clamp(t.lo, t.hi);
                let edges = items
                    .iter()
                    .flat_map(|o| [o.claim()[axis + 2] + BETWEEN, o.claim()[axis] - BETWEEN]);
                let near = edges.chain([t.lo, t.hi]).min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()));
                p[axis] = near
                    .filter(|n| (n - v).abs() < PULL)
                    .unwrap_or((v / step.max(0.01)).round() * step.max(0.01));
                p[axis] = p[axis].clamp(t.lo, t.hi);
            }
            // Sticking to an edge must not land on something else, or in the
            // gap that belongs to it.
            let point = |p: P2| grown([p[0], p[1], p[0], p[1]], BETWEEN - 0.02);
            if busy(point(p)) {
                p = from;
            }
            if busy(point(p)) {
                return Ok(None);
            }
            ([p[0], p[1], p[0], p[1]], [to[0], to[1], to[0], to[1]])
        };
        if on_plate && busy(first) {
            return Ok(None);
        }
        let mut all = items.to_vec();
        all.push(self.blank(first, clearance));
        if !on_plate {
            all.last_mut().unwrap().grid = false;
        }
        let ask = Stretch {
            id: String::new(),
            to: goal,
            sides: if on_plate {
                [true; 4]
            } else {
                [goal[0] < first[0], goal[1] < first[1], goal[2] >= first[2], goal[3] >= first[3]]
            },
            link: false,
            step,
        };
        let moved = self.pull(&all, items.len(), &ask, 0.0);
        Ok(Some(moved.first().map_or(first, |m| m.at)))
    }

    /// Everything in the way, and the area bins may use.
    fn open(&self, items: &[Item], skip: &str, clearance: f64) -> (Rect, Vec<Rect>) {
        let there = items.iter().filter(|o| o.id != skip);
        if !self.plated() {
            let g = self.gap;
            let all = [g, g, self.width - g, self.depth - g];
            return (all, there.map(|o| grown(o.claim(), BETWEEN)).collect());
        }
        // Rounded out to whole cells, so what is left is whole cells too.
        let tracks = [0, 1].map(|a| self.track(true, a, false, clearance, 0.0).lines.unwrap());
        let out = |r: Rect| {
            let lo = |a: usize| tracks[a].iter().copied().filter(|l| *l <= r[a] + 0.01).fold(tracks[a][0], f64::max);
            let hi = |a: usize| {
                let last = tracks[a][tracks[a].len() - 1];
                tracks[a].iter().copied().filter(|l| *l >= r[a + 2] - 0.01).fold(last, f64::min)
            };
            [lo(0), lo(1), hi(0), hi(1)]
        };
        let ends = |a: usize| (tracks[a][0], tracks[a][tracks[a].len() - 1]);
        let all = [ends(0).0, ends(1).0, ends(0).1, ends(1).1];
        (all, there.map(|o| o.claim()).filter(|c| hits(*c, all)).map(out).collect())
    }

    /// The open space around a point, cut down to what the printer can make.
    pub fn room(&self, items: &[Item], at: P2, clearance: f64, bed: P2) -> Result<Option<Rect>, String> {
        self.check()?;
        let (all, blocks) = self.open(items, "", clearance);
        let Some(r) = largest(all, &blocks, Some([at[0], at[1], at[0], at[1]])) else {
            return Ok(None);
        };
        let part = |axis: usize| {
            let (lo, hi, p) = (r[axis], r[axis + 2], at[axis]);
            if !self.plated() {
                let l = even(lo, hi, hi - lo, bed[axis]);
                return *l.iter().find(|s| p <= s.1 + BETWEEN / 2.0).unwrap_or(&l[l.len() - 1]);
            }
            // Whole cells, shared out as evenly as they go.
            let lines: Vec<f64> = self.track(true, axis, false, clearance, 0.0).lines.unwrap();
            let l: Vec<f64> = lines.into_iter().filter(|v| *v >= lo - 0.01 && *v <= hi + 0.01).collect();
            let n = l.len() - 1;
            let fit = ((bed[axis] + clearance) / self.pitch + 1e-9).floor().max(1.0) as usize;
            let parts = n.div_ceil(fit);
            let cut = |k: usize| l[(k * n).div_ceil(parts)];
            let k = (1..=parts).find(|k| p <= cut(*k)).unwrap_or(parts);
            (cut(k - 1) + clearance / 2.0, cut(k) - clearance / 2.0)
        };
        let (x, y) = (part(0), part(1));
        let r = [x.0, y.0, x.1, y.1];
        if !self.plated() {
            return Ok(Some(r));
        }
        let w = self.to_wall(items, "", r, clearance, [true; 4]);
        let fits = |a: usize| w[a + 2] - w[a] <= bed[a] + 0.01;
        Ok(Some(if fits(0) && fits(1) { w } else { r }))
    }

    /// The most open space one organizer can grow into from where it is.
    pub fn grow(&self, items: &[Item], id: &str) -> Result<Option<Rect>, String> {
        self.check()?;
        let i = items.iter().find(|i| i.id == id).ok_or("That organizer is gone.")?;
        let (all, blocks) = self.open(items, id, i.clearance);
        let on = self.sits(i);
        let c = if on { i.clearance / 2.0 } else { 0.0 };
        if on != self.plated() {
            return Ok(None);
        }
        let k = grown(i.body(), c);
        let keep = [k[0].max(all[0]), k[1].max(all[1]), k[2].min(all[2]), k[3].min(all[3])];
        Ok(largest(all, &blocks, Some(keep)).map(|r| {
            let r = grown(r, -c);
            if on {
                self.to_wall(items, id, r, i.clearance, [true; 4])
            } else {
                r
            }
        }))
    }

    /// Bins of any size that cover all open space, each about the wanted size.
    pub fn cover(&self, items: &[Item], want: P2, bed: P2) -> Result<Vec<Rect>, String> {
        self.check()?;
        if self.plated() {
            return Ok(vec![]);
        }
        let (all, mut blocks) = self.open(items, "", BETWEEN);
        let mut out = vec![];
        while let Some(r) = largest(all, &blocks, None) {
            let (xs, ys) = (even(r[0], r[2], want[0], bed[0]), even(r[1], r[3], want[1], bed[1]));
            for y in ys.iter().rev() {
                for x in &xs {
                    out.push([x.0, y.0, x.1, y.1]);
                }
            }
            blocks.push(grown(r, BETWEEN));
            if out.len() > 400 {
                return Err("That is more than 400 bins. Make them bigger.".into());
            }
        }
        Ok(out)
    }
}

/// Whole cells under an outline, and how far it reaches past them.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Fit {
    pub cells: P2,
    /// Left, front, right, back, as it stands in the drawer.
    pub over: Rect,
}

/// What a move does to everything in the drawer.
#[derive(Clone, Debug, Serialize)]
pub struct Arranged {
    /// The moved organizer first, then every other one that changes.
    pub moved: Vec<Moved>,
    pub ok: bool,
}

impl Drawer {
    /// Stretches an outline over the leftover edge to the drawer wall, on the
    /// sides asked for that end at the last cell with nothing in the way.
    pub fn to_wall(&self, items: &[Item], skip: &str, r: Rect, clearance: f64, sides: [bool; 4]) -> Rect {
        let mut out = r;
        if !self.plated() {
            return out;
        }
        for k in 0..4 {
            let (axis, cross) = (k % 2, 1 - k % 2);
            let t = self.track(true, axis, false, clearance, 0.0);
            let (cell, wall) = if k < 2 { (t.cells.0, t.lo) } else { (t.cells.1, t.hi) };
            if !sides[k] || (out[k] - cell).abs() > 0.05 || (wall - cell).abs() < 0.5 {
                continue;
            }
            let mut strip = out;
            (strip[axis], strip[axis + 2]) = (cell.min(wall), cell.max(wall));
            strip[cross] -= 0.2;
            strip[cross + 2] += 0.2;
            if !items
                .iter()
                .any(|o| o.id != skip && (hits(strip, o.claim()) || hits(strip, o.body())))
            {
                out[k] = wall;
            }
        }
        out
    }

    /// Splits an outline on the plate into whole cells and what reaches past them.
    pub fn fit(&self, r: Rect, half: bool, clearance: f64) -> Option<Fit> {
        if !self.plated() {
            return None;
        }
        let run = |axis: usize| {
            let lines = self.track(true, axis, half, clearance, 0.0).lines.unwrap();
            let c = clearance / 2.0;
            let a = lines.iter().copied().find(|l| l + c >= r[axis] - 0.02)?;
            let b = lines.iter().copied().rev().find(|l| l - c <= r[axis + 2] + 0.02)?;
            let n = ((b - a) / self.pitch * 2.0).round() / 2.0;
            let tidy = |v: f64| if v < 0.02 { 0.0 } else { v };
            (n >= 0.5).then_some((n, tidy(a + c - r[axis]), tidy(r[axis + 2] - (b - c))))
        };
        let (x, y) = (run(0)?, run(1)?);
        Some(Fit {
            cells: [x.0, y.0],
            over: [x.1, y.1, x.2, y.2],
        })
    }

    /// The same organizer with another outline.
    fn put(&self, i: &Item, r: Rect) -> Option<Item> {
        let (a, b) = (r[2] - r[0], r[3] - r[1]);
        let (w, d) = if i.turn % 2 == 1 { (b, a) } else { (a, b) };
        let mut out = Item {
            w,
            d,
            ..i.at(r[0], r[1], i.turn)
        };
        if i.soft {
            out.reach = [-w / 2.0, -d / 2.0, w / 2.0, d / 2.0];
        }
        if self.sits(i) {
            let f = self.fit(r, i.half, i.clearance)?;
            let own = i.feet();
            let same = |a: f64, b: &[f64]| (a - b.iter().sum::<f64>()).abs() < 0.01;
            if !i.soft && !(same(f.cells[0], &own.0) && same(f.cells[1], &own.1)) {
                return None;
            }
            out.over = [0, 1, 2, 3].map(|k| f.over[(k + i.turn as usize) % 4]);
        } else if i.soft && a.min(b) < LEAST - 0.01 {
            return None;
        }
        Some(out)
    }

    /// Where an organizer lands when it is dragged this far.
    fn land(&self, items: &[Item], m: &Item, by: P2) -> Option<Rect> {
        let (o, b) = (m.over_here(), m.body());
        if !self.sits(m) {
            let s = self.snap(items, &m.at(m.x + by[0], m.y + by[1], m.turn)).ok()?;
            return Some([s.x, s.y, s.x + b[2] - b[0], s.y + b[3] - b[1]]);
        }
        let (sx, sy) = self.sides();
        let (fx, fy) = m.feet();
        let near = |side: &Side, feet: &[f64], v: f64| {
            let at = seats(&side.cells, feet)
                .into_iter()
                .map(|s| side.start + s * self.pitch + m.clearance / 2.0);
            at.min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()))
        };
        let (x, y) = (near(&sx, &fx, b[0] + o[0] + by[0])?, near(&sy, &fy, b[1] + o[1] + by[1])?);
        let mut r = [x, y, x + b[2] - b[0] - o[0] - o[2], y + b[3] - b[1] - o[1] - o[3]];
        // Pushed past the last cell, it reaches for the wall.
        for k in 0..4 {
            let t = self.track(true, k % 2, false, m.clearance, 0.0);
            let (cell, wall) = if k < 2 { (t.cells.0, t.lo) } else { (t.cells.1, t.hi) };
            let raw = b[k] + by[k % 2];
            let past = if k < 2 {
                raw < (cell + wall) / 2.0
            } else {
                raw > (cell + wall) / 2.0
            };
            if (r[k] - cell).abs() < 0.05 && (wall - cell).abs() > 0.5 && past {
                r[k] = wall;
            }
        }
        Some(r)
    }

    /// Whether these new outlines work together with everything else.
    fn works(&self, items: &[Item], new: &[(usize, Rect)]) -> bool {
        let mut all = items.to_vec();
        for (k, r) in new {
            let Some(i) = self.put(&items[*k], *r) else { return false };
            all[*k] = i;
        }
        let (sx, sy) = self.sides();
        new.iter().all(|(k, _)| {
            let i = &all[*k];
            let others: Vec<&Item> = all.iter().enumerate().filter(|(j, _)| j != k).map(|(_, o)| o).collect();
            // Off the plate, nothing else keeps a gap between them.
            let room = grown(i.body(), BETWEEN - 0.02);
            let near = |o: &&Item| hits(room, o.body());
            self.free(&others, i, false)
                && if self.sits(i) {
                    self.seated(i, &sx, &sy)
                } else {
                    !others.iter().any(near)
                }
        })
    }

    /// Whether these outlines put tools over a neighbor that was clear before.
    fn leans(&self, items: &[Item], new: &[(usize, Rect)]) -> bool {
        let mut all = items.to_vec();
        for (k, r) in new {
            if let Some(i) = self.put(&items[*k], *r) {
                all[*k] = i;
            }
        }
        let over = |a: &Item, b: &Item| hits(a.claim(), b.body()) || hits(b.claim(), a.body());
        let out = |i: &Item| !within(i.claim(), self.inside());
        new.iter().any(|(k, _)| {
            (out(&all[*k]) && !out(&items[*k]))
                || (0..all.len()).any(|j| j != *k && over(&all[*k], &all[j]) && !over(&items[*k], &items[j]))
        })
    }

    /// Moves an organizer. With `link`, bins in the way shrink, trade places
    /// or move over, and bins left behind by a small move grow after it.
    pub fn arrange(&self, items: &[Item], id: &str, by: P2, link: bool) -> Result<Arranged, String> {
        self.check()?;
        let me = items.iter().position(|i| i.id == id).ok_or("That organizer is gone.")?;
        let m = &items[me];
        let from = m.body();
        let tell = |new: Vec<(usize, Rect)>, ok: bool| {
            let moved = new
                .into_iter()
                .map(|(k, at)| Moved {
                    id: items[k].id.clone(),
                    at,
                })
                .collect();
            Ok(Arranged { moved, ok })
        };
        let Some(to) = self.land(items, m, by) else {
            return tell(
                vec![(me, [from[0] + by[0], from[1] + by[1], from[2] + by[0], from[3] + by[1]])],
                false,
            );
        };
        let alone = vec![(me, to)];
        if to.iter().zip(from).all(|(a, b)| (a - b).abs() < 1e-6) || self.works(items, &alone) {
            return tell(alone, true);
        }
        if !link {
            return tell(alone, false);
        }
        let mid = [(to[0] + to[2]) / 2.0, (to[1] + to[3]) / 2.0];
        let holds = |r: Rect| r[0] <= mid[0] && mid[0] <= r[2] && r[1] <= mid[1] && mid[1] <= r[3];
        let under = (0..items.len()).find(|k| *k != me && self.sits(&items[*k]) == self.sits(m) && holds(items[*k].body()));
        let trade = under.and_then(|k| self.trade(items, me, k, to));
        let alike = under.is_some_and(|k| {
            let (a, b) = (m.body(), items[k].body());
            let near = |x: usize| {
                let q = (a[x + 2] - a[x]) / (b[x + 2] - b[x]);
                (0.6..1.7).contains(&q)
            };
            near(0) && near(1)
        });
        let tries = if alike {
            [trade, self.make_way(items, me, to)]
        } else {
            [self.make_way(items, me, to), trade]
        };
        for new in tries.into_iter().flatten() {
            if self.works(items, &new) && !self.leans(items, &new) {
                return tell(new, true);
            }
        }
        tell(alone, false)
    }

    /// Two organizers take each other's place. Bins take the size as well.
    fn trade(&self, items: &[Item], a: usize, b: usize, to: Rect) -> Option<Vec<(usize, Rect)>> {
        let slot = |i: &Item, from: &Item| {
            let mut r = from.body();
            let o = from.over_here();
            // Each keeps its own distance from the cell lines.
            let c = if self.sits(i) { (from.clearance - i.clearance) / 2.0 } else { 0.0 };
            for k in 0..4 {
                if o[k] == 0.0 {
                    r[k] += if k < 2 { -c } else { c };
                }
            }
            r
        };
        let fill = |i: &Item, from: &Item, r: Rect, near: P2| {
            if i.soft {
                return Some(r);
            }
            // One of a fixed size stands on the cells alone.
            let p = from.over_here();
            let r = [r[0] + p[0], r[1] + p[1], r[2] - p[2], r[3] - p[3]];
            let ((w, d), o) = (i.size(), i.over_here());
            let (w, d) = (w - o[0] - o[2], d - o[1] - o[3]);
            let ok = w <= r[2] - r[0] + 0.01 && d <= r[3] - r[1] + 0.01;
            let (x, y) = (near[0].min(r[2] - w).max(r[0]), near[1].min(r[3] - d).max(r[1]));
            ok.then_some([x, y, x + w, y + d])
        };
        let (ra, rb) = (slot(&items[a], &items[b]), slot(&items[b], &items[a]));
        Some(vec![
            (a, fill(&items[a], &items[b], ra, [to[0], to[1]])?),
            (b, fill(&items[b], &items[a], rb, [rb[0], rb[1]])?),
        ])
    }

    /// Puts one organizer down and fits the others around it.
    fn make_way(&self, items: &[Item], me: usize, to: Rect) -> Option<Vec<(usize, Rect)>> {
        let m = &items[me];
        let on = self.sits(m);
        let from = m.body();
        let gap = |k: usize| if on { (m.clearance + items[k].clearance) / 2.0 } else { BETWEEN };
        let same = |k: usize| items[k].soft && self.sits(&items[k]) == on;
        let mut now: Vec<Item> = items.to_vec();
        now[me] = self.put(m, to)?;
        let area = |r: Rect| (r[2] - r[0]).max(0.0) * (r[3] - r[1]).max(0.0);
        let (mut cut, mut away) = (false, vec![]);
        for k in 0..items.len() {
            let r = items[k].body();
            if k == me || !hits(grown(to, gap(k) - 0.02), r) {
                continue;
            }
            // The biggest piece left on one side of it.
            let sides = [0, 1, 2, 3].map(|s| {
                let mut p = r;
                p[(s + 2) % 4] = if s < 2 {
                    p[s + 2].min(to[s] - gap(k))
                } else {
                    p[s - 2].max(to[s] + gap(k))
                };
                p
            });
            let best = sides
                .into_iter()
                .filter(|p| area(*p) >= area(r) * 0.4 && same(k))
                .filter_map(|p| self.put(&items[k], p).map(|i| (area(p), i)))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            match best {
                Some((_, i)) => {
                    now[k] = i;
                    cut = true;
                }
                None => away.push(k),
            }
        }
        // Bins that shared a wall with it follow, if this was a small move.
        if cut && away.is_empty() && hits(to, from) {
            for s in 0..4 {
                let (cross, sign) = (1 - s % 2, if s < 2 { 1.0 } else { -1.0 });
                if sign * (to[s] - from[s]) < 0.05 {
                    continue;
                }
                for k in 0..items.len() {
                    let (r, back) = (now[k].body(), (s + 2) % 4);
                    let level = from[cross] < r[cross + 2] && r[cross] < from[cross + 2];
                    if k == me || !same(k) || !level || (sign * (from[s] - r[back]) - gap(k)).abs() > 0.6 {
                        continue;
                    }
                    let mut p = r;
                    p[back] = to[s] - sign * gap(k);
                    let Some(i) = self.put(&now[k], p) else { continue };
                    let clear = |j: usize| !hits(grown(p, gap(k) - 0.02), now[j].body());
                    if (0..items.len()).all(|j| j == k || clear(j)) {
                        now[k] = i;
                    }
                }
            }
        }
        // The rest go where it came from, or to the first open place.
        for (n, &k) in away.iter().enumerate() {
            let there: Vec<Item> = (0..items.len())
                .filter(|j| !away[n..].contains(j))
                .map(|j| now[j].clone())
                .collect();
            let refs: Vec<&Item> = there.iter().collect();
            let o = items[k].over_here();
            let bare = self.put(&items[k], {
                let r = items[k].body();
                [r[0] + o[0], r[1] + o[1], r[2] - o[2], r[3] - o[3]]
            })?;
            let (w, d) = bare.size();
            let own = m.over_here();
            let f = [from[0] + own[0], from[1] + own[1], from[2] - own[2], from[3] - own[3]];
            let corners = [[f[0], f[1]], [f[2] - w, f[1]], [f[0], f[3] - d], [f[2] - w, f[3] - d]];
            let (sx, sy) = self.sides();
            let ok = |i: &Item| {
                let apart = |o: &&Item| hits(grown(i.body(), BETWEEN - 0.02), o.body());
                self.free(&refs, i, false)
                    && if self.sits(i) {
                        self.seated(i, &sx, &sy)
                    } else {
                        !refs.iter().any(apart)
                    }
            };
            let near = corners.into_iter().map(|c| bare.at(c[0], c[1], bare.turn)).find(|i| ok(i));
            now[k] = match near {
                Some(i) => i,
                None => {
                    let s = self.spot(&there, &bare).ok()??;
                    if s.turn != bare.turn {
                        return None;
                    }
                    bare.at(s.x, s.y, s.turn)
                }
            };
        }
        let changed = |k: usize| now[k].body().iter().zip(items[k].body()).any(|(a, b)| (a - b).abs() > 1e-6);
        let rest = (0..items.len()).filter(|k| *k != me && changed(*k));
        Some(std::iter::once(me).chain(rest).map(|k| (k, now[k].body())).collect())
    }

    /// Carries everything over to a drawer of another size. Bins that touched a
    /// wall stay on it, and bins that no longer fit are cut back.
    pub fn carry(&self, next: &Drawer, items: &[Item], bed: P2) -> Result<Vec<Moved>, String> {
        self.check()?;
        next.check()?;
        if self.plated() != next.plated() || (self.pitch - next.pitch).abs() > 1e-6 {
            return Ok(vec![]);
        }
        let most = bed[0].max(bed[1]);
        let (was, now) = (self.sides(), next.sides());
        // First everything goes to its place at its own size, or smaller if it has to.
        // `grow` takes what touched a far wall on to the new one.
        let place = |i: &Item, grow: bool| {
            let (b, o) = (i.body(), i.over_here());
            let mut r = b;
            for (axis, (a, z)) in [(&was.0, &now.0), (&was.1, &now.1)].into_iter().enumerate() {
                if next.sits(i) {
                    let (n, all) = (z.cells.iter().sum::<f64>(), a.cells.iter().sum::<f64>());
                    let half = |v: f64| (v * 2.0).round() / 2.0;
                    let mut lo = half((b[axis] + o[axis] - a.start) / self.pitch);
                    let size = half((b[axis + 2] - o[axis + 2] - b[axis] - o[axis] + i.clearance) / self.pitch);
                    let mut hi = lo + size;
                    if i.soft {
                        if grow && o[axis + 2] > 0.0 && hi >= all - 0.01 && (n - lo) * self.pitch <= most {
                            hi = n.max(hi);
                        }
                        hi = hi.min(n);
                    }
                    if !i.soft || hi - lo < size.min(1.0) {
                        lo = lo.min(n - size).max(0.0);
                        hi = lo + size;
                    }
                    r[axis] = z.start + lo * self.pitch + i.clearance / 2.0;
                    r[axis + 2] = z.start + hi * self.pitch - i.clearance / 2.0;
                } else if !next.plated() {
                    let (old, new) = ([self.width, self.depth][axis] - self.gap, [next.width, next.depth][axis] - next.gap);
                    let size = b[axis + 2] - b[axis];
                    if i.soft {
                        if (b[axis] - self.gap).abs() < 0.6 {
                            r[axis] = next.gap;
                        }
                        let touch = (b[axis + 2] - old).abs() < 0.6;
                        if (grow && touch && new - r[axis] <= most) || b[axis + 2] > new {
                            r[axis + 2] = new;
                        }
                    }
                    // Too little left, or it can't change size, so it slides over.
                    if r[axis + 2] - r[axis] < LEAST.min(size) - 0.01 || r[axis + 2] > new + 1e-6 {
                        r[axis] = (new - size).max(next.gap);
                        r[axis + 2] = r[axis] + size;
                    }
                }
            }
            r
        };
        // Half a cell at the end of one plate can be inside a whole cell of the
        // next, where only half-size feet sit.
        let halved = |i: &Item| {
            let small = Item { half: true, ..i.clone() };
            (i.soft && next.sits(i)).then(|| next.put(&small, place(i, false))).flatten()
        };
        let mut all: Vec<Item> = items
            .iter()
            .map(|i| next.put(i, place(i, false)).or_else(|| halved(i)).unwrap_or(i.clone()))
            .collect();
        let clear = |all: &[Item], k: usize, r: Rect| {
            let room = if next.sits(&all[k]) { r } else { grown(r, BETWEEN - 0.02) };
            !(0..all.len()).any(|j| j != k && hits(room, all[j].body()))
        };
        // What no longer fits its place moves along, or to the first open one.
        let shift = [now.0.start - was.0.start, now.1.start - was.1.start];
        for k in 0..all.len() {
            let i = all[k].clone();
            let rest: Vec<Item> = all.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, o)| o.clone()).collect();
            let refs: Vec<&Item> = rest.iter().collect();
            let on = next.sits(&i);
            let ok = |i: &Item| {
                let seated = !on || next.seated(i, &now.0, &now.1);
                next.free(&refs, i, false) && seated && (next.plated() || clear(&all, k, i.body()))
            };
            if ok(&i) {
                continue;
            }
            let s = next.snap(&[], &i)?;
            let near = [i.at(i.x + shift[0], i.y + shift[1], i.turn), i.at(s.x, s.y, i.turn)];
            let there = near.into_iter().find(|i| ok(i));
            let open = || {
                next.spot(&rest, &i)
                    .ok()
                    .flatten()
                    .filter(|s| s.turn == i.turn)
                    .map(|s| i.at(s.x, s.y, s.turn))
            };
            // Half a cell may have nowhere left to stand, so it becomes a whole one.
            let whole = || {
                let up = |v: Vec<f64>| v.iter().sum::<f64>().ceil() * i.pitch - i.clearance;
                let (fx, fy) = i.feet();
                let (w, d) = (up(fx), up(fy));
                let mut big = Item {
                    over: [0.0; 4],
                    ..i.clone()
                };
                (big.w, big.d) = if i.turn % 2 == 1 { (d, w) } else { (w, d) };
                big.reach = [-big.w / 2.0, -big.d / 2.0, big.w / 2.0, big.d / 2.0];
                let s = next.spot(&rest, &big).ok().flatten().filter(|s| on && i.soft && s.turn == i.turn);
                s.map(|s| big.at(s.x, s.y, s.turn))
            };
            if let Some(i) = there.or_else(open).or_else(whole) {
                all[k] = i;
            }
        }
        // Then what stood against a wall goes back to it, where that is clear.
        for k in 0..all.len() {
            let sides = items[k].over_here().map(|v| v > 0.0);
            for grow in [true, false] {
                let r = if grow { place(&items[k], true) } else { all[k].body() };
                let stayed = grow && {
                    let a = place(&items[k], false);
                    a.iter().zip(all[k].body()).all(|(a, b)| (a - b).abs() < 1e-6)
                };
                if (grow && !(all[k].soft && stayed)) || (next.plated() && !next.sits(&all[k])) || !clear(&all, k, r) {
                    continue;
                }
                let r = if next.sits(&all[k]) {
                    next.to_wall(&all, &all[k].id, r, all[k].clearance, sides)
                } else {
                    r
                };
                if let Some(i) = next.put(&all[k], r) {
                    all[k] = i;
                    break;
                }
            }
        }
        let new = items
            .iter()
            .zip(&all)
            .filter(|(a, b)| a.body().iter().zip(b.body()).any(|(a, b)| (a - b).abs() > 1e-6));
        Ok(new
            .map(|(_, b)| Moved {
                id: b.id.clone(),
                at: b.body(),
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn any(width: f64, depth: f64) -> Drawer {
        Drawer {
            width,
            depth,
            grid: false,
            ..Drawer::default()
        }
    }

    fn bin(id: usize, r: Rect, d: &Drawer) -> Item {
        Item {
            id: id.to_string(),
            grid: d.grid,
            soft: true,
            ..d.blank(r, 0.5)
        }
    }

    fn apart(items: &[Item], d: &Drawer) {
        let gap = 0.49;
        for (k, a) in items.iter().enumerate() {
            let r = a.body();
            assert!(
                r[0] > d.gap - 0.01 && r[1] > d.gap - 0.01 && r[2] < d.width - d.gap + 0.01 && r[3] < d.depth - d.gap + 0.01,
                "{r:?}"
            );
            assert!((r[2] - r[0]).min(r[3] - r[1]) > LEAST - 0.02, "{r:?}");
            for b in &items[k + 1..] {
                assert!(!hits(grown(r, gap), b.body()), "{r:?} {:?}", b.body());
            }
        }
    }

    fn apply(d: &Drawer, items: &mut [Item], moved: &[Moved]) {
        for m in moved {
            let i = items.iter_mut().find(|i| i.id == m.id).unwrap();
            *i = Item {
                soft: i.soft,
                ..d.put(&Item { soft: true, ..i.clone() }, m.at).unwrap()
            };
        }
    }

    fn covered(items: &[Item]) -> f64 {
        items.iter().map(|i| (i.w + 0.5) * (i.d + 0.5)).sum()
    }

    #[test]
    fn covers_an_odd_drawer_wall_to_wall() {
        for (w, dp) in [(570.0, 400.0), (313.7, 221.3), (1000.0, 97.0)] {
            let d = any(w, dp);
            let items: Vec<Item> = d
                .cover(&[], [90.0, 70.0], [250.0, 250.0])
                .unwrap()
                .iter()
                .enumerate()
                .map(|(k, r)| bin(k, *r, &d))
                .collect();
            apart(&items, &d);
            assert!((covered(&items) - (w - 0.5) * (dp - 0.5)).abs() < 1e-6);
        }
    }

    /// Drags sides about at random. Nothing may ever overlap, leave the drawer
    /// or shrink away, and shared walls must not open gaps in a full drawer.
    #[test]
    fn random_drags_stay_legal() {
        let mut seed = 7u64;
        let mut roll = |n: f64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as f64 / (1u64 << 31) as f64 * n
        };
        let (mut tried, mut done) = (0, 0);
        for round in 0..60 {
            let d = Drawer {
                grid: round % 3 == 0,
                ..any(200.0 + roll(500.0), 200.0 + roll(400.0))
            };
            let mut items: Vec<Item> = if d.grid {
                let l = d.fill_bins(&[], [1.0 + roll(3.0), 1.0 + roll(3.0)], 0.5).unwrap();
                l.iter()
                    .enumerate()
                    .map(|(k, b)| bin(k, [b.x, b.y, b.x + b.w * 42.0 - 0.5, b.y + b.d * 42.0 - 0.5], &d))
                    .collect()
            } else {
                let l = d.cover(&[], [40.0 + roll(100.0), 40.0 + roll(100.0)], [250.0, 250.0]).unwrap();
                l.iter().enumerate().map(|(k, r)| bin(k, *r, &d)).collect()
            };
            if roll(1.0) < 0.5 {
                items.remove(roll(items.len() as f64) as usize);
            }
            if items.is_empty() {
                continue;
            }
            items[0].soft = roll(1.0) < 0.5;
            for _ in 0..40 {
                let k = roll(items.len() as f64) as usize;
                let (side, corner) = (roll(4.0) as usize, roll(1.0) < 0.4);
                let mut sides = [false; 4];
                sides[side] = true;
                sides[(side + 1) % 4] = corner;
                let mut to = items[k].body();
                to.iter_mut().for_each(|v| *v += roll(160.0) - 80.0);
                let ask = Stretch {
                    id: items[k].id.clone(),
                    to,
                    sides,
                    link: roll(1.0) < 0.7,
                    step: 1.0,
                };
                let moved = d.stretch(&items, &ask).unwrap();
                assert!(moved.iter().all(|m| m.id != items[0].id || items[0].soft || k == 0));
                apply(&d, &mut items, &moved);
                apart(&items, &d);
                let plan = d.plan(&items).unwrap();
                assert!(plan.troubles.iter().all(|t| t.text.contains("too tall")), "{:?}", plan.troubles);
            }
            // Move whole organizers about, one of which may be a fixed size.
            for _ in 0..40 {
                let k = roll(items.len() as f64) as usize;
                let far = if roll(1.0) < 0.5 { 60.0 } else { 600.0 };
                let by = [roll(far) - far / 2.0, roll(far) - far / 2.0];
                let size = items[0].size();
                let a = d.arrange(&items, &items[k].id, by, roll(1.0) < 0.8).unwrap();
                tried += 1;
                if !a.ok {
                    continue;
                }
                done += 1;
                apply(&d, &mut items, &a.moved);
                let o = items[0].over;
                let bare = |s: (f64, f64), o: Rect| (s.0 - o[0] - o[2], s.1 - o[1] - o[3]);
                if !items[0].soft && !d.grid {
                    let (a, b) = (bare(items[0].size(), o), size);
                    assert!((a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6);
                }
                apart(&items, &d);
                let plan = d.plan(&items).unwrap();
                assert!(plan.troubles.iter().all(|t| t.text.contains("too tall")), "{:?}", plan.troubles);
            }
            // Whatever is open can be found by pointing at it.
            for _ in 0..20 {
                let at = [roll(d.width), roll(d.depth)];
                if let Some(r) = d.room(&items, at, 0.5, [250.0, 250.0]).unwrap() {
                    assert!(r[2] - r[0] < 250.01 && r[3] - r[1] < 250.01);
                    let mut all = items.clone();
                    all.push(d.put(&bin(999, r, &d), r).unwrap());
                    apart(&all, &d);
                }
                let to = [roll(d.width), roll(d.depth)];
                if let Some(r) = d.draw(&items, at, to, 0.5, 1.0).unwrap()
                    && (r[2] - r[0]).min(r[3] - r[1]) > LEAST
                {
                    let mut all = items.clone();
                    all.push(d.put(&bin(999, r, &d), r).unwrap());
                    apart(&all, &d);
                }
            }
        }
        assert!(done * 10 > tried * 8, "{done} of {tried} moves worked");
    }

    #[test]
    fn bins_reach_the_walls_on_a_plate() {
        let d = Drawer::default();
        let start = [12.25, 11.25, 95.75, 94.75];
        let items = vec![bin(0, start, &d)];
        // A side goes on to the wall.
        let ask = Stretch {
            id: "0".into(),
            to: [0.0, 0.0, 0.0, 0.0],
            sides: [true, true, false, false],
            link: true,
            step: 1.0,
        };
        assert_eq!(d.stretch(&items, &ask).unwrap()[0].at, [0.5, 0.5, 95.75, 94.75]);
        // So does the whole bin when it is pushed there, and it lets go again.
        let a = d.arrange(&items, "0", [500.0, 400.0], true).unwrap();
        assert!(a.ok);
        assert_eq!(a.moved[0].at, [474.25, 305.25, 569.5, 399.5]);
        let there = vec![d.put(&items[0], a.moved[0].at).unwrap()];
        assert!(d.plan(&there).unwrap().troubles.is_empty());
        let a = d.arrange(&there, "0", [-80.0, 0.0], true).unwrap();
        assert_eq!(a.moved[0].at, [390.25, 305.25, 473.75, 399.5]);
    }

    #[test]
    fn a_full_drawer_rearranges() {
        let d = any(301.0, 101.0);
        let row = [[0.5, 0.5, 100.0, 100.5], [100.5, 0.5, 200.0, 100.5], [200.5, 0.5, 300.5, 100.5]];
        let items: Vec<Item> = row.iter().enumerate().map(|(k, r)| bin(k, *r, &d)).collect();
        // Onto the far one: they trade places.
        let a = d.arrange(&items, "0", [190.0, 0.0], true).unwrap();
        assert!(a.ok && a.moved.len() == 2);
        assert_eq!((a.moved[0].at, a.moved[1].at), (row[2], row[0]));
        // A small push: one side shrinks and the other grows.
        let a = d.arrange(&items, "1", [20.0, 0.0], true).unwrap();
        assert!(a.ok && a.moved.len() == 3, "{a:?}");
        assert_eq!((a.moved[1].at[2], a.moved[2].at[0]), (120.5, 221.0));
        assert!(!d.arrange(&items, "1", [20.0, 0.0], false).unwrap().ok);
    }

    #[test]
    fn bins_stay_on_the_wall_when_the_drawer_changes() {
        for grid in [false, true] {
            let d = Drawer { grid, ..Drawer::default() };
            let r = d.to_wall(&[], "", [390.25, 11.25, 557.75, 94.75], 0.5, [true; 4]);
            let r = if grid { r } else { [390.0, 0.5, 569.5, 94.75] };
            let items = vec![d.put(&bin(0, r, &d), r).unwrap()];
            for width in [540.0, 575.0, 600.0] {
                let n = Drawer { width, ..d.clone() };
                let m = d.carry(&n, &items, [256.0, 256.0]).unwrap();
                let now = m.first().map_or(r, |m| m.at);
                assert!((now[2] - (width - 0.5)).abs() < 1e-6 && now[1] == 0.5, "{grid} {width} {now:?}");
                assert!(n.plan(&[n.put(&items[0], now).unwrap()]).unwrap().troubles.is_empty());
            }
        }
    }

    #[test]
    fn half_a_cell_at_the_end_moves_to_a_longer_plate() {
        // The first plate ends in half a cell, where whole feet can sit.
        let d = Drawer {
            width: 330.9,
            half: true,
            ..Drawer::default()
        };
        let s = d.sides().0;
        assert_eq!(s.cells.iter().sum::<f64>(), 7.5);
        let y = d.sides().1.start + 0.25;
        let x = s.start + 7.0 * 42.0 + 0.25;
        let r = d.to_wall(&[], "", [x, y, x + 20.5, y + 41.5], 0.5, [false, false, true, false]);
        let whole = Item {
            half: false,
            ..bin(0, r, &d)
        };
        let end = d.put(&whole, r).unwrap();
        assert!(end.over[2] > 0.0);
        let n = Drawer { width: 443.24, ..d.clone() };
        // A neighbour past it may leave no room to grow to the wall.
        for blocked in [false, true] {
            let mut all = vec![end.clone()];
            if blocked {
                let v = n.sides().0.start + 8.0 * 42.0 + 0.25;
                let far = [v - 42.0 * 0.5, y, v + 41.0, y + 41.5];
                let next = Item { half: true, ..bin(1, far, &n) };
                all.push(n.put(&next, far).unwrap());
            }
            let m = d.carry(&n, &all, [256.0, 256.0]).unwrap();
            let now = m.iter().find(|m| m.id == "0").unwrap().at;
            let fit = n.fit(now, false, 0.5).or_else(|| n.fit(now, true, 0.5));
            assert!(fit.is_some(), "{blocked} {now:?}");
            let there = n.put(&Item { half: true, ..end.clone() }, now).unwrap();
            assert!(n.plan(&[there]).unwrap().troubles.is_empty(), "{blocked} {now:?}");
        }
    }

    #[test]
    fn neighbours_share_a_moving_wall() {
        let d = any(201.0, 101.0);
        let mut items = vec![bin(0, [0.5, 0.5, 100.0, 100.5], &d), bin(1, [100.5, 0.5, 200.5, 100.5], &d)];
        let ask = |to: f64, link| Stretch {
            id: "0".into(),
            to: [0.0, 0.0, to, 0.0],
            sides: [false, false, true, false],
            link,
            step: 1.0,
        };
        let m = d.stretch(&items, &ask(130.2, true)).unwrap();
        apply(&d, &mut items, &m);
        assert_eq!((items[0].body()[2], items[1].body()[0]), (130.5, 131.0));
        // Back again, and the neighbour follows.
        let m = d.stretch(&items, &ask(60.2, true)).unwrap();
        apply(&d, &mut items, &m);
        assert_eq!((items[0].body()[2], items[1].body()[0]), (60.5, 61.0));
        // On its own it stops at the neighbour, and leaves a gap going back.
        assert!(d.stretch(&items, &ask(130.0, false)).unwrap().is_empty());
        let m = d.stretch(&items, &ask(40.2, false)).unwrap();
        assert_eq!(m.len(), 1);
        apply(&d, &mut items, &m);
        assert_eq!(d.grow(&items, "0").unwrap().unwrap()[2], 60.5);
    }

    #[test]
    fn trays_stay_beside_the_plate() {
        // The plate's front edge is at 11 mm when it isn't cut to fill the drawer.
        let d = Drawer {
            width: 570.0,
            depth: 418.0,
            fill: false,
            ..Drawer::default()
        };
        let mut tray = bin(0, [0.5, 0.5, 100.0, 15.5], &d);
        tray.grid = false;
        let ask = Stretch {
            id: "0".into(),
            to: [0.0, 0.0, 0.0, 200.0],
            sides: [false, false, false, true],
            link: true,
            step: 1.0,
        };
        let plate = d.plan(&[]).unwrap().plate.unwrap();
        for m in d.stretch(&[tray], &ask).unwrap() {
            assert!(m.id == "0" && m.at[3] <= plate[1] + 0.01, "{m:?} {plate:?}");
        }
    }

    #[test]
    fn drags_on_a_plate_land_on_cells() {
        let d = Drawer::default();
        let r = d.draw(&[], [20.0, 20.0], [130.0, 60.0], 0.5, 1.0).unwrap().unwrap();
        assert_eq!(r, [12.25, 11.25, 137.75, 94.75]);
        // From the leftover edge it starts at the walls.
        let r = d.draw(&[], [5.0, 5.0], [130.0, 60.0], 0.5, 1.0).unwrap().unwrap();
        assert_eq!(r, [0.5, 0.5, 137.75, 94.75]);
        let f = d.fit(r, false, 0.5).unwrap();
        assert_eq!((f.cells, f.over), ([3.0, 2.0], [11.75, 10.75, 0.0, 0.0]));
    }
}
