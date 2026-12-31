//! Where each wrench goes: upright, leaned back, or only the large ones leaned.
//!
//! Wrenches rest on edge in slots cut through two rails. Leaning them lowers
//! the open ends, which are the tallest part, so the rack fits a shallower
//! drawer. Every rail ends at one height with the numbers on top.

use crate::recipe::*;
use crate::split::Pieces;
use crate::text;
use crate::tools::Rack;
use crate::units::both;

/// Furthest a wrench may lean from upright. Past this, little height is saved
/// for the width it costs, and the slots can't be printed.
pub const MOST: f64 = 65.0;
/// Leans past this leave an overhang that wants support.
const OVERHANG: f64 = 50.0;

/// One wrench in place, seen from the open end. `a` is its lean, top to the
/// right. `z` is the height of its centre line.
#[derive(Clone, Debug)]
pub struct Seat {
    pub i: usize,
    pub a: f64,
    pub x: f64,
    pub z: f64,
    pub slot: f64,
    /// From the centre line down to the slot floor, along the lean.
    pub sill: f64,
    pub tag: f64,
}

pub struct Line {
    pub seats: Vec<Seat>,
    pub y: f64,
    /// Distance from the middle to each rail.
    pub out: f64,
    pub left: f64,
    pub right: f64,
}

pub struct Lay {
    pub all: Pieces,
    /// The lines on each piece, measured from its middle.
    pub lines: Vec<Vec<Line>>,
    /// Length of each rail along the wrenches.
    pub rail: f64,
    /// Top of the rails, and of the wrenches.
    pub top: f64,
    pub tall: f64,
    pub along: bool,
    /// Longest a number may be.
    pub room: f64,
}

type Quad = [P2; 4];

fn quad(x: f64, z: f64, w: f64, h: f64, a: f64) -> Quad {
    let (s, c) = a.sin_cos();
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(i, j)| {
        let (u, v) = (i * w / 2.0, j * h / 2.0);
        [x + c * u + s * v, z - s * u + c * v]
    })
}

/// Left and right limits of a shape at one height.
fn span(q: &Quad, z: f64) -> Option<(f64, f64)> {
    let mut out: Option<(f64, f64)> = None;
    for k in 0..4 {
        let (a, b) = (q[k], q[(k + 1) % 4]);
        if (a[1] - z) * (b[1] - z) > 1e-12 {
            continue;
        }
        let xs = if (a[1] - b[1]).abs() < 1e-9 {
            [a[0], b[0]]
        } else {
            [a[0] + (b[0] - a[0]) * (z - a[1]) / (b[1] - a[1]); 2]
        };
        for x in xs {
            out = Some(out.map_or((x, x), |o| (o.0.min(x), o.1.max(x))));
        }
    }
    out
}

/// How far right q must move to clear p. Both are convex, so only the heights
/// of their corners matter.
fn clear(p: &Quad, q: &Quad) -> f64 {
    p.iter()
        .chain(q)
        .filter_map(|c| Some(span(p, c[1])?.1 - span(q, c[1])?.0))
        .fold(f64::MIN, f64::max)
}

/// The slot one wrench drops into, seen from its end: square to the lean, open
/// at the top, with both lips finished.
pub fn channel(s: &Seat, top: f64, edge: Edge) -> Loop {
    let (sin, cos) = s.a.sin_cos();
    let at = |u: f64, v: f64| [s.x + cos * u + sin * v, s.z - sin * u + cos * v];
    let h = s.slot / 2.0;
    let e = edge.size();
    // Each lip from the slot wall outwards: points, and the arc's middle.
    let lip = |side: f64| -> (Vec<P2>, Option<P2>) {
        // Where the wall meets the top surface.
        let v = (top - s.z + sin * side * h) / cos;
        let k = at(side * h, v);
        let up = |p: P2, d: f64| [p[0] + sin * d, p[1] + cos * d];
        // The angle left in the plastic at this lip.
        let half = (-sin * side).acos() / 2.0;
        let r = e * half.tan();
        match edge {
            Edge::Round(_) if r > 0.1 => {
                // Peaks 0.03 mm above the surface so the two cross cleanly.
                let cz = top + 0.03 - r;
                let v = (cz - s.z + sin * side * (h + r)) / cos;
                let (c, from) = (at(side * (h + r), v), at(side * h, v));
                let (dx, dz) = (from[0] - c[0], from[1] - c[1] + r);
                let l = dx.hypot(dz);
                let mid = [c[0] + r * dx / l, c[1] + r * dz / l];
                (vec![from, [c[0], top + 0.03], [c[0], top + 1.0]], Some(mid))
            }
            Edge::Sharp => (vec![up(k, 1.0 / cos)], None),
            _ => {
                let (p, q) = (up(k, -e), [k[0] + side * e, k[1]]);
                let q = [q[0] + (q[0] - p[0]) * 0.1, q[1] + (q[1] - p[1]) * 0.1];
                (vec![p, q, [q[0], top + 1.0]], None)
            }
        }
    };
    let ((r, rm), (l, lm)) = (lip(1.0), lip(-1.0));
    let mut segs = vec![Seg::Line(at(h, -s.sill)), Seg::Line(r[0])];
    match rm {
        Some(m) => segs.extend([Seg::Arc(m, r[1]), Seg::Line(r[2])]),
        None => segs.extend(r[1..].iter().map(|p| Seg::Line(*p))),
    }
    match lm {
        Some(m) => segs.extend([Seg::Line(l[2]), Seg::Line(l[1]), Seg::Arc(m, l[0])]),
        None => segs.extend(l.iter().rev().map(|p| Seg::Line(*p))),
    }
    Loop {
        start: at(-h, -s.sill),
        segs,
    }
}

impl Rack {
    /// Finish on the rails, held so numbers still get a flat top.
    pub fn tooth_edge(&self) -> Edge {
        Edge::parse(&self.edge, self.edge_size).most(0.7)
    }

    /// `v` looks up a measurement. `plate` is the height wrenches stand over.
    pub fn lay_wrenches(&self, nom: &[f64], v: &dyn Fn(&str, usize) -> f64, plate: f64, notes: &mut Vec<Note>) -> Result<Lay, String> {
        let n = nom.len();
        let len = |i: usize| v("length", i);
        let none = vec![false; n];
        let need = |on: &[bool], deg: f64| self.heights(&self.split(nom, v, on, deg), v, plate, on, deg).1;
        let say = |on: &[bool], deg: f64, notes: &mut Vec<Note>| {
            let saved = need(&none, 0.0) - need(on, deg);
            let saved = if saved < 0.5 {
                "That saves no height. Lean them further.".into()
            } else {
                format!("That saves {} of height.", both((saved * 10.0).floor() / 10.0))
            };
            let rows: Vec<usize> = (0..n).filter(|i| on[*i]).collect();
            let mut t: Vec<&str> = rows.iter().take(8).map(|i| self.sizes[*i].size.as_str()).collect();
            if rows.len() > 8 {
                t.push("more");
            }
            notes.push(Note {
                level: "info",
                text: if rows.len() == n {
                    format!("Every wrench leans back {deg:.0} degrees. {saved}")
                } else {
                    format!("Leaned back {deg:.0} degrees: {}. {saved}", t.join(", "))
                },
                rows,
            });
            if deg > OVERHANG {
                notes.push(info(format!(
                    "Slots leaned more than {OVERHANG:.0} degrees overhang too far to print cleanly on their own. Turn on support for them."
                )));
            }
        };
        if self.lean != "all" && self.lean != "long" {
            return self.lay(nom, v, plate, &none, 0.0);
        }
        if self.lean_fit > 0.0 {
            if need(&none, 0.0) <= self.lean_fit + 0.01 {
                notes.push(info(format!(
                    "The wrenches fit under {} upright, so none lean.",
                    both(self.lean_fit)
                )));
                return self.lay(nom, v, plate, &none, 0.0);
            }
            // Lean as few as will do, starting with the largest.
            let big = |i: usize| v("head_w", i).max(v("box_od", i));
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|a, b| big(*b).total_cmp(&big(*a)));
            let first = if self.lean == "all" { n } else { 1 };
            let mut best = (f64::MAX, none.clone(), 0.0);
            for k in first..=n {
                let mut on = none.clone();
                order[..k].iter().for_each(|i| on[*i] = true);
                for deg in 1..=MOST as usize {
                    let h = need(&on, deg as f64);
                    if h < best.0 - 0.01 {
                        best = (h, on.clone(), deg as f64);
                    }
                    if h <= self.lean_fit + 0.01 {
                        say(&on, deg as f64, notes);
                        return self.lay(nom, v, plate, &on, deg as f64);
                    }
                }
            }
            let (h, on, deg) = best;
            if on.contains(&true) {
                say(&on, deg, notes);
            }
            notes.push(warn(format!(
                "This is as low as leaning can make it. It needs {} of height, not {}.",
                both((h * 10.0).ceil() / 10.0),
                both(self.lean_fit)
            )));
            return self.lay(nom, v, plate, &on, deg);
        }
        let deg = if self.lean_deg.is_finite() {
            self.lean_deg.clamp(0.0, MOST)
        } else {
            0.0
        };
        let on: Vec<bool> = if self.lean == "all" {
            vec![true; n]
        } else if self.lean_over > 0.0 {
            (0..n).map(|i| len(i) > self.lean_over).collect()
        } else {
            let mut l: Vec<f64> = (0..n).map(len).collect();
            l.sort_by(f64::total_cmp);
            let mid = l[(n - 1) / 2];
            (0..n).map(|i| len(i) > mid).collect()
        };
        if deg < 0.5 || !on.contains(&true) {
            if self.lean_over > 0.0 && deg >= 0.5 {
                notes.push(info(format!("No wrench is longer than {}, so none lean.", both(self.lean_over))));
            }
            return self.lay(nom, v, plate, &none, 0.0);
        }
        say(&on, deg, notes);
        self.lay(nom, v, plate, &on, deg)
    }

    /// Text size on the posts: across, along, whether it reads along, and the
    /// flat top one post needs for wrench `i`.
    fn lettering(&self) -> (bool, f64, bool, Vec<f64>) {
        let e = self.tooth_edge().size();
        let drawn = |r: &crate::sizing::Row| text::layout(&self.font, r.text(), self.label_size).map_or((0.0, 0.0), |t| (t.width, t.tall));
        let wide: Vec<f64> = self.sizes.iter().map(|r| drawn(r).0).collect();
        // Marks such as "/" stand taller than the digits.
        let high = self.sizes.iter().map(|r| drawn(r).1).fold(self.label_size, f64::max);
        let widest = wide.iter().copied().fold(0.0, f64::max);
        let shown = self.label_style != "none" && widest > 0.0;
        let along = match self.label_turn.as_str() {
            "along" => true,
            "across" => false,
            _ => widest > 1.7 * self.label_size,
        };
        let flat = 0.6 + 2.0 * e;
        let thin = flat.max(1.6);
        let (rail, post) = if !shown {
            (9.0, vec![thin; wide.len()])
        } else if along {
            ((widest + flat).clamp(9.0, 20.0), vec![high + flat; wide.len()])
        } else {
            (
                f64::max(9.0, high + flat + 0.4),
                wide.iter().map(|w| (w + flat).max(thin)).collect(),
            )
        };
        let least = if self.rail.is_finite() { self.rail.clamp(0.0, 60.0) } else { 0.0 };
        (along, rail.max(least), shown, post)
    }

    fn split(&self, nom: &[f64], v: &dyn Fn(&str, usize) -> f64, on: &[bool], deg: f64) -> Vec<Vec<usize>> {
        let post = self.lettering().3;
        let c = deg.to_radians().cos();
        self.arrange(nom, &|i| {
            let (t, slot) = (v("head_t", i).max(v("box_t", i)) + self.gap, v("head_t", i) + self.fit);
            let c = if on[i] { c } else { 1.0 };
            (t / c).max(slot / c + post[i])
        })
    }

    /// Top of the rails, top of the wrenches, and each line's centre height.
    pub(crate) fn heights(&self, lines: &[Vec<usize>], v: &dyn Fn(&str, usize) -> f64, plate: f64, on: &[bool], deg: f64) -> (f64, f64, Vec<f64>) {
        let (s, c) = deg.to_radians().sin_cos();
        // Half the height a leaned slab takes up.
        let half = |i: usize, w: f64, t: f64| if on[i] { (w * c + t * s) / 2.0 } else { w / 2.0 };
        let slot = |i: usize| v("head_t", i) + self.fit;
        let ends = |i: usize| half(i, v("head_w", i), v("head_t", i)).max(half(i, v("box_od", i), v("box_t", i)));
        let shank = |i: usize| half(i, v("shank_w", i), slot(i));
        let most = |l: &[usize], f: &dyn Fn(usize) -> f64| l.iter().map(|i| f(*i)).fold(0.0, f64::max);
        // Every rail ends at one height, just above the widest shank, so the
        // numbers on them are the last thing printed.
        let top = lines
            .iter()
            .map(|l| plate + 0.8 + most(l, &ends).max(most(l, &shank) + 0.4) + most(l, &shank))
            .fold(0.0, f64::max);
        let axis: Vec<f64> = lines.iter().map(|l| top - most(l, &shank)).collect();
        let tall = lines.iter().zip(&axis).map(|(l, z)| z + most(l, &ends)).fold(top, f64::max);
        (top, tall, axis)
    }

    fn lay(&self, nom: &[f64], v: &dyn Fn(&str, usize) -> f64, plate: f64, on: &[bool], deg: f64) -> Result<Lay, String> {
        let thick = |i: usize| v("head_t", i).max(v("box_t", i));
        let big = |i: usize| v("head_w", i).max(v("box_od", i));
        let slot = |i: usize| v("head_t", i) + self.fit;
        let (along, rail, shown, post) = self.lettering();
        let lines = self.split(nom, v, on, deg);
        let (top, tall, axis) = self.heights(&lines, v, plate, on, deg);
        // Leaned wrenches lean away from the small ones, so each lifts out.
        let lean = if self.small_first { deg } else { -deg }.to_radians();
        let end = 4.0;
        let margin = Edge::parse(&self.edge, self.edge_size).most(1.2).size() + 2.0;
        // Left and right walls of a slot at some height.
        let walls = |s: &Seat, h: f64| {
            let (m, w) = (s.x + (h - s.z) * s.a.tan(), s.slot / 2.0 / s.a.cos());
            (m - w, m + w)
        };
        let floor = |s: &Seat| s.z - s.sill * s.a.cos() - s.slot / 2.0 * s.a.sin().abs();
        let body = |s: &Seat| quad(s.x, s.z, thick(s.i), big(s.i), s.a);
        // Seats some wrenches side by side, centred, and says how wide they are.
        let place = |l: &[usize], z: f64| -> (Line, f64) {
            let mut seats: Vec<Seat> = vec![];
            for (k, &i) in l.iter().enumerate() {
                let a = if on[i] { lean } else { 0.0 };
                let mut s = Seat {
                    i,
                    a,
                    x: 0.0,
                    z,
                    slot: slot(i),
                    sill: v("shank_w", i) / 2.0 + 0.2,
                    tag: 0.0,
                };
                if k > 0 {
                    s.x = seats.iter().fold(f64::MIN, |x, p| {
                        // Fingers fit between, measured square to the lean.
                        let room = self.gap / p.a.cos().min(a.cos()).max(0.1);
                        let room = if p.a == a { room } else { self.gap };
                        let low = floor(p).max(floor(&s));
                        x.max(clear(&body(p), &body(&s)) + room)
                            .max(walls(p, top).1 - walls(&s, top).0 + post[i])
                            .max(walls(p, low).1 - walls(&s, low).0 + 1.6)
                    });
                }
                // Beside its own slot when the post is wider than it needs.
                s.tag = walls(&s, top).0 - post[i] / 2.0;
                seats.push(s);
            }
            let (a, b) = (&seats[0], &seats[seats.len() - 1]);
            let left = (walls(a, top).0 - post[a.i].max(end)).min(walls(a, floor(a)).0 - 2.4);
            let right = (walls(b, top).1 + end).max(walls(b, floor(b)).1 + 2.4);
            // The base reaches under everything that leans out over it.
            let (lo, hi) = seats
                .iter()
                .flat_map(body)
                .fold((left, right), |r, p| (r.0.min(p[0] - 1.0), r.1.max(p[0] + 1.0)));
            let mid = (lo + hi) / 2.0;
            seats.iter_mut().for_each(|s| {
                s.x -= mid;
                s.tag -= mid;
            });
            let line = Line { seats, y: 0.0, out: 0.0, left: left - mid, right: right - mid };
            (line, hi - lo)
        };
        // Front to back: how far out the rails stand, and what each line takes.
        let (mut outs, mut limits) = (vec![], vec![]);
        for l in &lines {
            // The rails hold the straight shank of the shortest wrench.
            let &i = l.iter().min_by(|a, b| v("length", **a).total_cmp(&v("length", **b))).unwrap();
            let far = v("length", i) / 2.0 - big(i) * 1.15 - rail / 2.0;
            if far < rail / 2.0 + 0.5 {
                return Err(if self.rail > 9.0 {
                    "The rails are too long for the shortest wrench. Make them shorter.".into()
                } else {
                    "The shortest wrench has no straight shank left to rest on. Check its length and head width.".into()
                });
            }
            let reach = l.iter().map(|i| v("length", *i)).fold(0.0, f64::max) / 2.0;
            limits.push((reach, far + rail / 2.0));
            outs.push(far);
        }
        // Stack the lines, clear of each other's wrench ends.
        let mut ys = vec![0.0];
        for k in 1..lines.len() {
            let ((t0, b0), (t1, b1)) = (limits[k - 1], limits[k]);
            ys.push(ys[k - 1] + (t0 + t1 + 3.0).max(b0 + b1 + 4.0).max(t0 + b1 + 1.0).max(b0 + t1 + 1.0));
        }
        let (front, back) = (-limits[0].1, ys[ys.len() - 1] + limits[limits.len() - 1].1);
        ys.iter_mut().for_each(|y| *y -= (front + back) / 2.0);
        let need = |k: usize, a: usize, b: usize| (place(&lines[k][a..b], axis[k]).1 + 2.0 * margin).max(24.0);
        let all = self.pieces(&lines, &need, (back - front + 2.0 * margin).max(24.0), 0.0);
        let mut out = vec![];
        for piece in &all.list {
            let mut here = vec![];
            for (k, l) in lines.iter().enumerate() {
                let (a, b) = piece.runs[k];
                if a == b {
                    continue;
                }
                let (mut line, span) = place(&l[a..b], axis[k]);
                (line.y, line.out) = (ys[k], outs[k]);
                // A wider rack than needed shares the room out between the wrenches.
                let more = (piece.w - 2.0 * margin - span).max(0.0);
                let n = line.seats.len();
                if self.width > 0.0 && n > 1 && more > 0.01 {
                    let each = more / (n - 1) as f64;
                    for (k, s) in line.seats.iter_mut().enumerate() {
                        let by = each * k as f64 - more / 2.0;
                        s.x += by;
                        s.tag += by;
                    }
                    line.left -= more / 2.0;
                    line.right += more / 2.0;
                }
                here.push(line);
            }
            out.push(here);
        }
        Ok(Lay {
            all,
            lines: out,
            rail,
            top,
            tall,
            along,
            room: if along && shown {
                rail - 0.2 - 2.0 * self.tooth_edge().size()
            } else {
                f64::MAX
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::sizing::Row;
    use crate::tools::Rack;

    fn set() -> Rack {
        let row = |s: &str| serde_json::from_value::<Row>(serde_json::json!({ "size": s })).unwrap();
        Rack {
            sizes: ["8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19"]
                .map(row)
                .to_vec(),
            ..Rack::default()
        }
    }

    fn build(r: &Rack) -> crate::Output {
        crate::build(&crate::Design::Wrench(r.clone())).unwrap()
    }

    fn leaned(r: &Rack) -> Vec<usize> {
        let o = build(r);
        let note = o.notes.iter().find(|n| n.text.contains("lean") || n.text.starts_with("Leaned"));
        note.map_or(vec![], |n| n.rows.clone())
    }

    #[test]
    fn leaning_fits_a_shallow_drawer() {
        let upright = build(&set()).top;
        for lean in ["all", "long"] {
            for small_first in [true, false] {
                for lines in [1, 2] {
                    let r = Rack {
                        lean: lean.into(),
                        lean_fit: upright - 6.0,
                        small_first,
                        lines,
                        ..set()
                    };
                    let top = build(&r).top;
                    assert!(top <= upright - 5.9, "{lean} {small_first} {lines}: {top}");
                    assert!(top > upright - 7.0, "leaned further than it had to: {top}");
                }
            }
        }
    }

    #[test]
    fn only_the_large_ones_lean() {
        let r = Rack {
            lean: "long".into(),
            ..set()
        };
        assert_eq!(leaned(&r), [6, 7, 8, 9, 10, 11]);
        let fit = Rack {
            lean_fit: build(&set()).top - 4.0,
            ..r.clone()
        };
        let rows = leaned(&fit);
        assert!(!rows.is_empty() && rows.len() < 12 && *rows.last().unwrap() == 11, "{rows:?}");
        assert!(
            leaned(&Rack {
                lean_fit: 900.0,
                ..r.clone()
            })
            .is_empty()
        );
        assert_eq!(leaned(&Rack { lean: "all".into(), ..r }).len(), 12);
    }

    #[test]
    fn numbers_are_the_last_thing_printed() {
        for lines in 1..=3 {
            for style in ["raised", "top"] {
                for lean in ["none", "long", "all"] {
                    let o = Rack {
                        lines,
                        label_style: style.into(),
                        lean: lean.into(),
                        ..set()
                    }
                    .wrenches()
                    .unwrap();
                    let at = o.swap.expect("one color change");
                    assert!((o.size[2] - at - 0.6).abs() < 1e-9);
                }
            }
        }
    }
}
