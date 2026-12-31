//! The size table. Any cell can be pinned to a known value. Cells between two
//! pins are filled in proportion to the nominal size, so a set can be described
//! by its first and last tool, or by as many measurements as the user has.

use crate::units::{INCH, Unit, inch_label, parse_len, trim};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// Typed by the user.
    Measured,
    /// From a manufacturer's table.
    Published,
    /// Filled in between two known sizes.
    Between,
    /// Outside the known sizes, so the nearest known value is repeated.
    Held,
    /// A rule of thumb. Nobody measured or published it.
    Estimated,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Pin {
    pub v: f64,
    #[serde(default)]
    pub published: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Row {
    pub size: String,
    /// Printed text. Defaults to the size.
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub pins: BTreeMap<String, Pin>,
    /// How many of them, for cutters. 0 also means one.
    #[serde(default)]
    pub qty: u32,
    /// What kind of hand tool it is, for sizes nobody measured.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub form: String,
}

impl Row {
    pub fn count(&self) -> usize {
        self.qty.clamp(1, 1000) as usize
    }
    pub fn text(&self) -> &str {
        self.label.as_deref().unwrap_or(&self.size)
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Cell {
    pub v: f64,
    pub s: Source,
}

/// Number drills 1 to 80, in inches.
const NUMBERS: [f64; 80] = [
    0.2280, 0.2210, 0.2130, 0.2090, 0.2055, 0.2040, 0.2010, 0.1990, 0.1960, 0.1935, 0.1910, 0.1890, 0.1850, 0.1820, 0.1800, 0.1770, 0.1730,
    0.1695, 0.1660, 0.1610, 0.1590, 0.1570, 0.1540, 0.1520, 0.1495, 0.1470, 0.1440, 0.1405, 0.1360, 0.1285, 0.1200, 0.1160, 0.1130, 0.1110,
    0.1100, 0.1065, 0.1040, 0.1015, 0.0995, 0.0980, 0.0960, 0.0935, 0.0890, 0.0860, 0.0820, 0.0810, 0.0785, 0.0760, 0.0730, 0.0700, 0.0670,
    0.0635, 0.0595, 0.0550, 0.0520, 0.0465, 0.0430, 0.0420, 0.0410, 0.0400, 0.0390, 0.0380, 0.0370, 0.0360, 0.0350, 0.0330, 0.0320, 0.0310,
    0.0292, 0.0280, 0.0260, 0.0250, 0.0240, 0.0225, 0.0210, 0.0200, 0.0180, 0.0160, 0.0145, 0.0135,
];
/// Letter drills A to Z, in inches.
const LETTERS: [f64; 26] = [
    0.2340, 0.2380, 0.2420, 0.2460, 0.2500, 0.2570, 0.2610, 0.2660, 0.2720, 0.2770, 0.2810, 0.2900, 0.2950, 0.3020, 0.3160, 0.3230, 0.3320,
    0.3390, 0.3480, 0.3580, 0.3680, 0.3770, 0.3860, 0.3970, 0.4040, 0.4130,
];

/// Drill sizes named by a number or a letter: "#7", "No. 7" or "F".
#[derive(Clone, Copy, PartialEq, Debug)]
enum Gauge {
    Number(usize),
    Letter(usize),
}

impl Gauge {
    fn parse(s: &str) -> Option<Gauge> {
        let s = s.trim();
        if let Some(n) = s.strip_prefix('#').or(s.strip_prefix("No.")).or(s.strip_prefix("no.")) {
            return n.trim().parse().ok().filter(|n| (1..=80).contains(n)).map(Gauge::Number);
        }
        match s.as_bytes() {
            [c] if c.is_ascii_alphabetic() => Some(Gauge::Letter((c.to_ascii_uppercase() - b'A') as usize)),
            _ => None,
        }
    }
    fn inches(self) -> f64 {
        match self {
            Gauge::Number(n) => NUMBERS[n - 1],
            Gauge::Letter(n) => LETTERS[n],
        }
    }
    fn name(self) -> String {
        match self {
            Gauge::Number(n) => format!("#{n}"),
            Gauge::Letter(n) => ((b'A' + n as u8) as char).to_string(),
        }
    }
    /// Every size from one to the other.
    fn run(self, to: Gauge) -> Option<Vec<String>> {
        let all = |a: usize, b: usize| a.min(b)..=a.max(b);
        Some(match (self, to) {
            (Gauge::Number(a), Gauge::Number(b)) => all(a, b).map(|n| Gauge::Number(n).name()).collect(),
            (Gauge::Letter(a), Gauge::Letter(b)) => all(a, b).map(|n| Gauge::Letter(n).name()).collect(),
            _ => return None,
        })
    }
}

/// Diameter in mm of a thread named "M6", "M10x1.25", "1/4-20" or "#10-32 UNF".
/// Pipe threads are left out, because their names are not their diameters.
fn thread(s: &str) -> Option<f64> {
    let s = s.trim().to_ascii_uppercase();
    if let Some(m) = s.strip_prefix('M') {
        let (d, pitch) = m.split_once('X').map_or((m, None), |(d, p)| (d, Some(p)));
        let plain = |t: &str| t.trim().parse::<f64>().ok().filter(|v| *v > 0.0 && *v < 200.0 && !t.contains(['E', '+']));
        let d = plain(d)?;
        return pitch.is_none_or(|p| plain(p).is_some_and(|p| p < d)).then_some(d);
    }
    let body = ["UNC", "UNF", "UNEF"].iter().find_map(|e| s.strip_suffix(e)).unwrap_or(&s);
    let (size, count) = body.trim().rsplit_once('-')?;
    let count: f64 = count.trim().parse::<u32>().ok()?.into();
    let inches = match size.strip_prefix('#') {
        Some(n) => 0.060 + 0.013 * n.trim().parse::<u32>().ok().filter(|n| *n <= 14)? as f64,
        None if size.contains('/') => parse_len(size, Unit::In)? / INCH,
        None => return None,
    };
    // No standard thread is coarser than this, so "1/2-4" is still a range.
    (4.3..=80.0).contains(&(count * inches)).then_some(inches * INCH)
}

/// Nominal size in mm: "10" in a metric set, "3/8" or "1" in an inch set,
/// "#7" and "F" in either. ER sizes sort by their number.
pub fn nominal(size: &str, system: Unit) -> Option<f64> {
    let s = size.trim();
    if let Some(g) = Gauge::parse(s) {
        return Some(g.inches() * INCH);
    }
    if let Some(d) = thread(s) {
        return Some(d);
    }
    let s = s.strip_prefix("ER").or(s.strip_prefix("er")).unwrap_or(s);
    parse_len(s, system).filter(|v| *v > 0.0)
}

/// One column of the table. `None` where nothing is known about any row.
pub fn resolve(rows: &[Row], nominals: &[f64], dim: &str) -> Vec<Option<Cell>> {
    let mut known: Vec<(f64, f64)> = rows
        .iter()
        .zip(nominals)
        .filter_map(|(r, n)| r.pins.get(dim).map(|p| (*n, p.v)))
        .collect();
    known.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.iter()
        .zip(nominals)
        .map(|(row, &n)| {
            if let Some(p) = row.pins.get(dim) {
                return Some(Cell {
                    v: p.v,
                    s: if p.published { Source::Published } else { Source::Measured },
                });
            }
            let below = known.iter().rev().find(|k| k.0 <= n);
            let above = known.iter().find(|k| k.0 >= n);
            Some(match (below, above) {
                (Some(a), Some(b)) => {
                    let t = if b.0 > a.0 { (n - a.0) / (b.0 - a.0) } else { 0.0 };
                    Cell {
                        v: a.1 + (b.1 - a.1) * t,
                        s: Source::Between,
                    }
                }
                (Some(k), None) | (None, Some(k)) => Cell { v: k.1, s: Source::Held },
                (None, None) => return None,
            })
        })
        .collect()
}

/// Expands "10-17", "8, 10, 12-19", "1/4-3/4" or "10 to 20 by 2" into sizes.
/// Inch ranges step by 1/16 unless told otherwise.
pub fn expand(text: &str, system: Unit) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for part in text.split([',', ';', '\n']).map(str::trim).filter(|p| !p.is_empty()) {
        let (body, step) = match part.split_once(" by ") {
            Some((b, s)) => (b.trim(), Some(s.trim())),
            None => (part, None),
        };
        let bad = || format!("\"{part}\" is not a size or a range");
        if let Some(g) = Gauge::parse(body) {
            out.push(g.name());
            continue;
        }
        if thread(body).is_some() {
            out.push(body.to_string());
            continue;
        }
        let ends = body.split_once(" to ").or(body.split_once('–')).or(body.split_once('-'));
        if let Some((a, b)) = ends.and_then(|(a, b)| Some((Gauge::parse(a)?, Gauge::parse(b)?))) {
            out.extend(a.run(b).ok_or_else(bad)?);
            continue;
        }
        match range(body, system) {
            None => {
                nominal(body, system).ok_or_else(bad)?;
                // Its own unit is worth keeping only when it isn't the set's.
                let own = if system == Unit::Mm {
                    body.strip_suffix("mm")
                } else {
                    body.strip_suffix('"')
                };
                out.push(own.unwrap_or(body).trim().to_string());
            }
            Some((a, b)) => {
                let inch = system == Unit::In || body.contains('/');
                let step = match step {
                    Some(s) => parse_len(s, if inch { Unit::In } else { Unit::Mm }).ok_or_else(bad)?,
                    None if inch => INCH / 16.0,
                    None => 1.0,
                };
                if step <= 0.0 || b < a {
                    return Err(bad());
                }
                let n = ((b - a) / step + 1e-6).floor() as usize;
                if n > 200 {
                    return Err(format!("\"{part}\" makes more than 200 sizes"));
                }
                for i in 0..=n {
                    let v = a + step * i as f64;
                    out.push(if inch { inch_label(v) } else { trim(v, 3) });
                }
                if a + step * n as f64 + 1e-6 < b {
                    out.push(if inch { inch_label(b) } else { trim(b, 3) });
                }
            }
        }
        if out.len() > 400 {
            return Err("That is more than 400 sizes".into());
        }
    }
    if out.is_empty() {
        Err("Type at least one size".into())
    } else {
        Ok(out)
    }
}

fn range(body: &str, system: Unit) -> Option<(f64, f64)> {
    let ends = |a: &str, b: &str| {
        let inch = system == Unit::In || a.contains('/') || b.contains('/');
        let u = if inch { Unit::In } else { Unit::Mm };
        Some((nominal(a, u)?, nominal(b, u)?))
    };
    if let Some((a, b)) = body.split_once(" to ").or(body.split_once('–')) {
        return ends(a, b);
    }
    // "1-1/2" is one mixed number. "1/2-3/4" and "10-17" are ranges.
    let slashes = body.matches('/').count();
    let (a, b) = body.split_once('-')?;
    if a.is_empty() || (slashes == 1 && !a.contains('/')) {
        None
    } else {
        split_mixed(body).and_then(|(a, b)| ends(a, b)).or(ends(a, b))
    }
}

/// Finds the range dash in text such as "1-1/16-1-1/4", where other dashes
/// belong to mixed numbers.
fn split_mixed(body: &str) -> Option<(&str, &str)> {
    body.match_indices('-').map(|(i, _)| (&body[..i], &body[i + 1..])).find(|(a, b)| {
        let single = |s: &str| s.matches('/').count() <= 1 && parse_len(s, Unit::In).is_some();
        single(a) && single(b) && (a.contains('/') || !b.contains('/') || b.contains('-'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(sizes: &str, pins: &[(&str, f64)]) -> (Vec<Row>, Vec<f64>) {
        let rows: Vec<Row> = expand(sizes, Unit::Mm)
            .unwrap()
            .into_iter()
            .map(|size| {
                let pins = pins
                    .iter()
                    .filter(|p| p.0 == size)
                    .map(|p| ("od".into(), Pin { v: p.1, published: false }));
                Row {
                    pins: pins.collect(),
                    size,
                    label: None,
                    qty: 1,
                    form: String::new(),
                }
            })
            .collect();
        let n = rows.iter().map(|r| nominal(&r.size, Unit::Mm).unwrap()).collect();
        (rows, n)
    }

    /// The example from the brief: 10 mm at .375 in, 17 mm at .455 in.
    #[test]
    fn first_and_last_scale_everything_between() {
        let (rows, n) = set("10-17", &[("10", 0.375 * INCH), ("17", 0.455 * INCH)]);
        let got: Vec<f64> = resolve(&rows, &n, "od").iter().map(|c| c.unwrap().v / INCH).collect();
        assert_eq!(got.len(), 8);
        for (i, v) in got.iter().enumerate() {
            assert!((v - (0.375 + 0.080 * i as f64 / 7.0)).abs() < 1e-12, "{i} {v}");
        }
    }

    #[test]
    fn drills_can_be_named_by_number_or_letter() {
        let inch = |s: &str| (nominal(s, Unit::In).unwrap() / INCH * 1e4).round() / 1e4;
        assert_eq!((inch("#7"), inch("F"), inch("No. 80"), inch("z")), (0.201, 0.257, 0.0135, 0.413));
        assert_eq!(
            expand("#1-#4, A to C, 1/4", Unit::In).unwrap(),
            ["#1", "#2", "#3", "#4", "A", "B", "C", "1/4"]
        );
        assert!(expand("#1-F", Unit::In).is_err() && nominal("#81", Unit::In).is_none());
        // Both run evenly from small to large.
        assert!(NUMBERS.windows(2).all(|w| w[0] > w[1]) && LETTERS.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn taps_are_named_by_their_threads() {
        let mm = |s: &str| nominal(s, Unit::In).map(|v| (v * 1e4).round() / 1e4);
        assert_eq!((mm("M6"), mm("m10x1.25"), mm("1/4-20")), (Some(6.0), Some(10.0), Some(6.35)));
        assert_eq!((mm("#10-32"), mm("#4-40 UNC"), mm("1-1/2-6")), (Some(4.826), Some(2.8448), Some(38.1)));
        assert_eq!((mm("1/4-18 NPT"), mm("M6x9"), mm("M")), (None, None, Some(7.493)));
        assert_eq!(expand("M3, M4x0.7, 1/4-20, #10-32", Unit::Mm).unwrap(), ["M3", "M4x0.7", "1/4-20", "#10-32"]);
        assert_eq!(expand("1/4-1/2", Unit::In).unwrap().len(), 5);
        assert_eq!(expand("1/2-4", Unit::In).unwrap().len(), 57);
    }

    /// "10 to 14 have the same diameter", then they grow.
    #[test]
    fn a_run_of_equal_sizes_stays_flat() {
        let (rows, n) = set("10-17", &[("10", 20.64), ("14", 20.64), ("17", 24.3)]);
        let got: Vec<f64> = resolve(&rows, &n, "od").iter().map(|c| c.unwrap().v).collect();
        assert!(got[..5].iter().all(|v| (v - 20.64).abs() < 1e-12));
        assert!((got[5] - 21.86).abs() < 1e-9 && (got[7] - 24.3).abs() < 1e-12);
    }

    #[test]
    fn missing_sizes_and_uneven_steps_follow_the_size_not_the_position() {
        let (rows, n) = set("8, 10, 16", &[("8", 10.0), ("16", 18.0)]);
        assert!((resolve(&rows, &n, "od")[1].unwrap().v - 12.0).abs() < 1e-12);
    }

    #[test]
    fn one_known_size_is_repeated_and_marked() {
        let (rows, n) = set("10-12", &[("11", 16.0)]);
        let c = resolve(&rows, &n, "od");
        assert_eq!(
            (c[0].unwrap().v, c[0].unwrap().s, c[1].unwrap().s),
            (16.0, Source::Held, Source::Measured)
        );
        assert!(resolve(&rows, &n, "length")[0].is_none());
    }

    #[test]
    fn reads_size_lists() {
        let mm = |t| expand(t, Unit::Mm).unwrap().join(" ");
        let inch = |t| expand(t, Unit::In).unwrap().join(" ");
        assert_eq!(mm("10-17"), "10 11 12 13 14 15 16 17");
        assert_eq!(mm("10, 11,12,13,14,15,16, 17mm"), "10 11 12 13 14 15 16 17");
        assert_eq!(mm("8, 10, 12-14"), "8 10 12 13 14");
        assert_eq!(mm("10 to 20 by 4"), "10 14 18 20");
        assert_eq!(mm("5.5"), "5.5");
        assert_eq!(inch("1/4-1/2"), "1/4 5/16 3/8 7/16 1/2");
        assert_eq!(inch("1-1/2"), "1-1/2");
        assert_eq!(inch("15/16-1-1/8"), "15/16 1 1-1/16 1-1/8");
        assert_eq!(inch("1-1/16-1-1/4"), "1-1/16 1-1/8 1-3/16 1-1/4");
        assert_eq!(inch("1/2, 3/4"), "1/2 3/4");
        for bad in ["", "abc", "17-10", "1-100000"] {
            assert!(expand(bad, Unit::Mm).is_err(), "{bad}");
        }
    }
}
