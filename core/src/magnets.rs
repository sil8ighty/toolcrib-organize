//! Pockets for magnets that are glued in, underneath or in a back.

use crate::recipe::*;
use crate::units::both;
use serde::{Deserialize, Serialize};

/// Plate left over a pocket.
pub const SKIN: f64 = 1.0;

/// Pockets in the bottom of something flat.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Glue {
    pub magnets: bool,
    /// Size of the pockets, a little over the magnet for glue.
    pub magnet_d: f64,
    pub magnet_h: f64,
}

impl Default for Glue {
    fn default() -> Self {
        Glue {
            magnets: false,
            magnet_d: 6.5,
            magnet_h: 2.4,
        }
    }
}

/// A pocket's width and depth, held to what makes sense.
pub fn size(d: f64, h: f64) -> (f64, f64) {
    let ok = |v: f64, lo: f64, hi: f64, or: f64| if v.is_finite() { v.clamp(lo, hi) } else { or };
    (ok(d, 2.0, 25.0, 6.5), ok(h, 0.5, 10.0, 2.4))
}

impl Glue {
    /// A floor thick enough for the pockets, and at least this thick.
    pub fn floor(&self, least: f64) -> f64 {
        if self.magnets {
            least.max(size(self.magnet_d, self.magnet_h).1 + SKIN)
        } else {
            least
        }
    }

    /// Pockets in the underside of something `w` by `d` about the middle, at
    /// least `edge` in from its sides and only where `free` says there is room
    /// for a circle of that radius.
    pub fn under(&self, w: f64, d: f64, edge: f64, free: &dyn Fn(P2, f64) -> bool, notes: &mut Vec<Note>) -> Vec<Node> {
        if !self.magnets {
            return vec![];
        }
        let (across, deep) = size(self.magnet_d, self.magnet_h);
        let at = spread([-w / 2.0, -d / 2.0, w / 2.0, d / 2.0], across / 2.0, edge, 100.0, free);
        if at.is_empty() {
            notes.push(warn("There is no room underneath for magnets this wide."));
            return vec![];
        }
        notes.push(info(format!(
            "Glue magnets into the pockets underneath, {} wide and {} deep.",
            both(across),
            both(deep)
        )));
        vec![Node::At {
            item: Box::new(cyl(0.0, 0.0, -1.0, across / 2.0, deep + 1.0)),
            at: at.iter().map(|p| [p[0], p[1], 0.0]).collect(),
        }]
    }
}

/// Pockets in a back that faces +y, open at `y`. The places are across and up.
pub fn behind(at: &[P2], across: f64, deep: f64, y: f64) -> Vec<Node> {
    at.iter()
        .map(|p| Node::Place {
            item: Box::new(cyl(0.0, 0.0, 0.0, across / 2.0, deep + 1.0)),
            m: [1.0, 0.0, 0.0, p[0], 0.0, 0.0, 1.0, y - deep, 0.0, -1.0, 0.0, p[1]],
        })
        .collect()
}

/// Clear of round things to keep away from, each given as x, y and radius.
pub fn clear_of(keep: &[[f64; 3]], p: P2, r: f64) -> bool {
    keep.iter().all(|k| (p[0] - k[0]).hypot(p[1] - k[1]) >= k[2] + r + 1.2)
}

/// Places for circles of radius `r`: the corners first, then between them so
/// none are further apart than `every`. One that is in the way of something
/// moves in toward the middle, or is left out.
pub fn spread(span: [f64; 4], r: f64, edge: f64, every: f64, free: &dyn Fn(P2, f64) -> bool) -> Vec<P2> {
    let stops = |a: f64, b: f64| -> Vec<f64> {
        let (a, b) = (a + edge + r, b - edge - r);
        if b < a - 1e-9 {
            vec![]
        } else if b - a < 2.0 * r + 6.0 {
            vec![(a + b) / 2.0]
        } else {
            let n = ((b - a) / every).ceil().max(1.0) as usize;
            (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect()
        }
    };
    let (xs, ys) = (stops(span[0], span[2]), stops(span[1], span[3]));
    let mid = [(span[0] + span[2]) / 2.0, (span[1] + span[3]) / 2.0];
    let half = [(span[2] - span[0]) / 2.0 - edge - r, (span[3] - span[1]) / 2.0 - edge - r];
    let far = half[0].max(half[1]);
    // Straight in first, then at angles, and outward only from the middle.
    let turns = [0.0f64, 90.0, 45.0, 20.0, 70.0, 180.0, 270.0, 135.0, 225.0, 315.0];
    let mut want: Vec<P2> = xs.iter().flat_map(|x| ys.iter().map(move |y| [*x, *y])).collect();
    let out = |p: &P2| (p[0] - mid[0]).abs() + (p[1] - mid[1]).abs();
    want.sort_by(|a, b| out(b).total_cmp(&out(a)));
    let mut found: Vec<P2> = vec![];
    for p in want {
        let to = [0, 1].map(|k| if p[k] > mid[k] + 1e-6 { -1.0 } else { 1.0 });
        let fits = |q: P2| {
            (q[0] - mid[0]).abs() <= half[0] + 1e-6
                && (q[1] - mid[1]).abs() <= half[1] + 1e-6
                && found.iter().all(|f| (q[0] - f[0]).hypot(q[1] - f[1]) >= 2.0 * r + 2.0)
                && free(q, r)
        };
        let mut by = 0.0;
        let mut place = None;
        while place.is_none() && by <= far {
            place = turns
                .iter()
                .map(|a| a.to_radians().sin_cos())
                .map(|(s, c)| [p[0] + to[0] * by * c, p[1] + to[1] * by * s])
                .find(|q| fits(*q));
            by += (far / 60.0).max(0.8);
        }
        found.extend(place);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_first_and_even_about_the_middle() {
        let at = spread([-50.0, -30.0, 50.0, 30.0], 3.0, 2.0, 200.0, &|_, _| true);
        assert_eq!(at.len(), 4);
        for p in &at {
            assert!((p[0].abs() - 45.0).abs() < 1e-9 && (p[1].abs() - 25.0).abs() < 1e-9, "{at:?}");
        }
        assert!(spread([-3.0, -30.0, 3.0, 30.0], 3.0, 2.0, 200.0, &|_, _| true).is_empty());
        assert_eq!(spread([-8.0, -8.0, 8.0, 8.0], 3.0, 2.0, 200.0, &|_, _| true), vec![[0.0, 0.0]]);
    }

    #[test]
    fn a_flat_bin_gets_a_floor_thick_enough() {
        let mut b = crate::bin::Bin::default();
        b.base.kind = "flat".into();
        b.base.magnets = true;
        let o = b.build().unwrap();
        assert!(o.notes.iter().any(|n| n.text.contains("to cover the magnets")));
        assert!(o.notes.iter().any(|n| n.text.contains("underneath")));
        b.base.kind = "grid".into();
        assert!(!b.build().unwrap().notes.iter().any(|n| n.text.contains("underneath")));
    }

    #[test]
    fn pockets_move_out_of_the_way() {
        let keep = [[-45.0, -25.0, 4.0]];
        let at = spread([-50.0, -30.0, 50.0, 30.0], 3.0, 2.0, 200.0, &|p, r| clear_of(&keep, p, r));
        assert_eq!(at.len(), 4);
        assert!(at.iter().all(|p| clear_of(&keep, *p, 3.0)));
    }
}
