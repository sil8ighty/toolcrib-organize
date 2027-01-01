//! A stand for a desk or bench: rows of holes that rise toward the back, for
//! drivers, bits, pens and other small things.

use crate::recipe::*;
use crate::split::{self, PAD};
use crate::tools::{Out, Rack, Tag, opening, swaps};
use crate::units::both;
use serde::Serialize;

/// A usual thing to stand up. The sizes are typical, not any maker's.
#[derive(Serialize)]
pub struct Form {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    /// Shape of its hole: "round", "hex" or "rect".
    pub shape: &'static str,
    /// Across and front to back in the hole, how deep it goes, how wide it is
    /// above, and how long it is.
    pub dims: [f64; 5],
}

const fn form(id: &'static str, group: &'static str, name: &'static str, shape: &'static str, dims: [f64; 5]) -> Form {
    Form {
        id,
        group,
        name,
        shape,
        dims,
    }
}

pub const FORMS: [Form; 16] = [
    form("bit", "Drivers and bits", "Hex bit", "hex", [6.35, 6.35, 12.0, 7.4, 25.0]),
    form("longbit", "Drivers and bits", "Long bit", "hex", [6.35, 6.35, 20.0, 7.4, 50.0]),
    form("precision", "Drivers and bits", "Precision", "round", [3.0, 3.0, 30.0, 11.0, 150.0]),
    form("small", "Drivers and bits", "Small driver", "round", [4.0, 4.0, 40.0, 24.0, 170.0]),
    form(
        "medium",
        "Drivers and bits",
        "Medium driver",
        "round",
        [6.0, 6.0, 45.0, 30.0, 210.0],
    ),
    form("key", "Drivers and bits", "Hex key", "hex", [5.0, 5.0, 30.0, 9.0, 85.0]),
    form("drill", "Drivers and bits", "Drill bit", "round", [6.0, 6.0, 20.0, 6.0, 100.0]),
    form("pen", "Desk", "Pen", "round", [11.0, 11.0, 45.0, 11.0, 145.0]),
    form("marker", "Desk", "Marker", "round", [18.0, 18.0, 45.0, 18.0, 140.0]),
    form("knife", "Desk", "Knife", "rect", [22.0, 13.0, 45.0, 34.0, 150.0]),
    form("scissors", "Desk", "Scissors", "rect", [26.0, 9.0, 50.0, 70.0, 200.0]),
    form("tweezers", "Desk", "Tweezers", "rect", [11.0, 7.0, 35.0, 11.0, 120.0]),
    form("ruler", "Desk", "Ruler", "rect", [31.0, 3.0, 35.0, 31.0, 160.0]),
    form("phone", "Desk", "Phone", "rect", [80.0, 13.0, 14.0, 80.0, 155.0]),
    form("cup", "Cups", "Small cup", "rect", [30.0, 30.0, 25.0, 30.0, 0.0]),
    form("tray", "Cups", "Wide cup", "rect", [65.0, 34.0, 25.0, 65.0, 0.0]),
];

struct Held {
    form: &'static Form,
    /// The hole with its clearance, across its widest line.
    w: f64,
    d: f64,
    deep: f64,
    /// Room it takes, left to right and front to back.
    cell: f64,
    run: f64,
}

/// Corner to corner of a hexagon this wide across its flats.
const CORNER: f64 = 1.1547005383792515;

fn hex(x: f64, y: f64, flats: f64) -> Loop {
    let r = flats * CORNER / 2.0;
    let p: Vec<P2> = (0..6)
        .map(|k| k as f64 * std::f64::consts::PI / 3.0)
        .map(|a| [x + r * a.cos(), y + r * a.sin()])
        .collect();
    Loop::poly(&p)
}

impl Rack {
    pub fn stepped(&self) -> Result<Out, String> {
        self.several(Rack::step_stand)
    }

    fn step_stand(&self) -> Result<Out, String> {
        let form = |i: usize| FORMS.iter().find(|f| f.id == self.sizes[i].form).unwrap_or(&FORMS[7]);
        let f = |i: usize, k: usize| form(i).dims[k];
        let same = |i: usize| form(i).shape != "rect";
        let (listed, mut cols) = self.named_table(&[
            ("across", &|i, _| f(i, 0)),
            ("deep", &|i, c| if same(i) { c["across"][i].v } else { f(i, 1) }),
            ("hole", &|i, _| f(i, 2)),
            ("top_w", &|i, c| {
                if f(i, 2) > 0.0 && f(i, 3) == f(i, 0) {
                    c["across"][i].v
                } else {
                    f(i, 3).max(c["across"][i].v)
                }
            }),
            ("long", &|i, c| f(i, 4).max(c["hole"][i].v)),
        ])?;
        let v = |k: &str, i: usize| cols[k][i].v;
        let mut notes = vec![];
        let n = listed.len();
        let guessed: Vec<usize> = (0..n)
            .filter(|i| f(*i, 4) > 0.0 && cols["across"][*i].s == crate::sizing::Source::Estimated)
            .collect();
        if !guessed.is_empty() {
            notes.push(Note {
                level: "info",
                text: "Sizes shown as estimates are typical, not your tools. Measure yours before you print.".into(),
                rows: guessed,
            });
        }
        let fit = if self.fit.is_finite() { self.fit.clamp(0.0, 5.0) } else { 0.6 };
        let gap = self.gap.max(1.2);
        let all: Vec<Held> = (0..n)
            .map(|i| {
                let (shape, flat) = (form(i).shape, v("across", i) + fit);
                let w = if shape == "hex" { flat * CORNER } else { flat };
                let d = if same(i) { flat } else { v("deep", i) + fit };
                let top = v("top_w", i);
                Held {
                    form: form(i),
                    w,
                    d,
                    deep: v("hole", i).clamp(3.0, 150.0),
                    cell: w.max(top),
                    // Round handles need the same room both ways.
                    run: if same(i) { d.max(top) } else { d },
                }
            })
            .collect();
        // Short things in front, unless the list's own order is asked for.
        let nom: Vec<f64> = if self.small_first {
            (0..n).map(|i| if f(i, 4) > 0.0 { v("long", i) } else { 0.0 }).collect()
        } else {
            listed.clone()
        };
        let sorted = Rack {
            small_first: true,
            by_group: false,
            ..self.clone()
        };
        let mut wide: Vec<f64> = all.iter().map(|t| t.cell).collect();
        let (along, strip) = self.lettering_strip(&|i| wide[i] + gap);
        if along {
            wide.iter_mut().for_each(|w| *w = w.max(self.label_size + 1.6 - gap));
        }
        let mut lines = sorted.arrange(&nom, &|i| wide[i] + gap);
        // As many rows as were asked for, even when fewer would do.
        while lines.len() < self.lines.min(n) {
            let Some(k) = (0..lines.len()).filter(|k| lines[*k].len() > 1).max_by_key(|k| lines[*k].len()) else {
                break;
            };
            let half = lines[k].len() / 2;
            let rest = lines[k].split_off(half);
            lines.insert(k + 1, rest);
        }
        let e = self.edges();
        let mouth = e.most((gap - 0.8) / 2.0).most(1.2);
        let step = if self.step.is_finite() { self.step.clamp(0.0, 80.0) } else { 0.0 };
        let nose = if step > 0.0 { e.size() } else { 0.0 };
        let text = if strip > 0.0 {
            strip + 2.4 + nose + (mouth.size() - 0.7).max(0.0)
        } else {
            nose
        };
        let edge = 3f64.max(2.0 * e.size() + 0.8);
        let line_w = |l: &[usize]| l.iter().map(|i| wide[*i]).sum::<f64>() + gap * l.len().saturating_sub(1) as f64;
        let line_d = |l: &[usize]| l.iter().map(|i| all[*i].run).fold(0.0, f64::max);
        let (head, title) = self.heading();
        let d0 = lines.iter().map(|l| line_d(l) + text).sum::<f64>() + gap * (lines.len() - 1) as f64 + 2.0 * edge + head;
        let need = |k: usize, a: usize, b: usize| (line_w(&lines[k][a..b]) + 2.0 * edge).max(24.0);
        let pieces = self.pieces(&lines, &need, d0.max(20.0), PAD);
        let (w, d) = (pieces.w, pieces.d);
        if self.sizing {
            return Ok(Out::sized(w, d));
        }
        // Each row stands higher than the one in front, and deep enough for its holes.
        let floor = self.ground(2.0);
        let deepest = |l: &[usize]| l.iter().map(|i| all[*i].deep).fold(0.0, f64::max);
        let level = floor
            + if step < 2.0 {
                lines.iter().map(|l| deepest(l)).fold(0.0, f64::max)
            } else {
                deepest(&lines[0])
            };
        let mut tops = vec![level];
        for l in &lines[1..] {
            let last = tops[tops.len() - 1];
            tops.push(if step < 2.0 { last } else { (last + step).max(floor + deepest(l)) });
        }
        let top = tops[tops.len() - 1];
        if top > 400.0 {
            return Err("This is over 400 mm (15.748 in) tall. Use fewer rows or a smaller step.".into());
        }
        let spare = (d - d0) / (lines.len() + 1) as f64;
        let (ys, link) = (split::spots(d), (level * 0.6).clamp(2.4, 6.0));
        let at = if self.base.grid() { vec![] } else { split::joints(&pieces, &ys) };
        self.say_split(&pieces, at.len(), &mut notes);
        let (mut made, mut refs, mut heights) = (vec![], vec![], vec![]);
        for (p, piece) in pieces.list.iter().enumerate() {
            let w = piece.w;
            let (mut feet, mut cuts) = piece.base.build(piece.nx, pieces.ny, &mut notes);
            if !self.base.grid() {
                cuts.extend(split::sockets(&pieces, p, &ys, link + 0.3));
            }
            cuts.extend(self.glued(w, d, &split::doors(&pieces, p, &ys), &mut notes));
            let (mut y, mut tags, mut stairs) = (-d / 2.0 + edge + spare + head, vec![], vec![]);
            if head > 0.0 && p == 0 {
                tags.push(Tag {
                    text: title.clone(),
                    x: 0.0,
                    y: y - head / 2.0 - 0.4,
                    z: level,
                    room: w - 2.0 * edge,
                    turn: 0.0,
                    size: self.title_size(),
                });
            }
            for (k, whole) in lines.iter().enumerate() {
                let (z, ld) = (tops[k], line_d(whole));
                if k == 0 || tops[k] > tops[k - 1] {
                    stairs.push((y - gap / 2.0, z));
                }
                let cy = y + text + ld / 2.0;
                let l = &whole[piece.runs[k].0..piece.runs[k].1];
                if !l.is_empty() {
                    let more = if self.width > 0.0 {
                        ((w - 2.0 * edge - 2.0 * piece.shift.abs() - line_w(l)) / l.len() as f64).max(0.0)
                    } else {
                        0.0
                    };
                    let mut x = piece.shift - (line_w(l) + more * (l.len() - 1) as f64) / 2.0;
                    for &i in l {
                        let (t, cx) = (&all[i], x + wide[i] / 2.0);
                        let bottom = z - t.deep;
                        cuts.push(hole(t, cx, cy, bottom, z, mouth));
                        if f(i, 4) > 0.0 {
                            refs.push(Reference {
                                name: self.sizes[i].text().to_string(),
                                row: i,
                                node: standing_up(
                                    t,
                                    v("across", i),
                                    v("deep", i),
                                    v("top_w", i),
                                    v("long", i),
                                    piece.x + cx,
                                    cy,
                                    bottom + 0.05,
                                ),
                            });
                        }
                        if strip > 0.0 {
                            tags.push(Tag {
                                text: self.sizes[i].text().to_string(),
                                x: cx,
                                y: y + nose + 1.2 + strip / 2.0,
                                z,
                                room: if along { strip } else { wide[i] + (gap - 1.0).min(2.0 * (edge - e.size() - 0.6)) },
                                turn: if along { std::f64::consts::FRAC_PI_2 } else { 0.0 },
                                size: self.label_size,
                            });
                        }
                        x += wide[i] + gap + more;
                    }
                }
                y += text + ld + gap + spare;
            }
            feet.extend(self.block(w, d, &stairs, self.base.z0()));
            let tags = self.fitting(tags, w - 2.0 * e.size(), &mut notes);
            heights.extend(tags.iter().map(|t| t.z));
            made.push((piece.x, format!("Piece {}", p + 1), cut(fuse(feet), cuts), tags));
        }
        let swap = swaps(&self.label_style, &heights, top, &mut notes);
        if swap.is_none() && self.height(0.0, &heights) > 0.0 && lines.len() > 1 {
            notes.push(info(format!(
                "Each row's labels are at their own height, so coloring them takes {} filament changes. Set the step to 0 for one.",
                lines.len()
            )));
        }
        if top > d {
            notes.push(warn(format!(
                "It is {} tall and only {} deep, so it could tip over. Use fewer rows, a smaller step or a deeper holder.",
                both(top),
                both(d)
            )));
        }
        let mut parts = self.pieced(made, &mut notes);
        parts.extend(split::links(&at, link));
        // Cups hold no one thing, so they have no length to show.
        for i in 0..n {
            if f(i, 4) == 0.0 {
                let own = cols["hole"][i];
                cols.get_mut("long").unwrap()[i] = own;
            }
        }
        let rows = self.resolved(&listed, &cols);
        Ok(Out {
            parts,
            refs,
            rows,
            size: [w, d, self.height(top, &heights)],
            top,
            notes,
            swap,
            tall: None,
        })
    }
}

/// The room cut for one thing, with its rim finished.
fn hole(t: &Held, x: f64, y: f64, z: f64, top: f64, rim: Edge) -> Node {
    let m = rim.size();
    match t.form.shape {
        "round" => opening(x, y, z, top, &|_| t.w / 2.0, rim),
        "hex" => {
            let mut secs = vec![(z, hex(x, y, t.d)), (top - m, hex(x, y, t.d))];
            if m > 0.0 {
                secs.push((top + 1.0, hex(x, y, t.d + 2.0 * m + 2.0)));
            } else {
                secs[1].0 = top + 1.0;
            }
            Node::Loft { secs }
        }
        _ => {
            let r = (t.w.min(t.d) * 0.2).clamp(0.3, 3.0);
            let mut secs = vec![sec(t.w, t.d, r, z), sec(t.w, t.d, r, top - m)];
            if m > 0.0 {
                secs.push(sec(t.w + 2.0 * m + 2.0, t.d + 2.0 * m + 2.0, r + m + 1.0, top + 1.0));
            } else {
                secs[1].z = top + 1.0;
            }
            Node::Stack { x, y, secs }
        }
    }
}

/// The thing itself, with its foot at `z`.
#[allow(clippy::too_many_arguments)]
fn standing_up(t: &Held, across: f64, deep: f64, wide: f64, long: f64, x: f64, y: f64, z: f64) -> Node {
    let foot = |h: f64| match t.form.shape {
        "round" => cyl(x, y, z, across / 2.0, h),
        "hex" => prism(Axis::Z, z, h, hex(x, y, across)),
        _ => slab(x, y, across, deep, (across.min(deep) * 0.25).clamp(0.4, 3.0), z, h),
    };
    // What is wider starts clear of the top.
    let from = t.deep + ((long - t.deep) * 0.3).max(1.0);
    if wide < across * CORNER + 0.5 || from > long - 2.0 {
        return foot(long.max(t.deep + 1.0));
    }
    let head = if t.form.shape == "rect" {
        slab(x, y, wide, deep, (wide.min(deep) * 0.25).clamp(0.4, 3.0), z + from, long - from)
    } else {
        cyl(x, y, z + from, wide / 2.0, long - from)
    };
    fuse(vec![foot(from + 1.0), head])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sizing::Row;
    use crate::{Design, build};

    fn stand(forms: &[&str]) -> Rack {
        let sizes = forms
            .iter()
            .map(|f| Row {
                size: f.to_string(),
                form: f.to_string(),
                ..Row::default()
            })
            .collect();
        Rack {
            sizes,
            lines: 3,
            step: 18.0,
            gap: 4.0,
            ..Rack::default()
        }
    }

    #[test]
    fn everything_stands_and_the_back_is_higher() {
        let o = build(&Design::Steps(stand(&FORMS.map(|f| f.id)))).unwrap();
        assert_eq!(o.refs.len(), FORMS.iter().filter(|f| f.dims[4] > 0.0).count());
        let flat = build(&Design::Steps(Rack {
            step: 0.0,
            ..stand(&FORMS.map(|f| f.id))
        }))
        .unwrap();
        assert!(o.size[2] > flat.size[2]);
    }

    #[test]
    fn short_things_go_in_front() {
        let r = stand(&["medium", "pen", "bit"]);
        let o = build(&Design::Steps(r.clone())).unwrap();
        let y = |o: &crate::Output, row: usize| {
            let r = o.refs.iter().find(|r| r.row == row).unwrap();
            let [lo, hi] = crate::bounds::of(&r.node);
            (lo[1] + hi[1]) / 2.0
        };
        assert!(y(&o, 2) < y(&o, 1) && y(&o, 1) < y(&o, 0));
        let o = build(&Design::Steps(Rack { small_first: false, ..r })).unwrap();
        assert!(y(&o, 0) < y(&o, 1) && y(&o, 1) < y(&o, 2));
    }
}
