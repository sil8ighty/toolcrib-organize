//! Sections in colors of their own. Letters, patterns and pulls are marked
//! where they are made. A marked section that has a color becomes a part that
//! fills its exact place on the body. Without a color the mark changes nothing.

use crate::bounds::{self, Box3};
use crate::recipe::*;
use crate::units::both;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Every section, in the order they are listed.
pub const ZONES: [&str; 15] = [
    "body", "base", "rim", "lid", "text", "pattern", "drawer", "pull", "bucket", "latch", "divider", "card", "plate", "link", "hook",
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Colors {
    /// "#rrggbb" by section. One that isn't here looks like the body.
    pub colors: BTreeMap<String, String>,
    /// How far up from the bottom the base's color goes, or 0 for the usual.
    pub base_h: f64,
}

/// Names a section, so it can have a color.
pub fn mark(zone: &'static str, item: Node) -> Node {
    Node::Mark {
        zone,
        item: Box::new(item),
    }
}

/// The section a part belongs to when it doesn't say.
fn usual(p: &Part) -> &'static str {
    match p.role {
        "rim" => "rim",
        "label" => "text",
        "divider" => "divider",
        "lid" => "lid",
        "card" => "card",
        "plate" => "plate",
        "part" if p.name == crate::wall::HOOK => "hook",
        "part" => "link",
        _ => "body",
    }
}

fn meet(a: Box3, b: Box3) -> bool {
    (0..3).all(|i| a[0][i] < b[1][i] - 1e-6 && b[0][i] < a[1][i] - 1e-6)
}

/// A solid without the ones here that could touch it.
fn less(n: Node, tools: &[&Node]) -> Node {
    let b = bounds::of(&n);
    cut(n, tools.iter().filter(|t| meet(bounds::of(t), b)).map(|t| (*t).clone()).collect())
}

/// The bodies that could reach into this box.
fn near(n: &Node, b: Box3) -> Node {
    match n {
        Node::Fuse { items } => {
            let some: Vec<Node> = items.iter().filter(|i| meet(bounds::of(i), b)).cloned().collect();
            if some.is_empty() { n.clone() } else { fuse(some) }
        }
        _ => n.clone(),
    }
}

/// Takes the colored sections out of a recipe.
struct Split<'a> {
    colors: &'a Colors,
    /// Every section that was marked, with a color or not.
    seen: BTreeSet<&'static str>,
    /// Whether a groove or sunk letter was filled.
    sunk: bool,
}

type Piece = (&'static str, Node);

impl Split<'_> {
    fn on(&self, zone: &str) -> bool {
        self.colors.colors.contains_key(zone)
    }

    /// The same recipe with no marks left in it.
    fn plain(&mut self, n: Node) -> Node {
        match n {
            Node::Mark { zone, item } => {
                self.seen.insert(zone);
                self.plain(*item)
            }
            _ => {
                let none = Colors::default();
                let mut s = Split {
                    colors: &none,
                    seen: std::mem::take(&mut self.seen),
                    sunk: false,
                };
                let n = s.pull(n, &mut vec![]);
                self.seen = s.seen;
                n
            }
        }
    }

    /// The body that is left, with its colored sections added to `out`.
    fn pull(&mut self, n: Node, out: &mut Vec<Piece>) -> Node {
        match n {
            Node::Mark { .. } => self.plain(n),
            Node::Cut { base, tools } => {
                let mut own = vec![];
                let base = self.pull(*base, &mut own);
                let tools: Vec<(Option<&'static str>, Node)> = tools
                    .into_iter()
                    .map(|t| {
                        let zone = if let Node::Mark { zone, .. } = &t {
                            Some(*zone).filter(|z| self.on(z))
                        } else {
                            None
                        };
                        (zone, self.plain(t))
                    })
                    .collect();
                // What was cut is filled back in, up to where the body was.
                let mut zones: Vec<&'static str> = vec![];
                for zone in tools.iter().filter_map(|t| t.0) {
                    if !zones.contains(&zone) {
                        zones.push(zone);
                    }
                }
                self.sunk |= zones.iter().any(|z| matches!(*z, "text" | "pattern"));
                for (k, zone) in zones.iter().enumerate() {
                    let fill: Vec<Node> = tools.iter().filter(|t| t.0 == Some(*zone)).map(|t| t.1.clone()).collect();
                    let others: Vec<&Node> = tools
                        .iter()
                        .filter(|t| {
                            t.0.is_none_or(|z| zones[..k].contains(&z)) && fill.iter().any(|f| meet(bounds::of(&t.1), bounds::of(f)))
                        })
                        .map(|t| &t.1)
                        .collect();
                    let all = fill.iter().fold(bounds::EMPTY, |b, f| bounds::join(b, bounds::of(f)));
                    out.push((
                        zone,
                        less(
                            Node::Common {
                                a: Box::new(near(&base, all)),
                                b: Box::new(fuse(fill)),
                            },
                            &others,
                        ),
                    ));
                }
                let all: Vec<&Node> = tools.iter().map(|t| &t.1).collect();
                out.extend(own.into_iter().map(|(z, n)| (z, less(n, &all))));
                Node::Cut {
                    base: Box::new(base),
                    tools: tools.into_iter().map(|t| t.1).collect(),
                }
            }
            Node::Fuse { items } => {
                let mut made: Vec<(Option<&'static str>, Node, Vec<Piece>)> = vec![];
                for i in items {
                    let mut own = vec![];
                    let zone = if let Node::Mark { zone, .. } = &i {
                        Some(*zone).filter(|z| self.on(z))
                    } else {
                        None
                    };
                    let n = self.pull(i, &mut own);
                    made.push((zone, n, own));
                }
                // With nothing else to stand on, it is the body itself.
                if made.iter().all(|m| m.0.is_some()) {
                    made.iter_mut().for_each(|m| m.0 = None);
                }
                // What overlaps stays with the body. Pieces of one section go together, so the body is only taken off once.
                let body: Vec<&Node> = made.iter().filter(|m| m.0.is_none()).map(|m| &m.1).collect();
                for zone in ZONES {
                    let all: Vec<Node> = made.iter().filter(|m| m.0 == Some(zone)).map(|m| m.1.clone()).collect();
                    if !all.is_empty() {
                        out.push((zone, less(fuse(all), &body)));
                    }
                }
                for (k, m) in made.iter().enumerate().filter(|(_, m)| !m.2.is_empty()) {
                    let others: Vec<&Node> = made
                        .iter()
                        .enumerate()
                        .filter(|(j, m)| *j != k && m.0.is_none())
                        .map(|(_, m)| &m.1)
                        .collect();
                    out.extend(m.2.iter().map(|(z, n)| (*z, less(n.clone(), &others))));
                }
                fuse(made.into_iter().filter(|m| m.0.is_none()).map(|m| m.1).collect())
            }
            Node::Common { a, b } => {
                let mut own = vec![];
                let a = self.pull(*a, &mut own);
                let b = self.plain(*b);
                out.extend(own.into_iter().map(|(z, n)| {
                    (
                        z,
                        Node::Common {
                            a: Box::new(n),
                            b: Box::new(b.clone()),
                        },
                    )
                }));
                Node::Common {
                    a: Box::new(a),
                    b: Box::new(b),
                }
            }
            Node::At { item, at } => {
                let mut own = vec![];
                let item = Box::new(self.pull(*item, &mut own));
                out.extend(own.into_iter().map(|(z, n)| {
                    (
                        z,
                        Node::At {
                            item: Box::new(n),
                            at: at.clone(),
                        },
                    )
                }));
                Node::At { item, at }
            }
            Node::Place { item, m } => {
                let mut own = vec![];
                let item = Box::new(self.pull(*item, &mut own));
                out.extend(own.into_iter().map(|(z, n)| (z, Node::Place { item: Box::new(n), m })));
                Node::Place { item, m }
            }
            leaf => leaf,
        }
    }
}

fn title(zone: &str) -> &'static str {
    match zone {
        "text" => "Text",
        "pattern" => "Pattern",
        "pull" => "Pull",
        _ => "Color",
    }
}

impl Colors {
    /// Takes the marks out of every part, and puts each colored section in a
    /// part of its own after the body it belongs to. Returns all it found.
    pub fn split(&self, parts: &mut Vec<Part>, notes: &mut Vec<Note>) -> BTreeSet<&'static str> {
        let mut s = Split {
            colors: self,
            seen: BTreeSet::new(),
            sunk: false,
        };
        let many = parts.iter().filter(|p| p.role != "label").count() > 1;
        let mut out: Vec<Part> = vec![];
        for mut p in std::mem::take(parts) {
            if p.zone.is_empty() {
                p.zone = usual(&p);
            }
            let mut own = vec![];
            p.node = s.pull(p.node, &mut own);
            let host = p.clone();
            out.push(p);
            let mut zones: BTreeMap<usize, Vec<Node>> = BTreeMap::new();
            for (z, n) in own {
                zones.entry(ZONES.iter().position(|o| *o == z).unwrap_or(0)).or_default().push(n);
            }
            for (z, nodes) in zones {
                let zone = ZONES[z];
                out.push(Part {
                    name: if many {
                        format!("{}, {}", title(zone), host.name.to_lowercase())
                    } else {
                        title(zone).into()
                    },
                    role: if zone == "text" { "label" } else { "rim" },
                    zone,
                    node: fuse(nodes),
                    ..host.clone()
                });
            }
        }
        *parts = out;
        if s.sunk {
            notes.push(info("Colored text and patterns are level with the surface. They share layers with the body, so they need a printer that changes filament by itself."));
        }
        let mut seen = s.seen;
        seen.extend(parts.iter().map(|p| p.zone));
        seen
    }

    /// Splits the bodies near the bottom, when the base has a color. `usual` is
    /// how far up it goes unless asked. Returns where the color ends.
    pub fn stand(&self, parts: &mut Vec<Part>, usual: f64, top: f64, notes: &mut Vec<Note>) -> Option<f64> {
        if !self.colors.contains_key("base") {
            return None;
        }
        let asked = if self.base_h.is_finite() && self.base_h > 0.0 {
            self.base_h
        } else {
            usual
        };
        let z = asked.min(top - 1.0).max(0.4);
        let many = parts.iter().filter(|p| p.zone == "body").count() > 1;
        let mut any = false;
        for k in (0..parts.len()).rev() {
            let [lo, hi] = bounds::of(&parts[k].node);
            if parts[k].zone != "body" || lo[2] > z - 0.2 || hi[2] < z + 0.2 {
                continue;
            }
            any = true;
            let half = |z0: f64, z1: f64| Node::Common {
                a: Box::new(parts[k].node.clone()),
                b: Box::new(bar(-2000.0, -2000.0, z0, 2000.0, 2000.0, z1)),
            };
            let (under, over) = (half(lo[2] - 10.0, z), half(z, hi[2] + 10.0));
            let base = Part {
                name: if many {
                    format!("Base, {}", parts[k].name.to_lowercase())
                } else {
                    "Base color".into()
                },
                role: "rim",
                zone: "base",
                node: under,
                ..parts[k].clone()
            };
            // Printed on another side, there is no one layer where it changes.
            if parts[k].bed.is_none() {
                notes.push(info(format!("To color the base, change filament once, at {}.", both(z))));
            }
            parts[k].node = over;
            parts.insert(k + 1, base);
        }
        any.then_some(z)
    }
}

/// Sections found, in the order they are listed.
pub fn sorted(seen: &BTreeSet<&'static str>) -> Vec<&'static str> {
    ZONES.iter().copied().filter(|z| seen.contains(z)).collect()
}

#[cfg(test)]
mod tests {
    use crate::{Design, bin::Bin, boxes::Boxed, build, sizing::Row, tools::Rack};
    use std::collections::BTreeMap;

    fn of(zones: &[&str]) -> BTreeMap<String, String> {
        zones.iter().map(|z| (z.to_string(), "#ff0000".to_string())).collect()
    }

    #[test]
    fn a_section_is_apart_only_when_it_has_a_color() {
        let mut b = Bin {
            front: "M4".into(),
            lid: "flat".into(),
            lid_text: "M4".into(),
            ..Bin::default()
        };
        b.texture.kind = "ribs".into();
        let plain = build(&Design::Bin(Box::new(b.clone()))).unwrap();
        assert!(plain.parts.iter().all(|p| p.role != "label" && p.role != "rim"));
        for z in ["body", "base", "rim", "lid", "text", "pattern"] {
            assert!(plain.zones.contains(&z), "{z}");
        }
        b.paint.colors = of(&["body", "lid", "text", "pattern", "base"]);
        let o = build(&Design::Bin(Box::new(b))).unwrap();
        let zones: Vec<&str> = o.parts.iter().map(|p| p.zone).collect();
        assert_eq!(zones, ["body", "base", "text", "pattern", "lid", "text"]);
        assert_eq!(o.zones, plain.zones);
        assert_eq!(o.base, Some(4.75));
        // No mark is left for an engine to trip on.
        assert!(!serde_json::to_string(&o.parts).unwrap().contains("mark"));
    }

    #[test]
    fn colored_letters_keep_one_filament_change() {
        let sizes = ["8", "10", "13"]
            .map(|s| Row {
                size: s.into(),
                ..Row::default()
            })
            .to_vec();
        let mut r = Rack {
            sizes,
            paint: Default::default(),
            ..Rack::default()
        };
        let plain = build(&Design::Socket(r.clone())).unwrap();
        assert_eq!(plain.parts.len(), 1);
        r.paint.colors = of(&["text"]);
        let o = build(&Design::Socket(r)).unwrap();
        assert!(o.swap.is_some() && o.parts[1].zone == "text");
        assert!((o.size[2] - plain.size[2]).abs() < 1e-9);
    }

    #[test]
    fn a_case_is_a_base_and_a_lid() {
        let o = build(&Design::Box(Boxed {
            shape: "case".into(),
            ..Boxed::default()
        }))
        .unwrap();
        assert!(!o.zones.contains(&"base") && o.zones.contains(&"lid") && o.zones.contains(&"latch"));
    }
}
