//! Organizers for end mills and drills: lying in a tray, lying in their
//! plastic cases, or standing in a block of holes.

use crate::bin::flare;
use crate::recipe::*;
use crate::sizing::{Cell, Row, Source};
use crate::text;
use crate::tools::{Columns, EPS, Guess, Lanes, Out, Rack, Tag, swaps};
use crate::units::{both, inch_label, trim};

/// How far a cutter's front end can be pushed down to tip it up.
const DIP: f64 = 4.0;
/// How far the rim stands above the dividers.
const RISE: f64 = 3.0;
/// Shelf left around the finger trough, and room beside the outer lanes.
const SHELF: f64 = 0.8;
const SIDE: f64 = 2.2;
/// Lift that keeps a round tool from touching the groove it lies in.
const REST: f64 = 0.05;

/// The lane one tool lies in, seen from its end.
pub(crate) struct Lane {
    /// Half the width.
    pub half: f64,
    pub deep: f64,
    pub round: bool,
}

impl Lane {
    /// A round lane that ends before its widest point, with fillets that run
    /// smoothly off the groove. The tool still widens there, so a fillet that
    /// starts straight up would touch it.
    fn shallow(&self, x: f64, ridge: f64, e: f64) -> Option<Loop> {
        let (r, zf) = (self.half, ridge - self.deep);
        // Peaks 0.03 mm above the surface, so the two cross.
        let cz = ridge + 0.03 - e;
        let below = zf + r - cz;
        if below < 0.02 {
            return None;
        }
        let cx = ((r + e) * (r + e) - below * below).sqrt();
        let (ux, uz) = (cx / (r + e), below / (r + e));
        let (tx, tz) = (r * ux, zf + r - r * uz);
        let n = (ux * ux + (uz + 1.0) * (uz + 1.0)).sqrt();
        let (mx, mz) = (cx - e * ux / n, cz + e * (uz + 1.0) / n);
        let (top, up) = (cz + e, ridge + 0.5);
        Some(Loop {
            start: [x - tx, tz],
            segs: vec![
                Seg::Arc([x, zf], [x + tx, tz]),
                Seg::Arc([x + mx, mz], [x + cx, top]),
                Seg::Line([x + cx, up]),
                Seg::Line([x - cx, up]),
                Seg::Line([x - cx, top]),
                Seg::Arc([x - mx, mz], [x - tx, tz]),
            ],
        })
    }

    /// Open at the top, with both lips finished.
    pub fn outline(&self, x: f64, ridge: f64, lip: Edge) -> Loop {
        let (r, zf) = (self.half, ridge - self.deep);
        let mut lip = lip.most(self.deep * 0.4);
        if self.round {
            if let Edge::Chamfer(_) = lip {
                // Low on the groove its side is flatter than the chamfer.
                // Lower still there is no room for one.
                lip = lip.most((self.deep - 0.293 * r).max(0.0));
            }
            if let Edge::Round(e) = lip
                && let Some(l) = self.shallow(x, ridge, e)
            {
                return l;
            }
        }
        let m = lip.size();
        let at = self.deep - m; // height where the lip starts
        // Half width there. A shallow round lane ends before its widest point.
        let h = if self.round && at < r - 0.02 {
            (r * r - (r - at) * (r - at)).sqrt()
        } else {
            r
        };
        let (z, up) = (ridge - m, ridge + 0.5);
        let mut segs = vec![];
        let start = if !self.round {
            segs.extend([Seg::Line([x + r, zf]), Seg::Line([x + r, z])]);
            [x - r, zf]
        } else if at < r - 0.02 {
            segs.push(Seg::Arc([x, zf], [x + h, z]));
            [x - h, z]
        } else {
            segs.push(Seg::Arc([x, zf], [x + r, zf + r]));
            if z > zf + r + 0.02 {
                segs.push(Seg::Line([x + r, z]));
            }
            [x - r, zf + r]
        };
        match lip {
            Edge::Sharp => segs.extend([Seg::Line([x + h, up]), Seg::Line([x - h, up])]),
            Edge::Chamfer(e) => segs.extend([Seg::Line([x + h + e + 0.5, up]), Seg::Line([x - h - e - 0.5, up])]),
            Edge::Round(e) => {
                // Peaks 0.03 mm above the surface, so the two cross.
                let (cz, k) = (ridge + 0.03 - e, e * 0.5f64.sqrt());
                segs.extend([
                    Seg::Line([x + h, cz]),
                    Seg::Arc([x + h + e - k, cz + k], [x + h + e, cz + e]),
                    Seg::Line([x + h + e, up]),
                    Seg::Line([x - h - e, up]),
                    Seg::Line([x - h - e, cz + e]),
                    Seg::Arc([x - h - e + k, cz + k], [x - h, cz]),
                ]);
            }
        }
        if start[1] < z - 0.02 && !matches!(lip, Edge::Round(_)) {
            segs.push(Seg::Line([x - h, z]));
        }
        Loop { start, segs }
    }
}

impl Rack {
    fn drill(&self) -> bool {
        self.cutter == "drill"
    }

    /// Writes out the quantities, lays out every cutter, and reports back by group.
    pub fn cutters(&self) -> Result<Out, String> {
        if self.sizes.is_empty() {
            return Err("Add your first group on the left: how many, the diameter and the length.".into());
        }
        let mut named = self.clone();
        for (g, r) in named.sizes.iter_mut().enumerate() {
            r.label = r.label.take().or_else(|| self.told_apart(g));
        }
        named.counted(Rack::each)
    }

    /// The most cutters of row `i` that go in the width and depth asked for, or 0.
    /// What reaches past the grid is left out of the size, as always.
    ///
    /// Fewer cutters can need more room: a label wider than a short row gets a
    /// strip of its own. So every count is laid out, from the most there is area for.
    pub fn most(&self, i: usize) -> Result<u32, String> {
        let rest: usize = self.sizes.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, r)| r.count()).sum();
        let with = |n: u32, width: f64, depth: f64, sizing: bool| {
            let mut r = self.clone();
            (r.width, r.depth, r.sizing) = (width, depth, sizing);
            r.sizes.get_mut(i).ok_or("There is no such row")?.qty = n;
            r.within(Rack::cutters)
        };
        let cap = 200usize.saturating_sub(rest) as f64;
        if cap < 1.0 {
            return Ok(0);
        }
        let one = with(1, 0.0, 0.0, false)?;
        // Every cutter takes at least its own place and the wall beside it.
        let gap = self.gap.max(0.8);
        let place = |k: usize| {
            let r = &one.rows[k];
            let v = |d: &str| r.dims.get(d).map_or(0.0, |c| c.v);
            let across = v("shank").max(if self.hold == "stand" && self.hex == "up" { 0.0 } else { r.nominal });
            match self.hold.as_str() {
                "case" => (v("case_w") + self.fit + gap) * v("case_l"),
                "stand" => (across + self.fit + gap).powi(2),
                _ => (across + self.fit + gap) * v("length"),
            }
        };
        let others: f64 = (0..self.sizes.len()).filter(|k| *k != i).map(|k| place(k) * self.sizes[k].count() as f64).sum();
        let (ex, ey) = self.base.extra();
        let area = (self.width + ex + gap + 0.5) * (self.depth + ey + gap + 0.5);
        let top = ((area - others) / place(i).max(0.1)).floor().clamp(0.0, cap) as u32;
        let more = if self.base.grid() { 0.5 } else { 0.05 };
        let fits = |n: &u32| {
            with(*n, self.width, self.depth, true).is_ok_and(|o| o.size[0] - ex <= self.width + more && o.size[1] - ey <= self.depth + more)
        };
        Ok((1..=top).rev().find(fits).unwrap_or(0))
    }

    /// "1/2 x 3" when another group has the same size and another length, or always
    /// with `label_len`.
    fn told_apart(&self, g: usize) -> Option<String> {
        let long = |r: &Row| r.pins.get("length").map(|p| p.v);
        let (r, own) = (&self.sizes[g], long(&self.sizes[g])?);
        let size = self.nominal(r)?;
        let twin = |o: &Row| self.nominal(o).is_some_and(|n| (n - size).abs() < 1e-3) && long(o).is_some_and(|l| (l - own).abs() > 0.05);
        (self.label_len || self.sizes.iter().any(twin)).then(|| {
            let l = if self.system == "in" { inch_label(own) } else { trim(own, 1) };
            format!("{} x {l}", r.size)
        })
    }

    fn each(&self) -> Result<Out, String> {
        let drill = self.drill();
        let size: Vec<f64> = self.sizes.iter().map(|r| self.nominal(r).unwrap_or(0.0)).collect();
        // Small tap shanks are thicker than their threads.
        let shank = |i: usize, _: &Columns| match self.cutter.as_str() {
            "tap" if size[i] <= 7.0 => size[i] + 1.0,
            "tap" => size[i] + 0.2,
            _ => size[i],
        };
        let length = |i: usize, _: &Columns| {
            match self.cutter.as_str() {
                "drill" => 25.0 + 10.5 * size[i],
                "reamer" => 40.0 + 9.0 * size[i],
                "tap" => 36.0 + 4.0 * size[i],
                _ => 38.0 + 3.2 * size[i],
            }
        };
        let flute = |i: usize, c: &Columns| {
            let l = c["length"][i].v;
            match self.cutter.as_str() {
                _ if drill => l * 0.66,
                "reamer" => l * 0.4,
                "tap" => l * 0.35,
                _ => (2.2 * size[i] + 6.0).min(l * 0.5),
            }
        };
        let case_w = |i: usize, c: &Columns| c["shank"][i].v.max(size[i]) + 5.0;
        let case_h = |i: usize, c: &Columns| c["case_w"][i].v;
        let case_l = |i: usize, c: &Columns| c["length"][i].v + 8.0;
        let cased = self.hold == "case";
        let (nom, cols) = if cased {
            self.table(&[
                ("shank", &shank),
                ("length", &length),
                ("flute", &flute),
                ("case_w", &case_w),
                ("case_h", &case_h),
                ("case_l", &case_l),
            ])
        } else {
            self.table(&[("shank", &shank), ("length", &length), ("flute", &flute)])
        }?;
        // Groups have little to do with each other, so a value borrowed from
        // another one is dropped where it can't be right.
        let mut cols = cols;
        for i in 0..nom.len() {
            let v = |k: &str| cols[k][i].v;
            let thick = v("shank").max(nom[i]);
            let mut odd: Vec<(&'static str, Guess)> = vec![];
            if cols["shank"][i].s == Source::Held {
                odd.push(("shank", &shank));
            }
            if v("flute") > v("length") * 0.75 {
                odd.push(("flute", &flute));
            }
            if cased {
                if v("case_w") < thick + 1.0 {
                    odd.push(("case_w", &case_w));
                }
                if v("case_h") < thick + 1.0 {
                    odd.push(("case_h", &case_h));
                }
                if v("case_l") < v("length") + 1.0 {
                    odd.push(("case_l", &case_l));
                }
            }
            for (k, guess) in odd {
                if !self.sizes[i].pins.contains_key(k) {
                    let v = guess(i, &cols);
                    cols.get_mut(k).unwrap()[i] = Cell { v, s: Source::Estimated };
                }
            }
        }
        let mut notes = vec![];
        let short: Vec<usize> = (0..nom.len()).filter(|i| cols["flute"][*i].v >= cols["length"][*i].v).collect();
        if !short.is_empty() {
            notes.push(Note {
                level: "warn",
                text: "The length of cut is longer than the whole cutter. Check these sizes.".into(),
                rows: short,
            });
        }
        if cased
            && ["case_w", "case_h", "case_l"]
                .iter()
                .any(|k| cols[k].iter().any(|c| c.s == Source::Estimated))
        {
            notes.push(info(
                "Case sizes are estimates because makers don't publish them. Measure one case of each width to replace them.",
            ));
        }
        if self.cutter == "tap" && !cased && cols["shank"].iter().any(|c| c.s == Source::Estimated) {
            notes.push(info("Tap shanks are estimates, because they differ from the thread size. Measure them to replace the estimates."));
        }
        if self.hold == "stand" {
            return Ok(self.standing_cutters(nom, cols, notes));
        }
        Ok(self.tray(nom, cols, cased, notes))
    }

    fn cutter_name(&self) -> &'static str {
        match self.cutter.as_str() {
            "drill" => "Drill",
            "ball" => "Ball end mill",
            "chamfer" => "Chamfer mill",
            "reamer" => "Reamer",
            "tap" => "Tap",
            "spot" => "Spot drill",
            _ => "End mill",
        }
    }

    fn standing_cutters(&self, nom: Vec<f64>, cols: Columns, notes: Vec<Note>) -> Out {
        let up = self.hex == "up";
        let c = cols.clone();
        let v = |k: &str, i: usize| c[k][i].v;
        let across = |i: usize| nom[i].max(v("shank", i));
        // Held by the shank, or by whichever end is wider when the tip is down.
        let held = |i: usize| if up { v("shank", i) } else { across(i) };
        let seat = |i: usize| self.seat.min(v("length", i) * 0.6);
        let pocket = |i: usize, _: f64| (held(i) + self.fit) / 2.0;
        let tool = |i: usize, x: f64, y: f64, z: f64| {
            let (s, l) = (self.cutter_node(nom[i], &|k| v(k, i)), v("length", i));
            let m = if up {
                [1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z]
            } else {
                [1.0, 0.0, 0.0, x, 0.0, -1.0, 0.0, y, 0.0, 0.0, -1.0, z + l]
            };
            Node::Place { item: Box::new(s), m }
        };
        self.round_pockets(nom.clone(), cols, &across, &seat, &pocket, &tool, self.cutter_name(), notes)
    }

    /// Lanes side by side behind a finger trough, inside a rim that carries
    /// the numbers.
    fn tray(&self, nom: Vec<f64>, cols: Columns, cased: bool, mut notes: Vec<Note>) -> Out {
        let v = |k: &str, i: usize| cols[k][i].v;
        let thick = |i: usize| if cased { v("case_h", i) } else { nom[i].max(v("shank", i)) };
        let wide = |i: usize| if cased { v("case_w", i) } else { thick(i) } + self.fit;
        let long = |i: usize| if cased { v("case_l", i) } else { v("length", i) };
        let sunk = if self.sunk.is_finite() { self.sunk.clamp(0.2, 0.95) } else { 0.5 };
        let deep = |i: usize| (thick(i) * sunk).max(0.8);
        let gap = self.gap.max(0.8);
        let e = self.edges();

        let Lanes {
            along,
            strip,
            wide: cells,
            lines,
        } = self.lanes(&nom, &wide, gap, true);
        let cell = |i: usize| cells[i];
        let edge = 3f64.max(2.0 * e.size() + 0.8);
        let inside = e.most(1.1); // finish on the inside of the rim
        let (head, title) = self.heading();
        let ledge = |k: usize| {
            let near = if k == 0 { e.size() } else { inside.size() };
            let text = if strip > 0.0 { strip + 2.4 } else { 0.0 };
            (near + inside.size() + text + if k == 0 { head } else { 0.0 }).max(edge)
        };

        let all = |f: &dyn Fn(usize) -> f64| (0..nom.len()).map(f).fold(0.0, f64::max);
        let deepest = all(&deep);
        let tip = self.tip_up;
        let floor = self.ground(1.6);
        let ridge = floor + deepest + if tip { DIP } else { 0.0 };
        let top = ridge + RISE;

        struct Row {
            press: f64,
            slack: f64,
            long: f64,
        }
        let rows: Vec<Row> = lines
            .iter()
            .map(|l| {
                let most = l.iter().map(|i| long(*i)).fold(0.0, f64::max);
                let least = l.iter().map(|i| long(*i)).fold(f64::MAX, f64::min);
                if !tip {
                    return Row {
                        press: 0.0,
                        slack: 0.8,
                        long: most,
                    };
                }
                let want = if self.finger > 0.0 {
                    self.finger
                } else {
                    (most * 0.3).clamp(12.0, 26.0)
                };
                // The shortest one must still balance on its lane.
                let press = want.min(least * 0.42).max(3.0);
                // Room for the front end to swing down.
                let swing = |i: usize| {
                    let a = (deepest - deep(i) + DIP).atan2(press);
                    thick(i) * a.sin() - press * (1.0 - a.cos()) + 0.6
                };
                Row {
                    press,
                    slack: l.iter().map(|i| swing(*i)).fold(0.8, f64::max),
                    long: most,
                }
            })
            .collect();
        let inner = |r: &Row| SHELF + r.slack + r.long + 1.2;
        let line_w = |l: &[usize]| l.iter().map(|i| cell(*i)).sum::<f64>() + gap * (l.len() - 1) as f64;
        let w0 = lines.iter().map(|l| line_w(l)).fold(0.0, f64::max) + 2.0 * (edge + SIDE);
        let d0 = rows.iter().enumerate().map(|(k, r)| ledge(k) + inner(r)).sum::<f64>() + edge;
        let (w, d, nx, ny) = self.outline(w0.max(24.0), d0.max(24.0));
        if self.sizing {
            return Out::sized(w, d);
        }
        let (mut solids, mut holes) = self.base.build(nx, ny, &mut notes);
        holes.extend(self.glued(w, d, &[], &mut notes));
        solids.extend(self.block(w, d, &[(-d / 2.0, top)], self.base.z0()));

        let lip = e.most((gap - 0.6) / 2.0).most(1.1);
        let spare = (d - d0) / lines.len() as f64;
        let iw = w - 2.0 * edge;
        let (mut y, mut cuts, mut refs, mut labels) = (-d / 2.0, vec![], vec![], vec![]);
        if head > 0.0 {
            labels.push(Tag {
                text: title.clone(),
                x: 0.0,
                y: y + e.size() + head / 2.0 + 0.4,
                z: top,
                room: w - 2.0 * edge,
                turn: 0.0,
                size: self.title_size(),
            });
        }
        for (k, (l, r)) in lines.iter().zip(&rows).enumerate() {
            let text_y = y + ledge(k) - inside.size() - 1.2 - strip / 2.0;
            let front = y + ledge(k);
            let back = front + inner(r) + spare;
            let (cy, id) = ((front + back) / 2.0, back - front);
            cuts.push(slab(0.0, cy, iw, id, 1.5, ridge, RISE + 1.0));
            if inside != Edge::Sharp {
                cuts.push(flare(0.0, cy, iw, id, 1.5, top, inside));
            }
            let start = front + SHELF + r.slack;
            let pivot = start + r.press;
            if tip {
                let from = front + SHELF;
                cuts.push(Node::Pocket {
                    x: 0.0,
                    y: (from + pivot) / 2.0,
                    z: floor,
                    w: iw - 2.0 * SHELF,
                    d: pivot - from,
                    h: ridge - floor + 0.5,
                    r: 1.2,
                    rb: 1.0,
                });
            }
            // Spread spare width between the lanes, but not so far they look lost.
            let most = if self.width > 0.0 { f64::MAX } else { 6.0 };
            let spread = ((iw - 2.0 * SIDE - line_w(l)) / l.len() as f64).clamp(0.0, most);
            let mut x = -(line_w(l) + spread * (l.len() - 1) as f64) / 2.0;
            let mut at = vec![];
            for &i in l {
                let cx = x + cell(i) / 2.0;
                let lane = Lane {
                    half: wide(i) / 2.0,
                    deep: deep(i),
                    round: !cased,
                };
                let from = if tip { pivot - 0.3 } else { start - 0.8 };
                cuts.push(prism(Axis::Y, from, start + long(i) + 0.8 - from, lane.outline(cx, ridge, lip)));
                let z = ridge - deep(i) + REST;
                refs.push(Reference {
                    name: format!("{} {}", self.cutter_name(), self.sizes[i].size),
                    row: i,
                    node: if cased {
                        case(cx, start, z, v("case_w", i), v("case_h", i), v("case_l", i))
                    } else {
                        let (s, len, z) = (self.cutter_node(nom[i], &|k| v(k, i)), long(i), z + thick(i) / 2.0);
                        let m = if self.hex == "up" {
                            [1.0, 0.0, 0.0, cx, 0.0, 0.0, 1.0, start, 0.0, -1.0, 0.0, z]
                        } else {
                            [1.0, 0.0, 0.0, cx, 0.0, 0.0, -1.0, start + len, 0.0, 1.0, 0.0, z]
                        };
                        Node::Place { item: Box::new(s), m }
                    },
                });
                at.push(cx);
                x += cell(i) + gap + spread;
            }
            labels.extend(self.numbers(l, &at, text_y, top, along, strip, &|i| cell(i) + gap));
            y = back;
        }
        if tip {
            let press = rows.iter().map(|r| r.press).fold(f64::MAX, f64::min);
            if press < 9.0 {
                notes.push(info(format!(
                    "The shortest cutters leave only {} to press on. Put very short and very long ones in separate trays.",
                    both(press)
                )));
            }
        }
        cuts.extend(holes);
        let body = cut(fuse(solids), cuts);
        let labels = self.fitting(labels, w - 2.0 * e.size(), &mut notes);
        let heights: Vec<f64> = labels.iter().map(|t| t.z).collect();
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        let parts = self.finish(body, labels, &mut notes);
        let rows = self.resolved(&nom, &cols);
        Out {
            parts,
            refs,
            rows,
            size: [w, d, self.height(top, &heights)],
            top,
            notes,
            swap,
            tall: None,
        }
    }

    /// A cutter standing on its shank. Diameters, length and length of cut come
    /// from the table. Flutes are drawn straight, only to tell the ends apart.
    fn cutter_node(&self, size: f64, v: &dyn Fn(&str) -> f64) -> Node {
        let (rs, rc, len) = (v("shank") / 2.0, size / 2.0, v("length"));
        let run = (rs - rc).abs();
        let flute = v("flute").min(len - run - 1.0).max(len * 0.1);
        let ch = (rs * 0.2).min(0.5);
        let mut segs = vec![Seg::Line([rs - ch, 0.0]), Seg::Line([rs, ch])];
        if run > 0.02 {
            segs.extend([Seg::Line([rs, len - flute - run]), Seg::Line([rc, len - flute])]);
        }
        let point = match self.cutter.as_str() {
            "drill" => 0.6 * rc, // 118 degrees
            "ball" | "chamfer" | "spot" => rc,
            _ => 0.0,
        };
        let lead = if matches!(self.cutter.as_str(), "tap" | "reamer") { (rc * 0.3).min(flute * 0.3) } else { 0.0 };
        segs.push(Seg::Line([rc, len - point - lead]));
        if lead > 0.0 {
            segs.push(Seg::Line([rc - lead, len]));
        }
        if self.cutter == "ball" {
            let k = rc * 0.5f64.sqrt();
            segs.push(Seg::Arc([k, len - rc + k], [0.0, len]));
        } else {
            segs.push(Seg::Line([0.0, len]));
        }
        let body = Node::Turn {
            x: 0.0,
            y: 0.0,
            outline: Loop { start: [0.0, 0.0], segs },
        };
        let (n, r, out) = match self.cutter.as_str() {
            "drill" | "spot" => (2, 0.55, 0.85),
            "reamer" => (6, 0.2, 1.0),
            "tap" => (4, 0.32, 1.0),
            _ => (4, 0.4, 0.95),
        };
        let grooves = (0..n)
            .map(|k| (k as f64 + 0.5) * 2.0 * std::f64::consts::PI / n as f64)
            .map(|a| cyl(out * rc * a.cos(), out * rc * a.sin(), len - flute * 0.95, r * rc, flute + 1.0))
            .collect();
        cut(body, grooves)
    }

    pub(crate) fn title_size(&self) -> f64 {
        self.label_size * 1.4
    }

    /// Depth of the strip the title takes, and the title.
    pub(crate) fn heading(&self) -> (f64, String) {
        let t = self.title.trim();
        if t.is_empty() || self.label_style == "none" {
            (0.0, String::new())
        } else {
            let size = self.title_size();
            (
                (size + 2.0).max(text::tall(&self.font, t, size) - 0.6),
                t.to_string(),
            )
        }
    }

    /// Whether the numbers run front to back, and how deep a strip they need.
    /// They turn when any of them is wider than the `room` its tool has.
    pub(crate) fn lettering_strip(&self, room: &dyn Fn(usize) -> f64) -> (bool, f64) {
        if self.label_style == "none" {
            return (false, 0.0);
        }
        let width = |i: usize| text::width(&self.font, self.sizes[i].text(), self.label_size);
        let n = self.sizes.len();
        let along = match self.label_turn.as_str() {
            "along" => true,
            "across" => false,
            _ => (0..n).any(|i| width(i) > room(i) - 1.0),
        };
        let longest = (0..n).map(width).fold(0.0, f64::max).clamp(self.label_size, 40.0);
        (along, if along { longest } else { self.line_height() })
    }

    /// Depth of a strip for numbers that read left to right. There is 1.2 mm
    /// past each side of it, which a slash may use up but not cross.
    pub(crate) fn line_height(&self) -> f64 {
        if self.label_style == "none" {
            return self.label_size;
        }
        let tall = |s: &str| text::tall(&self.font, s, self.label_size) - 2.2;
        self.sizes.iter().map(|r| tall(r.text())).fold(self.label_size, f64::max)
    }

    /// Runs of one line that share a printed size.
    fn runs<'a>(&self, l: &'a [usize]) -> Vec<&'a [usize]> {
        if self.label_each || self.group.is_empty() {
            l.chunks(1).collect()
        } else {
            l.chunk_by(|a, b| self.group[*a] == self.group[*b]).collect()
        }
    }

    /// Shares the tools out over lines, and turns the numbers if any is too
    /// wide for the tools it stands at.
    pub(crate) fn lanes(&self, nom: &[f64], hole: &dyn Fn(usize) -> f64, gap: f64, turns: bool) -> Lanes {
        let mut wide: Vec<f64> = (0..nom.len()).map(hole).collect();
        let mut lines = self.arrange(nom, &|i| wide[i] + gap);
        if !turns {
            return Lanes {
                along: false,
                strip: self.line_height(),
                wide,
                lines,
            };
        }
        let mut room = vec![0.0; nom.len()];
        for run in lines.iter().flat_map(|l| self.runs(l)) {
            let all: f64 = run.iter().map(|i| wide[*i] + gap).sum();
            run.iter().for_each(|i| room[*i] = all);
        }
        let (along, strip) = self.lettering_strip(&|i| room[i]);
        // Turned numbers need room for their height, unless they have a row to themselves.
        if along && (self.label_each || !self.by_group) {
            wide.iter_mut().for_each(|w| *w = w.max(self.label_size + 1.6 - gap));
            lines = self.arrange(nom, &|i| wide[i] + gap);
        }
        Lanes { along, strip, wide, lines }
    }

    /// The sizes printed along one line, given the middle of each tool.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn numbers(
        &self,
        l: &[usize],
        at: &[f64],
        y: f64,
        z: f64,
        along: bool,
        strip: f64,
        pitch: &dyn Fn(usize) -> f64,
    ) -> Vec<Tag> {
        let mut k = 0;
        self.runs(l)
            .into_iter()
            .map(|run| {
                let (a, b) = (at[k], at[k + run.len() - 1]);
                k += run.len();
                Tag {
                    text: self.sizes[run[0]].text().to_string(),
                    x: (a + b) / 2.0,
                    y,
                    z,
                    room: if along {
                        strip
                    } else {
                        run.iter().map(|i| pitch(*i)).sum::<f64>() - 1.0
                    },
                    turn: if along { std::f64::consts::FRAC_PI_2 } else { 0.0 },
                    size: self.label_size,
                }
            })
            .collect()
    }
}

/// A plastic case lying down, its cap at the front.
fn case(x: f64, y: f64, z: f64, w: f64, h: f64, l: f64) -> Node {
    let r = (w.min(h) * 0.12).min(1.5);
    let cap = l * 0.4;
    let slim = 0.4f64.min(w * 0.05);
    let side = |y0: f64, y1: f64, s: f64| {
        let (w, z0, z1) = (w / 2.0 - s, z + s, z + h - s);
        let p = [
            [x - w + r, z0],
            [x + w - r, z0],
            [x + w, z0 + r],
            [x + w, z1 - r],
            [x + w - r, z1],
            [x - w + r, z1],
            [x - w, z1 - r],
            [x - w, z0 + r],
        ];
        prism(Axis::Y, y0, y1 - y0, Loop::poly(&p))
    };
    fuse(vec![side(y, y + cap, 0.0), side(y + cap - EPS, y + l, slim)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sizing::expand;
    use crate::units::{INCH, Unit};
    use crate::{Design, build};

    fn set(sizes: &str, system: &str) -> Rack {
        let sizes = expand(sizes, Unit::parse(system)).unwrap();
        Rack {
            system: system.into(),
            sizes: sizes.into_iter().map(|size| Row { size, ..Row::default() }).collect(),
            ..Rack::default()
        }
    }
    fn made(r: &Rack) -> crate::Output {
        build(&Design::Cutter(r.clone())).unwrap()
    }

    #[test]
    fn letters_stay_on_the_holder() {
        // A slash and a bracket reach past the capitals on both sides.
        for hold in ["lay", "case", "stand"] {
            for turn in ["across", "along"] {
                for title in ["", "Mills (1/2)"] {
                    for label_size in [3.0, 5.0, 8.0, 14.0] {
                        let o = made(&Rack {
                            hold: hold.into(),
                            title: title.into(),
                            edge: "sharp".into(),
                            label_style: "inlay".into(),
                            label_turn: turn.into(),
                            label_size,
                            ..set("1/2, 5/8, 3/4", "in")
                        });
                        let text = o.parts.iter().find(|p| p.role == "label").unwrap();
                        let [lo, hi] = crate::bounds::of(&text.node);
                        for k in 0..2 {
                            let out = lo[k].abs().max(hi[k]) - o.size[k] / 2.0;
                            assert!(out <= 0.0, "{hold} {turn} {title:?} {label_size}: {out}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn numbers_and_title_print_last() {
        for hold in ["lay", "case", "stand"] {
            let r = Rack {
                hold: hold.into(),
                title: "End mills".into(),
                ..set("1/8, 1/4, 3/8, 1/2", "in")
            };
            let o = made(&r);
            assert!((o.swap.unwrap() - (o.size[2] - crate::tools::RAISE)).abs() < 1e-9, "{hold}");
            assert!(o.notes.iter().all(|n| n.level != "warn"), "{hold} {:?}", o.notes);
        }
    }

    #[test]
    fn narrow_drills_keep_full_size_numbers() {
        for hold in ["lay", "stand"] {
            let r = Rack {
                hold: hold.into(),
                lines: 3,
                ..set("#1-#60", "in")
            };
            assert!(!made(&r).notes.iter().any(|n| n.text.contains("Some labels")), "{hold}");
        }
    }

    #[test]
    fn a_groove_is_as_wide_as_the_thicker_end() {
        // A 1/8 cutter on a 3/8 shank, and a 1 inch cutter on a 3/4 shank.
        let mut r = set("1/8, 1", "in");
        for (i, s) in [0.375, 0.75].iter().enumerate() {
            r.sizes[i].pins.insert(
                "shank".into(),
                crate::sizing::Pin {
                    v: s * INCH,
                    published: true,
                },
            );
        }
        let o = made(&r);
        assert!(o.size[0] > (0.375 + 1.0) * INCH + 2.0 * r.fit);
        assert_eq!(o.refs.len(), 2);
    }

    #[test]
    fn a_group_is_that_many_cutters_with_one_label() {
        let group = |size: &str, qty: u32, length: f64| {
            let mut r = Row {
                size: size.into(),
                qty,
                ..Row::default()
            };
            for (k, v) in [
                ("shank", crate::sizing::nominal(size, Unit::In).unwrap()),
                ("length", length * INCH),
            ] {
                r.pins.insert(k.into(), crate::sizing::Pin { v, published: false });
            }
            r
        };
        for hold in ["lay", "case", "stand"] {
            let mut r = Rack {
                system: "in".into(),
                hold: hold.into(),
                by_group: true,
                sizes: vec![group("1/2", 10, 3.0), group("1/4", 6, 2.5), group("1/2", 4, 4.0)],
                ..Rack::default()
            };
            let o = made(&r);
            assert_eq!((o.refs.len(), o.rows.len()), (20, 3), "{hold}");
            let each = |g| o.refs.iter().filter(|x| x.row == g).count();
            assert_eq!([each(0), each(1), each(2)], [10, 6, 4]);
            // Same size, other length: the labels say which is which.
            assert_eq!(
                [&o.rows[0].label, &o.rows[1].label, &o.rows[2].label],
                ["1/2 x 3", "1/4", "1/2 x 4"]
            );
            assert!(o.notes.iter().all(|n| n.level != "warn"), "{hold} {:?}", o.notes);
            // Ten side by side need at least their own width.
            assert!(o.size[0] > 5.0 * INCH, "{hold}");
            r.wrap = 5;
            let w = made(&r);
            assert!(w.size[0] < o.size[0] && w.size[1] > o.size[1], "{hold}");
        }
    }

    #[test]
    fn a_new_group_borrows_nothing_silly() {
        let mut r = set("1/4, 1", "in");
        for (k, v) in [("shank", 6.35), ("length", 60.0), ("flute", 40.0)] {
            r.sizes[0].pins.insert(k.into(), crate::sizing::Pin { v, published: false });
        }
        r.sizes[1]
            .pins
            .insert("length".into(), crate::sizing::Pin { v: 45.0, published: false });
        let o = made(&r);
        assert!((o.rows[1].dims["shank"].v - INCH).abs() < 1e-9);
        assert!(o.rows[1].dims["flute"].v < 45.0);
    }

    #[test]
    fn rim_splits_one_body_at_one_height() {
        let mut r = set("6, 8, 10", "mm");
        let plain = made(&r);
        assert!(plain.rim.is_none() && plain.parts.iter().all(|p| p.role != "rim"));
        r.rim.rim_on = true;
        let o = made(&r);
        assert_eq!(o.parts[1].role, "rim");
        assert!((o.rim.unwrap() - (o.swap.unwrap() - 4.0)).abs() < 1e-9);
        assert_eq!((o.size, o.parts.len()), (plain.size, plain.parts.len() + 1));
        // Never so deep that nothing is left under it.
        r.rim.rim_h = 500.0;
        assert!(made(&r).rim.unwrap() >= 1.0);
    }

    /// Fit max: the size stays, and not one more goes in, however they lie.
    #[test]
    fn a_holder_fills_up_without_growing() {
        for hold in ["lay", "stand", "case"] {
            for (width, depth) in [(125.5, 83.5), (167.5, 125.5), (251.5, 167.5)] {
                let mut r = Rack { hold: hold.into(), system: "in".into(), width, depth, ..Rack::default() };
                r.base.kind = "grid".into();
                r.sizes = vec![Row { size: "1/2".into(), qty: 1, ..Row::default() }];
                let size = |n: u32| {
                    let mut r = r.clone();
                    r.sizes[0].qty = n;
                    r.within(Rack::cutters).map(|o| (o.size, o.refs.len()))
                };
                let n = r.most(0).unwrap();
                if n > 0 {
                    let (s, tools) = size(n).unwrap();
                    assert_eq!((s[0], s[1], tools), (width, depth, n as usize), "{hold}");
                }
                for more in n + 1..n + 30 {
                    assert!(size(more).map_or(true, |(s, _)| s[0] > width + 0.5 || s[1] > depth + 0.5), "{hold} {width}: {n}, but {more} fit");
                }
            }
        }
    }

    #[test]
    fn a_shallow_groove_never_folds_over_itself() {
        for deep in [0.4, 1.0, 2.0, 2.4, 3.0, 6.0] {
            let l = Lane { half: 8.0, deep, round: true }.outline(0.0, 10.0, Edge::Chamfer(1.1));
            assert!(l.start[1] <= 10.0 + 1e-9, "{deep} deep starts at {}", l.start[1]);
        }
    }
}
