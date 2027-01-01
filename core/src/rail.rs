//! A shelf on the wall that tools hang from: screwdrivers and pliers drop into
//! holes, and hammers and wrenches slide into slots from the front.

use crate::colors::mark;
use crate::hand::disc;
use crate::recipe::*;
use crate::split::{self, PAD};
use crate::text;
use crate::tools::{Out, RAISE, Rack, opening};
use crate::units::both;
use serde::Serialize;

/// A usual tool, hanging. The sizes are typical, not any maker's.
#[derive(Serialize)]
pub struct Form {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    /// "round" and "blade" have a round handle above a hole or a slot, and
    /// "pliers" two of them. "hammer" and "wrench" go in from the front.
    pub shape: &'static str,
    /// Across and front to back where it goes through, the same for what
    /// stays on top, and how far it hangs down.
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

pub const FORMS: [Form; 17] = [
    form("precision", "Drivers", "Precision", "round", [3.0, 3.0, 11.0, 11.0, 60.0]),
    form("small", "Drivers", "Small", "round", [4.0, 4.0, 24.0, 24.0, 85.0]),
    form("medium", "Drivers", "Medium", "round", [6.0, 6.0, 30.0, 30.0, 105.0]),
    form("large", "Drivers", "Large", "round", [8.0, 8.0, 36.0, 36.0, 155.0]),
    form("nut", "Drivers", "Nut driver", "round", [13.0, 13.0, 30.0, 30.0, 90.0]),
    form("pliers", "Pliers and blades", "Pliers", "pliers", [20.0, 11.0, 52.0, 14.0, 50.0]),
    form(
        "needle",
        "Pliers and blades",
        "Needle nose",
        "pliers",
        [16.0, 9.0, 50.0, 12.0, 60.0],
    ),
    form("cut", "Pliers and blades", "Side cutters", "pliers", [22.0, 11.0, 52.0, 14.0, 25.0]),
    form("chisel", "Pliers and blades", "Chisel", "blade", [25.0, 5.0, 33.0, 33.0, 130.0]),
    form("file", "Pliers and blades", "File", "blade", [22.0, 6.0, 32.0, 32.0, 200.0]),
    form(
        "hammer",
        "Hammers and wrenches",
        "Hammer",
        "hammer",
        [26.0, 34.0, 125.0, 30.0, 290.0],
    ),
    form(
        "ball",
        "Hammers and wrenches",
        "Ball peen",
        "hammer",
        [24.0, 32.0, 95.0, 28.0, 280.0],
    ),
    form(
        "mallet",
        "Hammers and wrenches",
        "Mallet",
        "hammer",
        [28.0, 34.0, 110.0, 60.0, 260.0],
    ),
    form(
        "wrench_s",
        "Hammers and wrenches",
        "Wrench, small",
        "wrench",
        [9.0, 5.0, 18.0, 7.5, 110.0],
    ),
    form(
        "wrench_m",
        "Hammers and wrenches",
        "Wrench, medium",
        "wrench",
        [13.0, 6.5, 26.0, 10.0, 170.0],
    ),
    form(
        "wrench_l",
        "Hammers and wrenches",
        "Wrench, large",
        "wrench",
        [18.0, 8.0, 36.0, 13.0, 240.0],
    ),
    form(
        "ratchet",
        "Hammers and wrenches",
        "Ratchet",
        "wrench",
        [14.0, 14.0, 34.0, 27.0, 160.0],
    ),
];

/// Wall beside a hole, and in front of one.
const ARM: f64 = 4.0;
const FRONT: f64 = 6.0;
/// How far heads sit below the top, so a bump can't slide them off.
const NEST: f64 = 2.5;
/// From the back plate to whatever stays on top.
const OFF: f64 = 2.0;

struct Hung {
    form: &'static Form,
    /// The opening, with its clearance.
    w: f64,
    d: f64,
    /// What stays on top.
    tw: f64,
    td: f64,
    open: bool,
}

impl Rack {
    pub fn railed(&self) -> Result<Out, String> {
        self.several(Rack::tool_rail)
    }

    fn tool_rail(&self) -> Result<Out, String> {
        let form = |i: usize| FORMS.iter().find(|f| f.id == self.sizes[i].form).unwrap_or(&FORMS[2]);
        let f = |i: usize, k: usize| form(i).dims[k];
        let round = |i: usize| form(i).shape == "round";
        let (nom, cols) = self.named_table(&[
            ("across", &|i, _| f(i, 0)),
            ("deep", &|i, c| if round(i) { c["across"][i].v } else { f(i, 1) }),
            ("top_w", &|i, _| f(i, 2)),
            ("top_d", &|i, c| if f(i, 2) == f(i, 3) { c["top_w"][i].v } else { f(i, 3) }),
            ("long", &|i, _| f(i, 4)),
        ])?;
        let v = |k: &str, i: usize| cols[k][i].v;
        let mut notes = vec![];
        let guessed: Vec<usize> = (0..nom.len())
            .filter(|i| {
                ["across", "top_w"]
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
        let fit = if self.fit.is_finite() { self.fit.clamp(0.0, 5.0) } else { 1.0 };
        let all: Vec<Hung> = (0..nom.len())
            .map(|i| Hung {
                form: form(i),
                w: v("across", i) + fit,
                d: if round(i) { v("across", i) } else { v("deep", i) } + fit,
                tw: v("top_w", i),
                // A round handle is as deep as it is wide.
                td: if matches!(form(i).shape, "round" | "blade") {
                    v("top_w", i)
                } else {
                    v("top_d", i)
                },
                open: matches!(form(i).shape, "hammer" | "wrench"),
            })
            .collect();
        // Corners no rounder than the clearance lets a square blade past.
        let corner = |most: f64| (fit * 1.7).clamp(0.3, 1.6).min(most);
        let falls: Vec<usize> = (0..nom.len()).filter(|i| all[*i].tw < all[*i].w + 1.0).collect();
        if !falls.is_empty() {
            let names: Vec<&str> = falls.iter().take(6).map(|i| self.sizes[*i].text()).collect();
            notes.push(Note {
                level: "warn",
                text: format!(
                    "The top is no wider than the opening, so these would drop through: {}.",
                    names.join(", ")
                ),
                rows: falls,
            });
        }

        let e = self.edges();
        let gap = self.gap.max(1.0);
        let edge = 3f64.max(2.0 * e.size() + 0.8);
        let cell = |i: usize| all[i].tw.max(all[i].w + 2.0 * ARM);
        // One row: a second one would hang into the first.
        let one = Rack {
            lines: 1,
            by_group: false,
            ..self.clone()
        };
        let lines = one.arrange(&nom, &cell);
        let line_w = |l: &[usize]| l.iter().map(|i| cell(*i)).sum::<f64>() + gap * l.len().saturating_sub(1) as f64;
        // The back plate reaches this far into the shelf.
        let lap = (e.size() + 0.4).max(0.8);
        let mid = lap + all.iter().map(|t| (t.td / 2.0 + OFF).max(t.d / 2.0 + ARM)).fold(0.0, f64::max);
        let front = all
            .iter()
            .map(|t| {
                if t.open {
                    t.td.max(t.d) / 2.0 + 1.5 + 3.5
                } else {
                    t.d / 2.0 + FRONT
                }
            })
            .fold(0.0, f64::max);
        let need = |k: usize, a: usize, b: usize| (line_w(&lines[k][a..b]) + 2.0 * edge).max(30.0);
        let pieces = one.pieces(&lines, &need, mid + front, PAD);
        let (w, d) = (pieces.w, pieces.d);
        if self.sizing {
            return Ok(Out::sized(w, d));
        }
        let letters = self.label_style != "none";
        let mut thick = if self.seat.is_finite() { self.seat.clamp(8.0, 40.0) } else { 14.0 };
        if letters {
            thick = thick.max((self.label_size + e.size() + 3.0).min(40.0));
        }
        let (ys, link) = (split::spots(d), (thick * 0.6).clamp(2.4, 6.0));
        let at = split::joints(&pieces, &ys);
        self.say_split(&pieces, at.len(), &mut notes);
        let cy = d / 2.0 - mid;
        let (mut parts, mut refs, mut left_off, mut small) = (vec![], vec![], false, false);
        for (p, piece) in pieces.list.iter().enumerate() {
            let w = piece.w;
            let l = &lines[0][piece.runs[0].0..piece.runs[0].1];
            let more = if self.width > 0.0 {
                ((w - 2.0 * edge - 2.0 * piece.shift.abs() - line_w(l)) / l.len() as f64).max(0.0)
            } else {
                0.0
            };
            let mut cuts = split::sockets(&pieces, p, &ys, link + 0.3);
            let (mut up, mut down) = (vec![], vec![]);
            let mut x = piece.shift - (line_w(l) + more * (l.len() - 1) as f64) / 2.0;
            // Right side of the opening before this one, for letters beside a slot.
            let mut free = -w / 2.0 + 2.5;
            for &i in l {
                let t = &all[i];
                let cx = x + cell(i) / 2.0;
                let top = if t.open { thick - NEST } else { thick };
                let rim = e.most(1.2);
                if t.form.shape == "round" {
                    cuts.push(opening(cx, cy, -1.0, thick, &|_| t.w / 2.0, rim));
                } else if t.open {
                    let (h, back, r) = (t.w / 2.0, cy + t.d / 2.0, corner(t.w / 2.0 - 0.1));
                    let q = r * (1.0 - 0.5f64.sqrt());
                    cuts.push(prism(
                        Axis::Z,
                        -1.0,
                        thick + 2.0,
                        Loop {
                            start: [cx - h, -d / 2.0 - 1.0],
                            segs: vec![
                                Seg::Line([cx + h, -d / 2.0 - 1.0]),
                                Seg::Line([cx + h, back - r]),
                                Seg::Arc([cx + h - q, back - q], [cx + h - r, back]),
                                Seg::Line([cx - h + r, back]),
                                Seg::Arc([cx - h + q, back - q], [cx - h, back - r]),
                            ],
                        },
                    ));
                    // The seat stays inside this tool's own share of the shelf.
                    let sw = (t.tw + 3.0).min(cell(i) + gap - 1.0);
                    cuts.push(slab(cx, cy, sw, t.td + 3.0, 2.0, top, NEST + 1.0));
                } else {
                    let (m, r) = (rim.size(), corner(t.d.min(t.w) / 2.0 - 0.1));
                    let mut secs = vec![sec(t.w, t.d, r, -1.0), sec(t.w, t.d, r, thick - m)];
                    if m > 0.0 {
                        secs.push(sec(t.w + 2.0 * m + 2.0, t.d + 2.0 * m + 2.0, r + m + 1.0, thick + 1.0));
                    } else {
                        secs[1].z = thick + 1.0;
                    }
                    cuts.push(Node::Stack { x: cx, y: cy, secs });
                }
                refs.push(Reference {
                    name: self.sizes[i].text().to_string(),
                    row: i,
                    node: hung(t, v("across", i), v("deep", i), v("long", i), piece.x + cx, cy, top + 0.05),
                });
                if letters {
                    // Beside a slot, since there is nothing in front of it.
                    let room = if t.open { cx - t.w / 2.0 - 1.5 - free } else { cell(i) + (gap - 1.0).min(2.0 * (edge - e.size() - 0.6)) };
                    let high = thick - e.size() - 1.4;
                    let s = self.sizes[i].text();
                    let wide = text::width(&self.font, s, self.label_size).max(0.01);
                    let size = self.label_size.min(self.label_size * room / wide).min(high);
                    if size < 1.5 {
                        left_off = true;
                    } else if let Some(g) = text::layout(&self.font, s, size) {
                        small |= size < 3.0;
                        let lx = if t.open { cx - t.w / 2.0 - 1.5 - g.width / 2.0 } else { cx };
                        let z = (0.6 + thick - e.size()) / 2.0;
                        // Out of the front, reading left to right.
                        let on = |from: f64, h: f64| Node::Place {
                            item: Box::new(g.solid(0.0, 0.0, from, h)),
                            m: [1.0, 0.0, 0.0, lx, 0.0, 0.0, -1.0, -d / 2.0, 0.0, 1.0, 0.0, z],
                        };
                        match self.label_style.as_str() {
                            "engraved" => down.push(mark("text", on(-RAISE, 1.1))),
                            "inlay" => {
                                down.push(on(-RAISE, 1.1));
                                up.push(on(-RAISE, RAISE));
                            }
                            "top" => up.push(on(0.0, RAISE)),
                            _ => up.push(mark("text", on(-0.3, RAISE + 0.3))),
                        }
                    }
                }
                free = if t.open { cx + t.w / 2.0 + 1.0 } else { x + cell(i) + gap / 2.0 };
                x += cell(i) + gap + more;
            }
            cuts.extend(down);
            let mut body = cut(standing(w, d, 3.75, thick, e, 0.6), cuts);
            let apart = matches!(self.label_style.as_str(), "inlay" | "top");
            let part = |name: String, role: &'static str, node: Node| Part {
                name,
                role,
                count: 1,
                copies: vec![],
                node: if piece.x == 0.0 { node } else { node.across(piece.x) },
                zone: "",
                color: None,
                bed: None,
                motion: None,
            };
            if !apart && !up.is_empty() {
                up.insert(0, body);
                body = fuse(std::mem::take(&mut up));
            }
            let many = pieces.list.len() > 1;
            parts.push(part(if many { format!("Piece {}", p + 1) } else { "Rail".into() }, "print", body));
            if !up.is_empty() {
                parts.push(part(
                    if many {
                        format!("Labels, piece {}", p + 1)
                    } else {
                        "Labels".into()
                    },
                    "label",
                    fuse(up),
                ));
            }
        }
        if left_off {
            notes.push(warn("Some labels had no room and were left off. Shorten them or widen the gap."));
        }
        if small {
            notes.push(warn(
                "Some labels are under 3 mm tall, which rarely prints cleanly. Widen the gap or shorten the text.",
            ));
        }
        if parts.iter().any(|p: &Part| p.role == "label") {
            notes.push(info("The names are on the front, so a second color needs a printer that changes filament by itself. Raised works with one color."));
        }
        let long = (0..nom.len()).map(|i| v("long", i)).fold(0.0, f64::max);
        notes.push(info(format!("Leave {} free below it for the longest tool.", both(long.ceil()))));
        parts.extend(split::links(&at, link));
        let out = if letters
            && matches!(self.label_style.as_str(), "raised" | "top")
            && parts.iter().any(|p| crate::bounds::of(&p.node)[0][1] < -d / 2.0 - 0.1)
        {
            RAISE
        } else {
            0.0
        };
        let rows = self.resolved(&nom, &cols);
        Ok(Out {
            parts,
            refs,
            rows,
            size: [w, d + out, thick],
            top: thick,
            notes,
            swap: None,
            tall: None,
        })
    }
}

/// The tool in its place, resting at height `z`.
fn hung(t: &Hung, across: f64, deep: f64, long: f64, x: f64, y: f64, z: f64) -> Node {
    let (r, tr) = (across / 2.0, t.tw / 2.0);
    let blade = || bar(x - r, y - deep / 2.0, z - long, x + r, y + deep / 2.0, z + 1.0);
    let lens = |at: f64, r: f64, thick: f64| prism(Axis::Y, y - thick / 2.0, thick, disc(x, at, r));
    match t.form.shape {
        "round" => fuse(vec![cyl(x, y, z - long, r, long + 1.0), cyl(x, y, z, tr, 85f64.max(tr))]),
        "blade" => fuse(vec![blade(), cyl(x, y, z, tr, 105.0)]),
        "pliers" => {
            // Two handles that spread from the joint.
            let grip = |on: f64| {
                let mut p = vec![
                    [0.0, 0.0],
                    [r + 1.0, 0.0],
                    [tr, 32.0],
                    [tr, 95.0],
                    [(tr - 9.0).max(1.0), 95.0],
                    [(tr - 10.0).max(1.0), 34.0],
                    [0.0, 14.0],
                ];
                p.iter_mut().for_each(|p| *p = [x + on * p[0], z + p[1]]);
                if on < 0.0 {
                    p.reverse();
                }
                prism(Axis::Y, y - t.td / 2.0, t.td, Loop::poly(&p))
            };
            fuse(vec![blade(), grip(1.0), grip(-1.0)])
        }
        "hammer" => fuse(vec![
            blade(),
            slab(x, y, t.tw, t.td, (t.td.min(t.tw) * 0.2).min(5.0), z, t.td.max(20.0)),
        ]),
        // A wrench or ratchet: a round head above a flat shank.
        _ => fuse(vec![
            bar(x - r, y - deep / 2.0, z - long, x + r, y + deep / 2.0, z + tr),
            lens(z + tr, tr, t.td),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sizing::{Pin, Row};
    use crate::{Design, bounds, build};

    fn rail(forms: &[&str]) -> Rack {
        let sizes = forms
            .iter()
            .map(|f| Row {
                size: "10".into(),
                form: f.to_string(),
                ..Row::default()
            })
            .collect();
        Rack {
            sizes,
            fit: 1.0,
            ..Rack::default()
        }
    }

    #[test]
    fn every_tool_goes_on_a_rail_that_hangs_on_the_wall() {
        let r = rail(&FORMS.map(|f| f.id));
        let o = build(&Design::Rail(r)).unwrap();
        assert_eq!(o.refs.len(), FORMS.len());
        assert!(o.notes.iter().any(|n| n.text.contains("countersunk")));
        assert!(!o.notes.iter().any(|n| n.level == "warn"), "{:?}", o.notes);
    }

    #[test]
    fn a_tool_that_would_drop_through_is_said() {
        let mut r = rail(&["small"]);
        r.sizes[0].pins.insert("across".into(), Pin { v: 30.0, published: false });
        assert!(
            build(&Design::Rail(r))
                .unwrap()
                .notes
                .iter()
                .any(|n| n.text.contains("drop through"))
        );
    }

    #[test]
    fn a_long_rail_prints_in_pieces_that_fit() {
        let r = Rack {
            split: true,
            bed: [180.0, 180.0],
            ..rail(&["hammer", "hammer", "pliers", "medium", "mallet"])
        };
        let o = build(&Design::Rail(r)).unwrap();
        let prints: Vec<_> = o.parts.iter().filter(|p| p.role == "print").collect();
        assert!(prints.len() > 1);
        for p in prints {
            let [lo, hi] = bounds::of(&p.node);
            assert!(hi[0] - lo[0] <= 180.0);
        }
    }
}
