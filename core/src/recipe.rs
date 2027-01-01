//! A build recipe. The CAD engine and the preview engine both read the same
//! recipe, so their volumes can be compared before anything is exported.

use serde::Serialize;

pub type P2 = [f64; 2];

/// Curve pieces of a profile, each starting where the last one ended.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Seg {
    Line(P2),
    /// Point on the arc, then its end.
    Arc(P2, P2),
}

#[derive(Clone, Debug, Serialize)]
pub struct Loop {
    pub start: P2,
    pub segs: Vec<Seg>,
}

impl Loop {
    pub fn poly(pts: &[P2]) -> Loop {
        Loop {
            start: pts[0],
            segs: pts[1..].iter().map(|p| Seg::Line(*p)).collect(),
        }
    }
    pub fn moved(self, by: P2) -> Loop {
        let m = |p: P2| [p[0] + by[0], p[1] + by[1]];
        let segs = self.segs.into_iter().map(|s| match s {
            Seg::Line(p) => Seg::Line(m(p)),
            Seg::Arc(a, b) => Seg::Arc(m(a), m(b)),
        });
        Loop { start: m(self.start), segs: segs.collect() }
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    X,
    Y,
    Z,
}

/// A rounded rectangle at height z, for stacked sections.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Section {
    pub w: f64,
    pub d: f64,
    pub r: f64,
    pub z: f64,
}

pub fn sec(w: f64, d: f64, r: f64, z: f64) -> Section {
    Section { w, d, r, z }
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "op", rename_all = "lowercase")]
pub enum Node {
    /// Straight-sided solid through rounded rectangles.
    Stack {
        x: f64,
        y: f64,
        secs: Vec<Section>,
    },
    /// Straight-sided solid through outlines that match piece for piece.
    Loft {
        secs: Vec<(f64, Loop)>,
    },
    /// Upright rounded box whose bottom edge is also rounded.
    Pocket {
        x: f64,
        y: f64,
        z: f64,
        w: f64,
        d: f64,
        h: f64,
        r: f64,
        rb: f64,
    },
    /// Cylinder or cone standing on z.
    Cone {
        x: f64,
        y: f64,
        z: f64,
        r1: f64,
        r2: f64,
        h: f64,
    },
    /// Profile swept along an axis. Loops after the first are holes.
    /// X uses (y, z), Y uses (x, z), Z uses (x, y).
    Prism {
        axis: Axis,
        at: f64,
        h: f64,
        loops: Vec<Loop>,
    },
    /// Closed (radius, z) outline turned about the upright axis at x, y.
    Turn {
        x: f64,
        y: f64,
        outline: Loop,
    },
    /// Cuts the inside edge of a rounded rectangle opening to a curve of
    /// radius e that ends at height z, and clears 1 mm above it.
    Flare {
        x: f64,
        y: f64,
        z: f64,
        w: f64,
        d: f64,
        r: f64,
        e: f64,
    },
    /// What a right-handed thread takes out of a cylinder of radius r about x, y,
    /// level at both ends. The root is outside r for a nut and inside for a bolt.
    Thread {
        x: f64,
        y: f64,
        z: f64,
        h: f64,
        r: f64,
        root: f64,
        /// Half the groove's width at r, and at the root.
        wide: f64,
        narrow: f64,
        pitch: f64,
        /// Height of the groove's middle where it faces +x.
        at: f64,
    },
    Fuse {
        items: Vec<Node>,
    },
    Cut {
        base: Box<Node>,
        tools: Vec<Node>,
    },
    Common {
        a: Box<Node>,
        b: Box<Node>,
    },
    /// The same item in several places.
    At {
        item: Box<Node>,
        at: Vec<[f64; 3]>,
    },
    /// Row-major 3x4 placement.
    Place {
        item: Box<Node>,
        m: [f64; 12],
    },
    /// A section that can have its own color. See colors.rs, which takes these
    /// out again before a recipe is handed on.
    #[serde(skip)]
    Mark {
        zone: &'static str,
        item: Box<Node>,
    },
}

pub fn cyl(x: f64, y: f64, z: f64, r: f64, h: f64) -> Node {
    Node::Cone { x, y, z, r1: r, r2: r, h }
}
pub fn slab(x: f64, y: f64, w: f64, d: f64, r: f64, z: f64, h: f64) -> Node {
    Node::Stack {
        x,
        y,
        secs: vec![sec(w, d, r, z), sec(w, d, r, z + h)],
    }
}
pub fn prism(axis: Axis, at: f64, h: f64, l: Loop) -> Node {
    Node::Prism {
        axis,
        at,
        h,
        loops: vec![l],
    }
}
pub fn bar(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64) -> Node {
    prism(Axis::Z, z0, z1 - z0, Loop::poly(&[[x0, y0], [x1, y0], [x1, y1], [x0, y1]]))
}
pub fn fuse(mut items: Vec<Node>) -> Node {
    if items.len() == 1 { items.remove(0) } else { Node::Fuse { items } }
}
pub fn cut(base: Node, tools: Vec<Node>) -> Node {
    if tools.is_empty() {
        base
    } else {
        Node::Cut {
            base: Box::new(base),
            tools,
        }
    }
}

/// How outside edges are finished.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    Sharp,
    Chamfer(f64),
    Round(f64),
}

impl Edge {
    pub fn parse(style: &str, size: f64) -> Edge {
        let size = if size.is_finite() { size.clamp(0.0, 3.0) } else { 0.0 };
        match style {
            _ if size < 0.05 => Edge::Sharp,
            "chamfer" => Edge::Chamfer(size),
            "round" => Edge::Round(size),
            _ => Edge::Sharp,
        }
    }
    pub fn size(self) -> f64 {
        match self {
            Edge::Sharp => 0.0,
            Edge::Chamfer(e) | Edge::Round(e) => e,
        }
    }
    /// The same finish, held to what a thin wall can take.
    pub fn most(self, limit: f64) -> Edge {
        let e = self.size().min(limit);
        match self {
            _ if e < 0.05 => Edge::Sharp,
            Edge::Sharp => Edge::Sharp,
            Edge::Chamfer(_) => Edge::Chamfer(e),
            Edge::Round(_) => Edge::Round(e),
        }
    }
}

/// Upright rounded block with its top edge finished.
#[allow(clippy::too_many_arguments)]
pub fn capped(x: f64, y: f64, w: f64, d: f64, r: f64, z0: f64, z1: f64, edge: Edge) -> Node {
    let r = r.min(w.min(d) / 2.0 - 0.01);
    let edge = edge.most((r - 0.05).min(z1 - z0 - 0.1));
    match edge {
        Edge::Sharp => slab(x, y, w, d, r, z0, z1 - z0),
        Edge::Chamfer(e) => Node::Stack {
            x,
            y,
            secs: vec![sec(w, d, r, z0), sec(w, d, r, z1 - e), sec(w - 2.0 * e, d - 2.0 * e, r - e, z1)],
        },
        // The same shape as a bin's cavity, turned over.
        Edge::Round(e) => Node::Place {
            item: Box::new(Node::Pocket {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w,
                d,
                h: z1 - z0,
                r,
                rb: e,
            }),
            m: [1.0, 0.0, 0.0, x, 0.0, -1.0, 0.0, y, 0.0, 0.0, -1.0, z1],
        },
    }
}

/// A block that stands on the bed, so its bottom edge is eased too.
pub fn standing(w: f64, d: f64, r: f64, z1: f64, edge: Edge, most: f64) -> Node {
    // A small chamfer prints well at the bed. A round there would hang.
    let c = edge.size().min(0.6).min(z1 * 0.2).min(most);
    if c < 0.05 {
        return slab(0.0, 0.0, w, d, r, 0.0, z1);
    }
    let low = |to: f64| Node::Stack {
        x: 0.0,
        y: 0.0,
        secs: vec![sec(w - 2.0 * c, d - 2.0 * c, r - c, 0.0), sec(w, d, r, c), sec(w, d, r, to)],
    };
    let mid = (c + z1 - edge.most(z1 - c - 0.2).size()) / 2.0;
    fuse(vec![low(mid), capped(0.0, 0.0, w, d, r, mid, z1, edge.most(z1 - c - 0.2))])
}

#[derive(Clone, Debug, Serialize)]
pub struct Part {
    pub name: String,
    /// "print", "rim", "label", "divider", "lid", "card", "plate" or "part"
    pub role: &'static str,
    /// How many to print.
    pub count: usize,
    /// Where the other copies go, relative to the first.
    pub copies: Vec<[f64; 3]>,
    pub node: Node,
    /// Which section it is, from `ZONES` in colors.rs. Empty for the usual one.
    pub zone: &'static str,
    /// Its own color, when the user picked one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Row-major turn that puts it on the print bed, when its role doesn't say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bed: Option<[f64; 9]>,
    /// How it moves when the box is opened.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motion: Option<Motion>,
}

/// A turn about an axis through `at`, in degrees, with a climb along z. Along
/// Y it is a slide instead: `rise` goes back, and nothing turns.
#[derive(Clone, Debug, Serialize)]
pub struct Motion {
    pub at: [f64; 3],
    pub axis: Axis,
    pub turn: f64,
    pub rise: f64,
    /// The part of opening in which it moves, from 0 to 1.
    pub span: [f64; 2],
}

/// A real tool shown in place and used to test the fit. Never exported.
#[derive(Clone, Debug, Serialize)]
pub struct Reference {
    pub name: String,
    pub row: usize,
    pub node: Node,
}

#[derive(Clone, Debug, Serialize)]
pub struct Note {
    /// "warn" needs attention, "info" explains something the app changed.
    pub level: &'static str,
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<usize>,
}

pub fn warn(text: impl Into<String>) -> Note {
    Note {
        level: "warn",
        text: text.into(),
        rows: vec![],
    }
}
pub fn info(text: impl Into<String>) -> Note {
    Note {
        level: "info",
        text: text.into(),
        rows: vec![],
    }
}
