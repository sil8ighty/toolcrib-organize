//! Outside limits of a recipe, worked out without a geometry engine.

use crate::recipe::*;

pub type Box3 = [[f64; 3]; 2];
pub const EMPTY: Box3 = [[f64::MAX; 3], [f64::MIN; 3]];

pub fn join(a: Box3, b: Box3) -> Box3 {
    let mut o = a;
    for i in 0..3 {
        o[0][i] = o[0][i].min(b[0][i]);
        o[1][i] = o[1][i].max(b[1][i]);
    }
    o
}

fn grow(b: &mut Box3, p: [f64; 3]) {
    *b = join(*b, [p, p]);
}

fn upright(x: f64, y: f64, w: f64, d: f64, z0: f64, z1: f64) -> Box3 {
    [[x - w / 2.0, y - d / 2.0, z0], [x + w / 2.0, y + d / 2.0, z1]]
}

/// Ends of the arc, plus any side of its circle that it passes over.
fn arc(a: P2, m: P2, b: P2, mut add: impl FnMut(P2)) {
    add(m);
    add(b);
    let d = 2.0 * (a[0] * (m[1] - b[1]) + m[0] * (b[1] - a[1]) + b[0] * (a[1] - m[1]));
    if d.abs() < 1e-12 {
        return;
    }
    let s = |p: P2| p[0] * p[0] + p[1] * p[1];
    let c = [
        (s(a) * (m[1] - b[1]) + s(m) * (b[1] - a[1]) + s(b) * (a[1] - m[1])) / d,
        (s(a) * (b[0] - m[0]) + s(m) * (a[0] - b[0]) + s(b) * (m[0] - a[0])) / d,
    ];
    let r = (a[0] - c[0]).hypot(a[1] - c[1]);
    // A point is on the arc when it lies on the same side of the chord as m.
    let side = |p: P2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    for (x, y) in [(r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)] {
        let p = [c[0] + x, c[1] + y];
        if side(p) * side(m) > 0.0 {
            add(p);
        }
    }
}

pub fn of(n: &Node) -> Box3 {
    match n {
        Node::Stack { x, y, secs } => secs.iter().fold(EMPTY, |b, s| join(b, upright(*x, *y, s.w, s.d, s.z, s.z))),
        Node::Loft { secs } => secs
            .iter()
            .fold(EMPTY, |b, (z, l)| join(b, of(&Node::Prism { axis: Axis::Z, at: *z, h: 0.0, loops: vec![l.clone()] }))),
        Node::Pocket { x, y, z, w, d, h, .. } => upright(*x, *y, *w, *d, *z, z + h),
        Node::Cone { x, y, z, r1, r2, h } => {
            let r = 2.0 * r1.max(*r2);
            upright(*x, *y, r, r, *z, z + h)
        }
        Node::Prism { axis, at, h, loops } => {
            let mut b = EMPTY;
            if let Some(l) = loops.first() {
                let mut add = |p: P2| {
                    for s in [*at, at + h] {
                        grow(
                            &mut b,
                            match axis {
                                Axis::X => [s, p[0], p[1]],
                                Axis::Y => [p[0], s, p[1]],
                                Axis::Z => [p[0], p[1], s],
                            },
                        );
                    }
                };
                add(l.start);
                let mut from = l.start;
                for s in &l.segs {
                    match s {
                        Seg::Line(p) => {
                            add(*p);
                            from = *p;
                        }
                        Seg::Arc(m, e) => {
                            arc(from, *m, *e, &mut add);
                            from = *e;
                        }
                    }
                }
            }
            b
        }
        Node::Turn { x, y, outline } => {
            let mut b = EMPTY;
            let mut add = |p: P2| b = join(b, upright(*x, *y, 2.0 * p[0], 2.0 * p[0], p[1], p[1]));
            add(outline.start);
            let mut from = outline.start;
            for s in &outline.segs {
                match s {
                    Seg::Line(p) => {
                        add(*p);
                        from = *p;
                    }
                    Seg::Arc(m, e) => {
                        arc(from, *m, *e, &mut add);
                        from = *e;
                    }
                }
            }
            b
        }
        Node::Flare { x, y, z, w, d, e, .. } => upright(*x, *y, w + 2.0 * e, d + 2.0 * e, z - e, z + 1.0),
        Node::Thread { x, y, z, h, r, root, .. } => {
            let r = 2.0 * r.max(*root);
            upright(*x, *y, r, r, *z, z + h)
        }
        Node::Fuse { items } => items.iter().fold(EMPTY, |b, i| join(b, of(i))),
        Node::Cut { base, .. } => of(base),
        Node::Common { a, b } => {
            let (a, b) = (of(a), of(b));
            let mut o = a;
            for i in 0..3 {
                o[0][i] = a[0][i].max(b[0][i]);
                o[1][i] = a[1][i].min(b[1][i]);
            }
            o
        }
        Node::At { item, at } => {
            let b = of(item);
            at.iter().fold(EMPTY, |o, p| {
                let mut c = b;
                for i in 0..3 {
                    c[0][i] += p[i];
                    c[1][i] += p[i];
                }
                join(o, c)
            })
        }
        Node::Mark { item, .. } => of(item),
        Node::Place { item, m } => {
            let (b, mut o) = (of(item), EMPTY);
            for k in 0..8usize {
                let p = [b[k & 1][0], b[k >> 1 & 1][1], b[k >> 2 & 1][2]];
                let q = [0, 4, 8].map(|r| m[r] * p[0] + m[r + 1] * p[1] + m[r + 2] * p[2] + m[r + 3]);
                grow(&mut o, q);
            }
            o
        }
    }
}
