//! A drawer: its baseplate, and the rules for placing organizers in it.
//!
//! Positions are in mm from the front left inside corner. An organizer's x and
//! y are the front left corner of its body after turning. Turns are quarter
//! turns, counterclockwise seen from above.

use crate::bin::cells;
use crate::colors::Colors;
use crate::magnets::SKIN;
use crate::recipe::*;
use crate::units::both;
use serde::{Deserialize, Serialize};

/// Ridge height. The full socket is 4.65 mm to a knife edge; stopping short
/// leaves a 0.5 mm flat that a 0.4 mm nozzle can print.
const RIDGE: f64 = 4.4;
/// Taken off each side of a joint between two plate pieces.
const JOINT: f64 = 0.05;
const EPS: f64 = 1e-6;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Drawer {
    /// Inside size.
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    /// Inside corner radius.
    pub corner: f64,
    /// Space left at each wall.
    pub gap: f64,
    /// Space kept free above the tallest tool.
    pub above: f64,
    /// Whether there is a baseplate at all.
    pub grid: bool,
    /// "open", "floor" or "magnets"
    pub style: String,
    pub pitch: f64,
    /// Allow a half cell at the right and back.
    pub half: bool,
    /// Cells wanted; 0 is as many as fit.
    pub cols: f64,
    pub rows: f64,
    /// "left", "center" or "right"
    pub align_x: String,
    /// "front", "center" or "back"
    pub align_y: String,
    /// Extend the plate to the drawer walls.
    pub fill: bool,
    pub magnet_d: f64,
    pub magnet_h: f64,
    pub screws: bool,
    /// Pockets for magnets underneath, that hold the plate to a steel drawer.
    /// They take the place of the screws.
    pub under: bool,
    /// The plates' color is the body's.
    #[serde(flatten)]
    pub paint: Colors,
}

impl Default for Drawer {
    fn default() -> Self {
        Drawer {
            width: 570.0,
            depth: 400.0,
            height: 75.0,
            corner: 0.0,
            gap: 0.5,
            above: 3.0,
            grid: true,
            style: "open".into(),
            pitch: 42.0,
            half: false,
            cols: 0.0,
            rows: 0.0,
            align_x: "center".into(),
            align_y: "center".into(),
            fill: true,
            magnet_d: 6.5,
            magnet_h: 2.4,
            screws: false,
            under: false,
            paint: Colors::default(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Item {
    pub id: String,
    pub name: String,
    /// Body size before turning.
    pub w: f64,
    pub d: f64,
    /// Highest point, tools included.
    pub top: f64,
    /// Left, front, right and back limits, tools included, from the centre.
    pub reach: [f64; 4],
    pub grid: bool,
    pub half: bool,
    /// A bin, whose size can change to suit its neighbours.
    #[serde(default)]
    pub soft: bool,
    pub pitch: f64,
    pub clearance: f64,
    /// How far the body reaches past its cells, before turning.
    #[serde(default)]
    pub over: Rect,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub turn: u8,
}

/// Left, front, right, back.
pub type Rect = [f64; 4];

pub(crate) fn hits(a: Rect, b: Rect) -> bool {
    a[0] < b[2] - 0.01 && b[0] < a[2] - 0.01 && a[1] < b[3] - 0.01 && b[1] < a[3] - 0.01
}
pub(crate) fn within(a: Rect, b: Rect) -> bool {
    a[0] >= b[0] - 0.01 && a[1] >= b[1] - 0.01 && a[2] <= b[2] + 0.01 && a[3] <= b[3] + 0.01
}

impl Item {
    /// The same, as it stands in the drawer.
    pub(crate) fn over_here(&self) -> Rect {
        [0, 1, 2, 3].map(|k| {
            if self.grid {
                self.over[(k + 4 - self.turn as usize % 4) % 4]
            } else {
                0.0
            }
        })
    }
    pub(crate) fn size(&self) -> (f64, f64) {
        if self.turn.is_multiple_of(2) {
            (self.w, self.d)
        } else {
            (self.d, self.w)
        }
    }
    pub fn body(&self) -> Rect {
        let (w, d) = self.size();
        [self.x, self.y, self.x + w, self.y + d]
    }
    /// Body and tools together.
    pub fn claim(&self) -> Rect {
        let [l, f, r, b] = self.reach;
        let [l, f, r, b] = match self.turn % 4 {
            0 => [l, f, r, b],
            1 => [-b, l, -f, r],
            2 => [-r, -b, -l, -f],
            _ => [f, -r, b, -l],
        };
        let (w, d) = self.size();
        let (cx, cy) = (self.x + w / 2.0, self.y + d / 2.0);
        let o = self.body();
        [o[0].min(cx + l), o[1].min(cy + f), o[2].max(cx + r), o[3].max(cy + b)]
    }
    /// Foot widths in cells, left to right and front to back, after turning.
    pub(crate) fn feet(&self) -> (Vec<f64>, Vec<f64>) {
        let n = |v: f64| ((v + self.clearance) / self.pitch * 2.0).round() / 2.0;
        let list = |v: f64| cells(n(v), self.half).into_iter().map(|c| c.1).collect::<Vec<f64>>();
        let o = self.over;
        let (x, y) = (list(self.w - o[0] - o[2]), list(self.d - o[1] - o[3]));
        let rev = |mut v: Vec<f64>| {
            v.reverse();
            v
        };
        match self.turn % 4 {
            0 => (x, y),
            1 => (rev(y), x),
            2 => (rev(x), rev(y)),
            _ => (y, rev(x)),
        }
    }
    pub(crate) fn at(&self, x: f64, y: f64, turn: u8) -> Item {
        Item {
            x,
            y,
            turn,
            ..self.clone()
        }
    }
}

/// Where a run of feet may start so that no foot crosses a plate ridge.
pub(crate) fn seats(plate: &[f64], feet: &[f64]) -> Vec<f64> {
    let mut lines = vec![0.0];
    for w in plate {
        lines.push(lines[lines.len() - 1] + w);
    }
    let (all, need): (f64, f64) = (plate.iter().sum(), feet.iter().sum());
    let mut out = vec![];
    let mut at = 0.0;
    while at + need <= all + EPS {
        let mut a = at;
        let ok = feet.iter().all(|f| {
            let b = a + f;
            let cross = lines.iter().any(|l| *l > a + EPS && *l < b - EPS);
            a = b;
            !cross
        });
        if ok {
            out.push(at);
        }
        at += 0.5;
    }
    out
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub turn: u8,
    /// Nothing is in the way.
    pub free: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Trouble {
    pub id: String,
    pub level: &'static str,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct NewBin {
    /// Cells for a bin on the plate, or mm for an edge tray.
    pub w: f64,
    pub d: f64,
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub turn: u8,
}

/// One plate piece to print, and every place it goes.
#[derive(Clone, Debug, Serialize)]
pub struct Piece {
    pub parts: Vec<Part>,
    pub size: [f64; 3],
    pub at: Vec<Place>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Plan {
    pub cols: Vec<f64>,
    pub rows: Vec<f64>,
    /// Front left corner of the first cell.
    pub origin: P2,
    pub plate: Option<Rect>,
    /// Height of the plate's floor, which every bin on it stands on.
    pub floor: f64,
    /// Share of the drawer floor covered by organizers.
    pub used: f64,
    pub troubles: Vec<Trouble>,
    pub notes: Vec<Note>,
    /// Open strips at the edges, wide enough for a tray.
    pub strips: Vec<Rect>,
    /// Plate cells with nothing on them.
    pub empty: usize,
}

/// Cells along one side, where they start, and the plate's two ends.
pub(crate) struct Side {
    pub(crate) cells: Vec<f64>,
    pub(crate) start: f64,
    pub(crate) ends: (f64, f64),
}

impl Drawer {
    pub(crate) fn check(&self) -> Result<(), String> {
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && v >= lo && v <= hi;
        if !ok(self.width, 50.0, 3000.0) || !ok(self.depth, 50.0, 3000.0) {
            return Err("A drawer must be 50 to 3000 mm (2 to 118 in) wide and deep.".into());
        }
        if !ok(self.height, 10.0, 1000.0) || !ok(self.gap, 0.0, 10.0) || !ok(self.above, 0.0, 200.0) || !ok(self.corner, 0.0, 100.0) {
            return Err("Check the drawer's height, gaps and corner radius.".into());
        }
        if !ok(self.pitch, 30.0, 100.0) || !ok(self.magnet_d, 2.0, 10.0) || !ok(self.magnet_h, 0.5, 4.0) {
            return Err("Check the grid size and magnet size.".into());
        }
        Ok(())
    }

    fn side(&self, size: f64, want: f64, align: &str) -> Side {
        let room = size - 2.0 * self.gap;
        let step = if self.half { 0.5 } else { 1.0 };
        let most = ((room / self.pitch + 1e-9) / step).floor() * step;
        let n = if want > 0.0 {
            ((want / step).round() * step).clamp(step.min(most), most)
        } else {
            most
        };
        let free = room - n * self.pitch;
        let start = self.gap
            + match align {
                "left" | "front" => 0.0,
                "right" | "back" => free,
                _ => free / 2.0,
            };
        let end = start + n * self.pitch;
        // Only a leftover edge is filled. Space the user set aside stays open.
        let ends = if self.fill && n >= most - EPS {
            (self.gap, size - self.gap)
        } else {
            (start, end)
        };
        Side {
            cells: cells(n, false).into_iter().map(|c| c.1).collect(),
            start,
            ends,
        }
    }

    pub(crate) fn sides(&self) -> (Side, Side) {
        (
            self.side(self.width, self.cols, &self.align_x),
            self.side(self.depth, self.rows, &self.align_y),
        )
    }

    pub(crate) fn has_plate(&self, x: &Side, y: &Side) -> bool {
        self.grid && !x.cells.is_empty() && !y.cells.is_empty()
    }

    pub fn floor(&self) -> f64 {
        let f: f64 = match self.style.as_str() {
            "floor" => 1.0,
            "magnets" => self.magnet_h + 0.8,
            _ => return 0.0,
        };
        if self.under {
            f.max(self.magnet_h + SKIN)
        } else if self.screws {
            f.max(2.4)
        } else {
            f
        }
    }

    pub(crate) fn inside(&self) -> Rect {
        [0.0, 0.0, self.width, self.depth]
    }

    pub fn plan(&self, items: &[Item]) -> Result<Plan, String> {
        self.check()?;
        let (x, y) = self.sides();
        let has = self.has_plate(&x, &y);
        let plate = has.then_some([x.ends.0, y.ends.0, x.ends.1, y.ends.1]);
        let (mut troubles, mut notes) = (vec![], vec![]);
        if self.grid && !has {
            notes.push(warn("The drawer is too small for one grid cell, so there is no baseplate."));
        }
        let mut bad = |i: &Item, level: &'static str, text: String| {
            troubles.push(Trouble {
                id: i.id.clone(),
                level,
                text,
            })
        };
        // Both get the same words, so a list of problems can show a pair once.
        for (k, a) in items.iter().enumerate() {
            for b in &items[k + 1..] {
                let (n, m) = (&a.name, &b.name);
                let text = if hits(a.body(), b.body()) {
                    format!("{n} overlaps {m}")
                } else if hits(a.claim(), b.body()) {
                    format!("Tools in {n} stick out over {m}")
                } else if hits(b.claim(), a.body()) {
                    format!("Tools in {m} stick out over {n}")
                } else if hits(a.claim(), b.claim()) {
                    format!("Tools in {n} and {m} may touch")
                } else {
                    continue;
                };
                bad(a, "warn", text.clone());
                bad(b, "warn", text);
            }
        }
        for i in items {
            let (body, claim) = (i.body(), i.claim());
            let out = !within(body, self.inside());
            if out {
                bad(i, "warn", format!("{} is outside the drawer", i.name));
            }
            if !out && !within(claim, self.inside()) {
                bad(i, "warn", format!("Tools in {} stick out past the drawer wall", i.name));
            }
            // A drawer with round corners can't take a square bin right in one.
            let (r, big) = (3.75, self.corner);
            let far = |v: f64, c: f64| (c - v).max(0.0);
            let (ax, ay) = (far(body[0] + r, big), far(body[1] + r, big));
            let (bx, by) = (far(self.width - body[2] + r, big), far(self.depth - body[3] + r, big));
            if !out && ax.max(bx).hypot(ay.max(by)) + r > big + 0.01 && big > r && ax.max(bx) > 0.0 && ay.max(by) > 0.0 {
                bad(i, "warn", format!("{} runs into the drawer's round corner", i.name));
            }
            let mut stand = 0.0;
            if let Some(p) = plate {
                if !i.grid {
                    if hits(body, p) {
                        bad(i, "warn", format!("{} has a flat bottom, so it won't sit on the baseplate", i.name));
                    }
                } else if (i.pitch - self.pitch).abs() > 0.01 {
                    bad(i, "warn", format!("{} is made for a {} grid", i.name, both(i.pitch)));
                } else {
                    stand = self.floor();
                    // Below this the rounded corners of the feet bite.
                    if i.clearance < 0.2 {
                        bad(
                            i,
                            "warn",
                            format!(
                                "The feet of {} are too tight for the baseplate. Set its gap between bins to 0.5 mm",
                                i.name
                            ),
                        );
                    }
                    if !self.seated(i, &x, &y) {
                        bad(i, "warn", format!("The feet of {} don't line up with the baseplate", i.name));
                    }
                }
            }
            let spare = self.height - self.above - stand - i.top;
            if spare < -0.01 {
                bad(i, "warn", format!("{} is {} too tall for the drawer", i.name, both(-spare)));
            }
        }
        let strips = self.strips(plate);
        let empty = if has {
            self.cell_rects(&x, &y)
                .into_iter()
                .flatten()
                .filter(|c| !items.iter().any(|i| hits(*c, i.body())))
                .count()
        } else {
            0
        };
        let area: f64 = items.iter().map(|i| i.w * i.d).sum();
        Ok(Plan {
            origin: [x.start, y.start],
            plate,
            floor: if has { self.floor() } else { 0.0 },
            used: area / (self.width * self.depth),
            cols: if has { x.cells } else { vec![] },
            rows: if has { y.cells } else { vec![] },
            troubles,
            notes,
            strips,
            empty,
        })
    }

    pub(crate) fn seated(&self, i: &Item, x: &Side, y: &Side) -> bool {
        let (fx, fy) = i.feet();
        let on = |side: &Side, feet: &[f64], v: f64| {
            let at = (v - i.clearance / 2.0 - side.start) / self.pitch;
            seats(&side.cells, feet).iter().any(|s| (s - at).abs() * self.pitch < 0.02)
        };
        let o = i.over_here();
        on(x, &fx, i.x + o[0]) && on(y, &fy, i.y + o[1])
    }

    /// Open space between the plate and the walls.
    fn strips(&self, plate: Option<Rect>) -> Vec<Rect> {
        let Some(p) = plate else { return vec![] };
        let g = self.gap;
        let (r, b) = (self.width - g, self.depth - g);
        [[g, g, p[0], b], [p[2], g, r, b], [p[0], g, p[2], p[1]], [p[0], p[3], p[2], b]]
            .into_iter()
            .filter(|s| (s[2] - s[0]).min(s[3] - s[1]) >= 15.5)
            .collect()
    }

    /// Outline of every cell, by row from the front.
    fn cell_rects(&self, x: &Side, y: &Side) -> Vec<Vec<Rect>> {
        let run = |s: &Side| {
            let mut at = s.start;
            s.cells
                .iter()
                .map(|w| {
                    let a = at;
                    at += w * self.pitch;
                    (a, at)
                })
                .collect::<Vec<_>>()
        };
        let (xs, ys) = (run(x), run(y));
        ys.iter().map(|b| xs.iter().map(|a| [a.0, b.0, a.1, b.1]).collect()).collect()
    }

    /// The nearest place an organizer can really go.
    pub fn snap(&self, items: &[Item], i: &Item) -> Result<Spot, String> {
        self.check()?;
        let others: Vec<&Item> = items.iter().filter(|o| o.id != i.id).collect();
        let (w, d) = i.size();
        let (sx, sy) = self.sides();
        let on_plate = self.has_plate(&sx, &sy) && i.grid && (i.pitch - self.pitch).abs() < 0.01;
        let (mut x, mut y) = (i.x, i.y);
        if on_plate {
            let (fx, fy) = i.feet();
            let near = |side: &Side, feet: &[f64], v: f64| {
                seats(&side.cells, feet)
                    .iter()
                    .map(|s| side.start + s * self.pitch + i.clearance / 2.0)
                    .min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()))
            };
            let o = i.over_here();
            let (Some(a), Some(b)) = (near(&sx, &fx, x + o[0]), near(&sy, &fy, y + o[1])) else {
                return Ok(Spot {
                    x,
                    y,
                    turn: i.turn,
                    free: false,
                });
            };
            (x, y) = (a - o[0], b - o[1]);
        } else {
            let plate = self.has_plate(&sx, &sy).then_some([sx.ends.0, sy.ends.0, sx.ends.1, sy.ends.1]);
            let pull = |v: f64, size: f64, wall: f64, edges: Vec<(f64, f64)>| {
                let mut at = vec![self.gap, wall - self.gap - size];
                for (a, b) in edges {
                    at.extend([a, b - size, b + 0.5, a - size - 0.5]);
                }
                let near = at.into_iter().min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs())).unwrap();
                let v = if (near - v).abs() < 5.0 { near } else { v.round() };
                v.min(wall - self.gap - size).max(self.gap)
            };
            let near: Vec<Rect> = others.iter().map(|o| o.body()).chain(plate).collect();
            x = pull(x, w, self.width, near.iter().map(|r| (r[0], r[2])).collect());
            y = pull(y, d, self.depth, near.iter().map(|r| (r[1], r[3])).collect());
        }
        let placed = i.at(x, y, i.turn);
        Ok(Spot {
            x,
            y,
            turn: i.turn,
            free: self.free(&others, &placed, false),
        })
    }

    /// Whether a placed organizer has its space to itself. `tools` also keeps
    /// tool ends clear of the neighbours.
    pub(crate) fn free(&self, others: &[&Item], i: &Item, tools: bool) -> bool {
        let (sx, sy) = self.sides();
        let mine = if tools { i.claim() } else { i.body() };
        let theirs = |o: &Item| if tools { o.claim() } else { o.body() };
        let plate = [sx.ends.0, sy.ends.0, sx.ends.1, sy.ends.1];
        let level = i.grid || !self.has_plate(&sx, &sy) || !hits(i.body(), plate);
        level && within(mine, self.inside()) && !others.iter().any(|o| hits(mine, theirs(o)))
    }

    /// First open place, back left first, turned only if it has to be.
    pub fn spot(&self, items: &[Item], i: &Item) -> Result<Option<Spot>, String> {
        self.check()?;
        let others: Vec<&Item> = items.iter().collect();
        let (sx, sy) = self.sides();
        let on_plate = self.has_plate(&sx, &sy) && i.grid;
        for tools in [true, false] {
            for turn in [i.turn, i.turn + 1] {
                let t = i.at(0.0, 0.0, turn % 4);
                let (w, d) = t.size();
                let (xs, ys): (Vec<f64>, Vec<f64>) = if on_plate {
                    let (fx, fy) = t.feet();
                    let run = |side: &Side, f: &[f64]| {
                        seats(&side.cells, f)
                            .iter()
                            .map(|s| side.start + s * self.pitch + i.clearance / 2.0)
                            .collect()
                    };
                    (run(&sx, &fx), run(&sy, &fy))
                } else {
                    // Against a wall, a neighbour or the plate, on either side.
                    let mut e = (vec![self.gap, self.width - self.gap - w], vec![self.gap, self.depth - self.gap - d]);
                    let c = t.claim();
                    let plate = self.has_plate(&sx, &sy).then_some([sx.ends.0, sy.ends.0, sx.ends.1, sy.ends.1]);
                    e.0.extend([-c[0], self.width - c[2]]);
                    e.1.extend([-c[1], self.depth - c[3]]);
                    for r in others.iter().map(|o| if tools { o.claim() } else { o.body() }).chain(plate) {
                        let c = if tools { c } else { t.body() };
                        e.0.extend([r[2] + 0.5 - c[0], r[0] - 0.5 - c[2]]);
                        e.1.extend([r[3] + 0.5 - c[1], r[1] - 0.5 - c[3]]);
                    }
                    // Keep the wall gap whenever there is room for it.
                    let (g, right, back) = (self.gap - 0.01, self.width - self.gap + 0.01, self.depth - self.gap + 0.01);
                    if g + w <= right {
                        e.0.retain(|x| *x >= g && x + w <= right);
                    }
                    if g + d <= back {
                        e.1.retain(|y| *y >= g && y + d <= back);
                    }
                    e.0.sort_by(f64::total_cmp);
                    e.1.sort_by(f64::total_cmp);
                    e
                };
                for y in ys.iter().rev() {
                    for x in &xs {
                        if self.free(&others, &i.at(*x, *y, turn % 4), tools) {
                            return Ok(Some(Spot {
                                x: *x,
                                y: *y,
                                turn: turn % 4,
                                free: true,
                            }));
                        }
                    }
                }
            }
        }
        Ok(None)
    }

    /// Bins that cover every open cell, each up to the wanted number of cells.
    pub fn fill_bins(&self, items: &[Item], want: P2, clearance: f64) -> Result<Vec<NewBin>, String> {
        self.check()?;
        let (x, y) = self.sides();
        if !self.has_plate(&x, &y) {
            return Ok(vec![]);
        }
        let rects = self.cell_rects(&x, &y);
        let mut free: Vec<Vec<bool>> = rects
            .iter()
            .map(|r| r.iter().map(|c| !items.iter().any(|i| hits(*c, i.claim()))).collect())
            .collect();
        let (mx, my) = (want[0].round().clamp(1.0, 12.0) as usize, want[1].round().clamp(1.0, 12.0) as usize);
        let mut out = vec![];
        for j in (0..y.cells.len()).rev() {
            for i in 0..x.cells.len() {
                if !free[j][i] {
                    continue;
                }
                let (mut best, mut wide) = ((0, 0), mx);
                for h in 1..=my.min(j + 1) {
                    let run = (i..x.cells.len().min(i + wide)).take_while(|k| free[j + 1 - h][*k]).count();
                    if run == 0 {
                        break;
                    }
                    wide = run;
                    if wide * h > best.0 * best.1 {
                        best = (wide, h);
                    }
                }
                let j0 = j + 1 - best.1;
                for row in &mut free[j0..=j] {
                    row[i..i + best.0].fill(false);
                }
                let c = rects[j0][i];
                out.push(NewBin {
                    w: x.cells[i..i + best.0].iter().sum(),
                    d: y.cells[j0..=j].iter().sum(),
                    x: c[0] + clearance / 2.0,
                    y: c[1] + clearance / 2.0,
                });
            }
        }
        Ok(out)
    }

    /// Flat trays that fill the open edges, no longer than `longest`.
    pub fn trays(&self, items: &[Item], longest: f64) -> Result<Vec<NewBin>, String> {
        let plan = self.plan(items)?;
        let mut out = vec![];
        for s in plan.strips {
            let (w, d) = (s[2] - s[0], s[3] - s[1]);
            let (long, n) = (w.max(d), (w.max(d) / longest.max(40.0)).ceil().max(1.0));
            let each = long / n;
            for k in 0..n as usize {
                let a = k as f64 * each;
                // Half a millimetre between a tray and whatever is beside it.
                let r = if w > d {
                    [s[0] + a + 0.25, s[1], s[0] + a + each - 0.25, s[3]]
                } else {
                    [s[0], s[1] + a + 0.25, s[2], s[1] + a + each - 0.25]
                };
                let near = |a: f64, b: f64| if (a - b).abs() < 0.01 { 0.5 } else { 0.0 };
                let p = plan.plate.unwrap_or_default();
                let r = [
                    r[0] + near(r[0], p[2]),
                    r[1] + near(r[1], p[3]),
                    r[2] - near(r[2], p[0]),
                    r[3] - near(r[3], p[1]),
                ];
                if (r[2] - r[0]).min(r[3] - r[1]) >= 15.0 && !items.iter().any(|i| hits(r, i.claim())) {
                    out.push(NewBin {
                        w: r[2] - r[0],
                        d: r[3] - r[1],
                        x: r[0],
                        y: r[1],
                    });
                }
            }
        }
        Ok(out)
    }

    /// The baseplate, cut along cell lines into pieces the printer can make.
    pub fn plates(&self, bed: P2) -> Result<(Vec<Piece>, Vec<Note>), String> {
        self.check()?;
        let (x, y) = self.sides();
        let mut notes = vec![];
        if !self.has_plate(&x, &y) {
            return Ok((vec![], notes));
        }
        let parts = |s: &Side, most: f64| {
            let (lo, hi) = (s.start - s.ends.0, s.ends.1 - s.start - s.cells.iter().sum::<f64>() * self.pitch);
            cut_up(&s.cells.iter().map(|c| c * self.pitch).collect::<Vec<_>>(), lo, hi, most)
        };
        // The bed can be used either way round.
        let (gx, gy) = [(bed[0], bed[1]), (bed[1], bed[0])]
            .map(|b| (parts(&x, b.0), parts(&y, b.1)))
            .into_iter()
            .min_by_key(|(a, b)| a.len() * b.len())
            .unwrap();
        if self.corner > 4.0 {
            let m = (x.start - x.ends.0).min(y.start - y.ends.0);
            if self.corner > round_max(m) + 0.01 {
                notes.push(warn(
                    "The drawer's round corners reach into the corner cells. Use fewer rows or columns, or check that the plate goes in.",
                ));
            }
        }
        let mut pieces: Vec<(Tile, Piece)> = vec![];
        for (kx, &(i0, i1)) in gx.iter().enumerate() {
            for (ky, &(j0, j1)) in gy.iter().enumerate() {
                let ((x0, x1, ax, bx), (y0, y1, ay, by)) = (span(&x, i0, i1, self.pitch), span(&y, j0, j1, self.pitch));
                let (l, r, f, b) = (kx == 0, kx + 1 == gx.len(), ky == 0, ky + 1 == gy.len());
                let trim = |edge: bool| if edge { 0.0 } else { JOINT };
                let tile = Tile {
                    cols: x.cells[i0..i1].to_vec(),
                    rows: y.cells[j0..j1].to_vec(),
                    pad: [ax - trim(l), ay - trim(f), bx - trim(r), by - trim(b)],
                    round: [l && f, r && f, r && b, l && b],
                };
                let (cx0, cy0, cx1, cy1) = (x0 + trim(l), y0 + trim(f), x1 - trim(r), y1 - trim(b));
                let back = tile.turned();
                let at = |turn| Place { x: cx0, y: cy0, turn };
                if let Some((_, p)) = pieces.iter_mut().find(|(t, _)| t.same(&tile)) {
                    p.at.push(at(0));
                } else if let Some((_, p)) = pieces.iter_mut().find(|(t, _)| t.same(&back)) {
                    p.at.push(at(2));
                } else {
                    let node = self.tile(&tile, cx1 - cx0, cy1 - cy0);
                    pieces.push((
                        tile,
                        Piece {
                            parts: vec![Part {
                                name: "Baseplate".into(),
                                role: "print",
                                count: 1,
                                copies: vec![],
                                node,
                                zone: "body",
                                color: None,
                                bed: None,
                                motion: None,
                            }],
                            size: [cx1 - cx0, cy1 - cy0, self.floor() + RIDGE],
                            at: vec![at(0)],
                        },
                    ));
                }
            }
        }
        if gx.len() * gy.len() > 1 {
            notes.push(info(if self.fill && self.cols == 0.0 && self.rows == 0.0 {
                "Plate pieces sit edge to edge, and the drawer walls hold them together."
            } else {
                "Plate pieces sit edge to edge. Tape or screw them down, because the drawer walls don't hold them."
            }));
        }
        Ok((pieces.into_iter().map(|p| p.1).collect(), notes))
    }

    /// One plate piece, centred, printed as it sits.
    fn tile(&self, t: &Tile, w: f64, d: f64) -> Node {
        let (p, f) = (self.pitch, self.floor());
        let radius = |on: bool, mx: f64, my: f64| {
            let want = if self.fill { self.corner.max(1.0) } else { 4.0 };
            if on {
                want.min(round_max(mx.min(my))).min(w / 2.0 - 1.0).min(d / 2.0 - 1.0)
            } else {
                0.0
            }
        };
        let [l, fr, r, b] = t.pad;
        let c = t.round;
        let outline = corners(
            w,
            d,
            [radius(c[0], l, fr), radius(c[1], r, fr), radius(c[2], r, b), radius(c[3], l, b)],
        );
        let body = prism(Axis::Z, 0.0, f + RIDGE, outline);
        let run = |cells: &[f64], from: f64| {
            let mut at = from;
            cells
                .iter()
                .map(|c| {
                    let mid = at + c * p / 2.0;
                    at += c * p;
                    (mid, *c)
                })
                .collect::<Vec<_>>()
        };
        let (xs, ys) = (run(&t.cols, -w / 2.0 + l), run(&t.rows, -d / 2.0 + fr));
        type Group = (P2, Vec<[f64; 3]>);
        let (mut tools, mut groups): (Vec<Node>, Vec<Group>) = (vec![], vec![]);
        for &(x, a) in &xs {
            for &(y, b) in &ys {
                match groups.iter_mut().find(|g| g.0 == [a, b]) {
                    Some(g) => g.1.push([x, y, 0.0]),
                    None => groups.push(([a, b], vec![[x, y, 0.0]])),
                }
            }
        }
        for ([a, b], at) in groups {
            let (cw, cd) = (a * p, b * p);
            let low = if f > 0.0 { f } else { -1.0 };
            let mut secs = vec![sec(cw - 5.7, cd - 5.7, 1.15, low)];
            if f == 0.0 {
                secs.push(sec(cw - 5.7, cd - 5.7, 1.15, 0.0));
            }
            secs.extend([
                sec(cw - 4.3, cd - 4.3, 1.85, f + 0.7),
                sec(cw - 4.3, cd - 4.3, 1.85, f + 2.5),
                // Just short of the full width, so neighbours never touch.
                sec(cw - 0.2, cd - 0.2, 3.9, f + 4.55),
            ]);
            let socket = Node::Stack { x: 0.0, y: 0.0, secs };
            tools.push(Node::At {
                item: Box::new(socket),
                at,
            });
        }
        let whole: Vec<P2> = xs
            .iter()
            .filter(|x| x.1 == 1.0)
            .flat_map(|x| ys.iter().filter(|y| y.1 == 1.0).map(|y| [x.0, y.0]))
            .collect();
        let screw: Vec<P2> = if (self.screws || self.under) && f > 0.0 {
            let far = |i: usize| {
                (
                    whole.iter().map(|c| c[i]).fold(f64::MAX, f64::min),
                    whole.iter().map(|c| c[i]).fold(f64::MIN, f64::max),
                )
            };
            let (x, y) = (far(0), far(1));
            whole
                .iter()
                .copied()
                .filter(|c| (c[0] == x.0 || c[0] == x.1) && (c[1] == y.0 || c[1] == y.1))
                .collect()
        } else {
            vec![]
        };
        let lift = |v: &[P2]| v.iter().map(|c| [c[0], c[1], 0.0]).collect::<Vec<_>>();
        if self.under && !screw.is_empty() {
            tools.push(Node::At {
                item: Box::new(cyl(0.0, 0.0, -1.0, self.magnet_d / 2.0, self.magnet_h + 1.0)),
                at: lift(&screw),
            });
        } else if !screw.is_empty() {
            // Flat-head M3 or a small wood screw, head flush with the floor.
            let hole = Node::Fuse {
                items: vec![cyl(0.0, 0.0, -1.0, 1.75, f + 1.5), cone(1.75, 3.55, f - 1.8, 1.801)],
            };
            tools.push(Node::At {
                item: Box::new(hole),
                at: lift(&screw),
            });
        }
        if self.style == "magnets" && !whole.is_empty() {
            let o = p / 2.0 - 8.0;
            let at: Vec<P2> = whole
                .iter()
                .flat_map(|c| [(-o, -o), (o, -o), (-o, o), (o, o)].map(|q| [c[0] + q.0, c[1] + q.1]))
                .collect();
            let hole = cyl(0.0, 0.0, f - self.magnet_h, self.magnet_d / 2.0, self.magnet_h + 0.5);
            tools.push(Node::At {
                item: Box::new(hole),
                at: lift(&at),
            });
            // The middle of the floor holds nothing, so leave it out.
            let open: Vec<P2> = whole.iter().copied().filter(|c| !screw.contains(c)).collect();
            let r = o * std::f64::consts::SQRT_2 - self.magnet_d / 2.0 - 2.4;
            if !open.is_empty() && r > 4.0 {
                tools.push(Node::At {
                    item: Box::new(cyl(0.0, 0.0, -1.0, r, f + 1.5)),
                    at: lift(&open),
                });
            }
        }
        // Wide edges are hollow, with a rib at every cell.
        let low = if f > 0.0 { 1.0 } else { -1.0 };
        let mut hollow = |x0: f64, y0: f64, x1: f64, y1: f64| {
            let (a, b) = (x1 - x0, y1 - y0);
            tools.push(slab((x0 + x1) / 2.0, (y0 + y1) / 2.0, a, b, 1.0, low, f + RIDGE + 1.0 - low));
        };
        for &(y, n) in &ys {
            let h = n * p / 2.0 - 1.6;
            if l > 8.0 {
                hollow(-w / 2.0 + 1.6, y - h, -w / 2.0 + l - 1.0, y + h);
            }
            if r > 8.0 {
                hollow(w / 2.0 - r + 1.0, y - h, w / 2.0 - 1.6, y + h);
            }
        }
        for &(x, n) in &xs {
            let h = n * p / 2.0 - 1.6;
            if fr > 8.0 {
                hollow(x - h, -d / 2.0 + 1.6, x + h, -d / 2.0 + fr - 1.0);
            }
            if b > 8.0 {
                hollow(x - h, d / 2.0 - b + 1.0, x + h, d / 2.0 - 1.6);
            }
        }
        cut(body, tools)
    }
}

fn cone(r1: f64, r2: f64, z: f64, h: f64) -> Node {
    Node::Cone {
        x: 0.0,
        y: 0.0,
        z,
        r1,
        r2,
        h,
    }
}

/// Largest outside radius that stays clear of the corner cell.
fn round_max(margin: f64) -> f64 {
    4.0 + 3.41 * margin.max(0.0)
}

#[derive(Clone)]
struct Tile {
    cols: Vec<f64>,
    rows: Vec<f64>,
    /// Plate beyond the cells: left, front, right, back.
    pad: Rect,
    /// Drawer corners: front left, front right, back right, back left.
    round: [bool; 4],
}

impl Tile {
    fn turned(&self) -> Tile {
        let (mut t, p, r) = (self.clone(), self.pad, self.round);
        t.cols.reverse();
        t.rows.reverse();
        t.pad = [p[2], p[3], p[0], p[1]];
        t.round = [r[2], r[3], r[0], r[1]];
        t
    }
    fn same(&self, o: &Tile) -> bool {
        self.cols == o.cols && self.rows == o.rows && self.round == o.round && self.pad.iter().zip(o.pad).all(|(a, b)| (a - b).abs() < 1e-6)
    }
}

/// Ends of a run of cells, and the plate beyond them on each side.
fn span(s: &Side, a: usize, b: usize, pitch: f64) -> (f64, f64, f64, f64) {
    let at = |n: usize| s.start + s.cells[..n].iter().sum::<f64>() * pitch;
    let lo = if a == 0 { s.ends.0 } else { at(a) };
    let hi = if b == s.cells.len() { s.ends.1 } else { at(b) };
    (lo, hi, at(a) - lo, hi - at(b))
}

/// Splits cells into the fewest runs that fit, as even as possible.
fn cut_up(cells: &[f64], lo: f64, hi: f64, most: f64) -> Vec<(usize, usize)> {
    let n = cells.len();
    let long = |a: usize, b: usize| cells[a..b].iter().sum::<f64>() + if a == 0 { lo } else { 0.0 } + if b == n { hi } else { 0.0 };
    let go = |most: f64| {
        let (mut out, mut a) = (vec![], 0);
        while a < n {
            let mut b = a + 1;
            while b < n && long(a, b + 1) <= most + EPS {
                b += 1;
            }
            out.push((a, b));
            a = b;
        }
        out
    };
    let best = go(most);
    // A split that reads the same both ways gives matching pieces, so fewer
    // different files to print.
    if (lo - hi).abs() < EPS && cells.first() == cells.last() {
        let k = best.len();
        let (each, mut left) = (n / k, n % k);
        if left % 2 == 0 || k % 2 == 1 {
            let mut count = vec![each; k];
            if left % 2 == 1 {
                count[k / 2] += 1;
                left -= 1;
            }
            for i in 0..left / 2 {
                count[i] += 1;
                count[k - 1 - i] += 1;
            }
            let mut a = 0;
            let even: Vec<(usize, usize)> = count
                .iter()
                .map(|c| {
                    a += c;
                    (a - c, a)
                })
                .collect();
            if even.iter().all(|r| long(r.0, r.1) <= most + EPS) {
                return even;
            }
        }
    }
    let mut sizes: Vec<f64> = (0..n)
        .flat_map(|a| (a + 1..=n).map(move |b| (a, b)))
        .map(|(a, b)| long(a, b))
        .filter(|s| *s <= most + EPS)
        .collect();
    sizes.sort_by(f64::total_cmp);
    sizes
        .into_iter()
        .map(go)
        .find(|g| g.len() == best.len() && g.iter().all(|r| long(r.0, r.1) <= most + EPS))
        .unwrap_or(best)
}

/// Rectangle about the origin with its own radius at each corner, starting at
/// the front left and going round to the back left.
fn corners(w: f64, d: f64, r: [f64; 4]) -> Loop {
    let (x, y, k) = (w / 2.0, d / 2.0, 1.0 - std::f64::consts::FRAC_1_SQRT_2);
    let r = r.map(|r| if r < 0.05 { 0.0 } else { r });
    let mut segs = vec![Seg::Line([x - r[1], -y])];
    let mut turn = |r: f64, m: P2, e: P2, next: P2| {
        if r > 0.0 {
            segs.push(Seg::Arc(m, e));
        }
        segs.push(Seg::Line(next));
    };
    turn(r[1], [x - r[1] * k, -y + r[1] * k], [x, -y + r[1]], [x, y - r[2]]);
    turn(r[2], [x - r[2] * k, y - r[2] * k], [x - r[2], y], [-x + r[3], y]);
    turn(r[3], [-x + r[3] * k, y - r[3] * k], [-x, y - r[3]], [-x, -y + r[0]]);
    if r[0] > 0.0 {
        segs.push(Seg::Arc([-x + r[0] * k, -y + r[0] * k], [-x + r[0], -y]));
    }
    Loop {
        start: [-x + r[0], -y],
        segs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, nx: f64, ny: f64) -> Item {
        let (w, d) = (nx * 42.0 - 0.5, ny * 42.0 - 0.5);
        Item {
            id: id.into(),
            name: id.into(),
            w,
            d,
            top: 46.4,
            reach: [-w / 2.0, -d / 2.0, w / 2.0, d / 2.0],
            grid: true,
            half: false,
            soft: true,
            over: [0.0; 4],
            pitch: 42.0,
            clearance: 0.5,
            x: 0.0,
            y: 0.0,
            turn: 0,
        }
    }

    #[test]
    fn counts_cells_and_margins() {
        let d = Drawer::default();
        let p = d.plan(&[]).unwrap();
        assert_eq!((p.cols.len(), p.rows.len()), (13, 9));
        assert!((p.origin[0] - 12.0).abs() < 1e-9 && (p.origin[1] - 11.0).abs() < 1e-9);
        assert_eq!(p.plate, Some([0.5, 0.5, 569.5, 399.5]));
        // Half a cell more, because 23 mm is left over.
        let h = Drawer { half: true, ..d }.plan(&[]).unwrap();
        assert_eq!((h.cols.len(), h.cols[13]), (14, 0.5));
    }

    #[test]
    fn pieces_fit_the_bed_and_cover_the_plate() {
        for (w, dp, bed) in [
            (570.0, 400.0, [256.0, 256.0]),
            (1200.0, 555.0, [180.0, 220.0]),
            (100.0, 90.0, [256.0, 256.0]),
            (296.0, 522.0, [220.0, 220.0]),
        ] {
            for half in [false, true] {
                let d = Drawer {
                    width: w,
                    depth: dp,
                    half,
                    ..Drawer::default()
                };
                let (pieces, _) = d.plates(bed).unwrap();
                let mut area = 0.0;
                for p in &pieces {
                    let (a, b) = (p.size[0].max(p.size[1]), p.size[0].min(p.size[1]));
                    assert!(a <= bed[0].max(bed[1]) && b <= bed[0].min(bed[1]), "{a} {b}");
                    area += (p.size[0] + 0.1) * (p.size[1] + 0.1) * p.at.len() as f64;
                }
                assert!((area / ((w - 1.0) * (dp - 1.0)) - 1.0).abs() < 0.005, "{area}");
            }
        }
    }

    #[test]
    fn matching_corners_print_from_one_file() {
        // 14 x 8 cells centred: four corner pieces make two pairs.
        let d = Drawer {
            width: 600.0,
            depth: 350.0,
            ..Drawer::default()
        };
        let (pieces, _) = d.plates([256.0, 256.0]).unwrap();
        let total: usize = pieces.iter().map(|p| p.at.len()).sum();
        assert_eq!(total, 6);
        assert!(pieces.len() <= 3, "{}", pieces.len());
    }

    #[test]
    fn feet_never_cross_a_ridge() {
        assert_eq!(seats(&[1.0, 1.0, 1.0], &[1.0, 0.5]), vec![0.0, 1.0]);
        assert_eq!(seats(&[1.0, 1.0, 1.0], &[0.5, 1.0]), vec![0.5, 1.5]);
        assert_eq!(seats(&[1.0, 1.0], &[0.5, 0.5, 0.5]), vec![0.0, 0.5]);
        assert_eq!(seats(&[1.0, 0.5], &[1.0]), vec![0.0]);
    }

    #[test]
    fn finds_room_then_says_no() {
        let d = Drawer {
            width: 130.0,
            depth: 90.0,
            ..Drawer::default()
        };
        let mut items = vec![];
        for k in 0..3 {
            let mut i = item(&format!("b{k}"), 2.0, 1.0);
            let s = d.spot(&items, &i).unwrap();
            assert!(s.is_some(), "{k}");
            let s = s.unwrap();
            (i.x, i.y, i.turn) = (s.x, s.y, s.turn);
            items.push(i);
        }
        assert!(items.iter().any(|i| i.turn == 1));
        assert!(d.plan(&items).unwrap().troubles.is_empty());
        assert!(d.spot(&items, &item("no", 1.0, 1.0)).unwrap().is_none());
        assert_eq!(d.plan(&items).unwrap().empty, 0);
    }

    #[test]
    fn fills_every_cell_once() {
        let d = Drawer {
            half: true,
            ..Drawer::default()
        };
        let mut a = item("a", 5.0, 3.0);
        let s = d.spot(&[], &a).unwrap().unwrap();
        (a.x, a.y) = (s.x, s.y);
        let mut all = vec![a];
        for (k, b) in d.fill_bins(&all, [3.0, 2.0], 0.5).unwrap().into_iter().enumerate() {
            let mut i = item(&format!("f{k}"), b.w, b.d);
            (i.x, i.y) = (b.x, b.y);
            all.push(i);
        }
        let p = d.plan(&all).unwrap();
        assert!(p.troubles.is_empty(), "{:?}", p.troubles);
        assert_eq!(p.empty, 0);
    }

    #[test]
    fn trays_fill_the_open_edges() {
        let d = Drawer {
            fill: false,
            align_x: "left".into(),
            align_y: "front".into(),
            ..Drawer::default()
        };
        let t = d.trays(&[], 250.0).unwrap();
        assert!(t.len() >= 4);
        let p = d.plan(&[]).unwrap().plate.unwrap();
        for (k, a) in t.iter().enumerate() {
            let r = [a.x, a.y, a.x + a.w, a.y + a.d];
            assert!(within(r, [0.5, 0.5, 569.5, 399.5]) && !hits(r, p), "{r:?}");
            assert!(t[k + 1..].iter().all(|b| !hits(r, [b.x, b.y, b.x + b.w, b.y + b.d])));
        }
    }

    #[test]
    fn warns_about_height_overlap_and_flat_bottoms() {
        let d = Drawer {
            height: 48.0,
            ..Drawer::default()
        };
        let mut a = item("Bin", 2.0, 2.0);
        let s = d.snap(&[], &a).unwrap();
        (a.x, a.y) = (s.x, s.y);
        let mut b = a.clone();
        (b.id, b.name, b.grid) = ("t".into(), "Tray".into(), false);
        let t = d.plan(&[a, b]).unwrap().troubles;
        for want in ["Bin overlaps Tray", "too tall", "flat bottom"] {
            assert!(t.iter().any(|x| x.text.contains(want)), "{want}: {t:?}");
        }
    }
}
