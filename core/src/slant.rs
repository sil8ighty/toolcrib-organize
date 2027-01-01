//! Racks of leaning dividers: pliers by their handles, sandpaper, discs,
//! cases and anything else flat enough to stand on edge.

use crate::recipe::*;
use crate::split;
use crate::tools::{Out, Rack, Tag};
use crate::units::both;

impl Rack {
    pub fn slanted(&self) -> Result<Out, String> {
        self.several(Rack::slanted_rack)
    }

    fn slanted_rack(&self) -> Result<Out, String> {
        let (nom, cols) = self.named_table(&[("width", &|_, _| 20.0)])?;
        let ok = |v: f64, lo: f64, hi: f64, or: f64| if v.is_finite() { v.clamp(lo, hi) } else { or };
        let (thick, high, deep) = (
            ok(self.fin, 1.2, 12.0, 3.0),
            ok(self.fin_h, 15.0, 250.0, 60.0),
            ok(self.fin_d, 20.0, 300.0, 90.0),
        );
        let deg = ok(self.lean_deg, 0.0, 45.0, 25.0);
        let (cos, tan) = (deg.to_radians().cos(), deg.to_radians().tan());
        let mut notes = vec![];
        let e = self.edges().most(1.2);
        let margin = e.size() + 2.0;
        let plate = self.ground(3.0);
        // Things lean on the divider at their right. Upright ones need one on
        // the left as well.
        let both_sides = deg < 10.0;
        let step = |i: usize| (cols["width"][i].v + thick) / cos;
        let over = high * tan;
        let lines = self.arrange(&nom, &step);
        let line_w = |l: &[usize]| l.iter().map(|i| step(*i)).sum::<f64>() + if both_sides { thick / cos } else { 0.0 };
        let (along, strip) = self.lettering_strip(&|i| step(i));
        let text = if strip > 0.0 { strip + 2.4 } else { 0.0 };
        let need = |k: usize, a: usize, b: usize| (line_w(&lines[k][a..b]) + over + 2.0 * margin).max(24.0);
        let d0 = lines.len() as f64 * (deep + text) + 6.0 * (lines.len() - 1) as f64 + 2.0 * margin;
        let all = self.pieces(&lines, &need, d0, 0.0);
        let d = all.d;
        if self.sizing {
            return Ok(Out::sized(all.w, d));
        }
        let top = plate + high;
        // Links lie in the plate, which is thinner than they usually are.
        let ys = split::spots(d);
        let at = if self.base.grid() { vec![] } else { split::joints(&all, &ys) };
        self.say_split(&all, at.len(), &mut notes);
        let spare = (d - d0) / (lines.len() + 1) as f64;
        let (mut made, mut labelled) = (vec![], false);
        for (p, piece) in all.list.iter().enumerate() {
            let w = piece.w;
            let (mut feet, mut cuts) = piece.base.build(piece.nx, all.ny, &mut notes);
            feet.push(if self.base.grid() {
                capped(0.0, 0.0, w, d, 3.75, self.base.z0(), plate, e)
            } else {
                cuts.extend(split::sockets(&all, p, &ys, plate + 1.0));
                standing(w, d, 3.75, plate, e, 0.6)
            });
            cuts.extend(self.glued(w, d, &split::doors(&all, p, &ys), &mut notes));
            let mut tags = vec![];
            let mut y = -d / 2.0 + margin + spare;
            for (k, whole) in lines.iter().enumerate() {
                let l = &whole[piece.runs[k].0..piece.runs[k].1];
                if !l.is_empty() {
                    let more = if self.width > 0.0 {
                        ((w - 2.0 * margin - over - line_w(l)) / l.len() as f64).max(0.0)
                    } else {
                        0.0
                    };
                    let mut x = -(line_w(l) + over + more * l.len() as f64) / 2.0;
                    let mut fins = vec![];
                    // Sheared from inside the plate, thick / cos wide on the level.
                    let mut fin = |x: f64| {
                        let (z0, wide) = (plate - 0.5, thick / cos);
                        let foot = x - 0.5 * tan;
                        fins.push(prism(
                            Axis::Y,
                            y + text,
                            deep,
                            Loop::poly(&[[foot, z0], [foot + wide, z0], [x + wide + over, top], [x + over, top]]),
                        ));
                    };
                    if both_sides {
                        fin(x);
                        x += thick / cos;
                    }
                    for &i in l {
                        let clear = cols["width"][i].v / cos + more;
                        if text > 0.0 {
                            tags.push(Tag {
                                text: self.sizes[i].text().to_string(),
                                x: x + clear / 2.0,
                                y: y + strip / 2.0 + 0.6,
                                z: plate,
                                room: if along { strip } else { clear - 1.0 },
                                turn: if along { std::f64::consts::FRAC_PI_2 } else { 0.0 },
                                size: self.label_size,
                            });
                        }
                        x += clear;
                        fin(x);
                        x += thick / cos;
                    }
                    // Seen from the side: rounded top corners, and the notch.
                    let (f, b, r) = (y + text, y + text + deep, (deep * 0.12).min(high * 0.3).min(8.0));
                    let q = r * 0.5f64.sqrt();
                    let side = Loop {
                        start: [f - 1.0, plate - 2.0],
                        segs: vec![
                            Seg::Line([b + 1.0, plate - 2.0]),
                            Seg::Line([b + 1.0, plate + 0.3]),
                            Seg::Line([b, plate + 0.3]),
                            Seg::Line([b, top - r]),
                            Seg::Arc([b - r + q, top - r + q], [b - r, top]),
                            Seg::Line([f + r, top]),
                            Seg::Arc([f + r - q, top - r + q], [f, top - r]),
                            Seg::Line([f, plate + 0.3]),
                            Seg::Line([f - 1.0, plate + 0.3]),
                        ],
                    };
                    let mut fins = Node::Common {
                        a: Box::new(fuse(fins)),
                        b: Box::new(prism(Axis::X, -w, 2.0 * w, side)),
                    };
                    if self.notch {
                        let r = (deep * 0.32).min(high * 0.7);
                        let (c, z) = ((f + b) / 2.0, top + 0.02);
                        let mouth = Loop {
                            start: [c - r, z],
                            segs: vec![
                                Seg::Arc([c, z - r], [c + r, z]),
                                Seg::Line([c + r, z + 5.0]),
                                Seg::Line([c - r, z + 5.0]),
                            ],
                        };
                        fins = cut(fins, vec![prism(Axis::X, -w, 2.0 * w, mouth)]);
                    }
                    feet.push(fins);
                }
                y += text + deep + 6.0 + spare;
            }
            let tags = self.fitting(tags, w - 2.0 * e.size(), &mut notes);
            labelled |= !tags.is_empty();
            made.push((piece.x, format!("Piece {}", p + 1), cut(fuse(feet), cuts), tags));
        }
        if labelled && matches!(self.label_style.as_str(), "raised" | "top") {
            notes.push(info(format!(
                "The names stand on the base, below the dividers. To color them, change filament at {} and back at {}.",
                both(plate),
                both(plate + crate::tools::RAISE)
            )));
        }
        let mut parts = self.pieced(made, &mut notes);
        parts.extend(split::links(&at, plate));
        let rows = self.resolved(&nom, &cols);
        Ok(Out {
            parts,
            refs: vec![],
            rows,
            size: [all.w, d, top],
            top,
            notes,
            swap: None,
            tall: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sizing::Row;
    use crate::{Design, build};

    #[test]
    fn a_long_rack_prints_in_pieces_that_fit() {
        let sizes = (0..14)
            .map(|i| Row {
                size: format!("{i}"),
                ..Row::default()
            })
            .collect();
        let r = Rack {
            sizes,
            split: true,
            bed: [180.0, 180.0],
            ..Rack::default()
        };
        let o = build(&Design::Slant(r)).unwrap();
        let prints: Vec<_> = o.parts.iter().filter(|p| p.role == "print").collect();
        assert!(prints.len() > 1);
        for p in prints {
            let [lo, hi] = crate::bounds::of(&p.node);
            assert!(hi[0] - lo[0] <= 180.0, "{} is {} wide", p.name, hi[0] - lo[0]);
        }
    }

    #[test]
    fn leaning_further_takes_more_width() {
        let w = |lean_deg: f64| {
            let sizes = (0..4)
                .map(|i| Row {
                    size: format!("{i}"),
                    ..Row::default()
                })
                .collect();
            let mut r = Rack {
                sizes,
                lean_deg,
                ..Rack::default()
            };
            r.base.kind = "flat".into();
            build(&Design::Slant(r)).unwrap().size[0]
        };
        assert!(w(40.0) > w(15.0));
    }
}
