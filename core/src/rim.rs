//! A rim in its own color: the top few millimetres of an organizer become a
//! part of their own, so the printer changes filament once to make it.

use crate::recipe::*;
use crate::units::both;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Rim {
    pub rim_on: bool,
    /// "#rrggbb"
    pub rim_color: String,
    /// How far down from the top the color goes.
    pub rim_h: f64,
}

impl Default for Rim {
    fn default() -> Self {
        Rim {
            rim_on: false,
            rim_color: "#e8702a".into(),
            rim_h: 4.0,
        }
    }
}

impl Rim {
    /// Splits every body at the bottom of the rim. `low` and `top` are the
    /// limits of the plain body. Returns the height of the filament change.
    pub fn paint(&self, parts: &mut Vec<Part>, low: f64, top: f64, notes: &mut Vec<Note>) -> Option<f64> {
        if !self.rim_on || parts.is_empty() {
            return None;
        }
        let deep = if self.rim_h.is_finite() { self.rim_h.max(0.4) } else { 4.0 };
        let z = (top - deep).max(low);
        if z > top - 0.3 {
            return None;
        }
        let half = |z0: f64, z1: f64, body: &Node| Node::Common {
            a: Box::new(body.clone()),
            b: Box::new(bar(-2000.0, -2000.0, z0, 2000.0, 2000.0, z1)),
        };
        for k in (0..parts.len()).rev() {
            if k > 0 && parts[k].role != "print" {
                continue;
            }
            let body = parts[k].node.clone();
            parts[k].node = half(-10.0, z, &body);
            let rim = Part {
                name: if k > 0 || parts[1..].iter().any(|p| p.role == "print") {
                    format!("Rim, {}", parts[k].name.to_lowercase())
                } else {
                    "Rim".into()
                },
                role: "rim",
                count: 1,
                copies: vec![],
                node: half(z, top + 100.0, &body),
                zone: "rim",
                color: Some(self.rim_color.clone()),
                bed: None,
                motion: None,
            };
            parts.insert(k + 1, rim);
        }
        notes.push(info(format!("To color the rim, change filament once, at {}.", both(z))));
        Some(z)
    }
}
