//! Lengths are stored in millimetres. Text the user types keeps its own unit.

pub const INCH: f64 = 25.4;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Unit {
    Mm,
    In,
}

impl Unit {
    pub fn parse(s: &str) -> Unit {
        if s == "in" { Unit::In } else { Unit::Mm }
    }
    fn scale(self) -> f64 {
        if self == Unit::In { INCH } else { 1.0 }
    }
}

fn number(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() || s.contains(['e', 'E', 'n', 'N', '+']) {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// "3/8", "1-1/2", "1 1/2", "0.375", ".375", "12"
fn value(s: &str) -> Option<f64> {
    let s = s.trim();
    let Some((top, bottom)) = s.split_once('/') else {
        return number(s);
    };
    let (whole, num) = match top.trim().rsplit_once(['-', ' ']) {
        Some((w, n)) => (number(w)?, number(n)?),
        None => (0.0, number(top)?),
    };
    let den = number(bottom)?;
    (den > 0.0 && num >= 0.0 && whole >= 0.0).then(|| whole + num / den)
}

/// Reads a length. A unit written in the text wins over `default`.
pub fn parse_len(text: &str, default: Unit) -> Option<f64> {
    let t = text.trim().to_lowercase().replace(['”', '“', '″'], "\"");
    for (suffix, unit) in [("mm", Unit::Mm), ("inch", Unit::In), ("in", Unit::In), ("\"", Unit::In)] {
        if let Some(body) = t.strip_suffix(suffix) {
            return value(body).map(|v| v * unit.scale());
        }
    }
    // A bare fraction is always inches: nobody writes 3/8 mm.
    let unit = if t.contains('/') { Unit::In } else { default };
    value(&t).map(|v| v * unit.scale())
}

/// Inches as a reduced fraction when it is a clean 64th, else decimal.
pub fn inch_label(mm: f64) -> String {
    let inches = mm / INCH;
    let n = (inches * 64.0).round();
    if (n / 64.0 - inches).abs() > 1e-6 {
        return trim(inches, 4);
    }
    let (mut n, mut d) = (n as i64, 64);
    while n % 2 == 0 && d > 1 {
        n /= 2;
        d /= 2;
    }
    match (n / d, n % d) {
        (w, 0) => w.to_string(),
        (0, r) => format!("{r}/{d}"),
        (w, r) => format!("{w}-{r}/{d}"),
    }
}

/// A length in both units, for messages.
pub fn both(mm: f64) -> String {
    format!("{} mm ({} in)", trim(mm, 1), trim(mm / INCH, 3))
}

pub fn trim(v: f64, places: usize) -> String {
    let s = format!("{v:.places$}");
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_way_people_write_lengths() {
        for (t, u, mm) in [
            (".375", Unit::In, 9.525),
            ("3/8", Unit::Mm, 9.525),
            ("3/8\"", Unit::Mm, 9.525),
            ("1-1/2 in", Unit::Mm, 38.1),
            ("1 1/2", Unit::In, 38.1),
            ("15.11", Unit::Mm, 15.11),
            ("15.11mm", Unit::In, 15.11),
            (" .455in ", Unit::Mm, 11.557),
        ] {
            assert!((parse_len(t, u).unwrap() - mm).abs() < 1e-9, "{t}");
        }
        for bad in ["", "abc", "3/0", "1/2/3", "1e9", "nan", "--3"] {
            assert!(parse_len(bad, Unit::Mm).is_none(), "{bad}");
        }
    }

    #[test]
    fn labels_inches_as_fractions() {
        assert_eq!(inch_label(9.525), "3/8");
        assert_eq!(inch_label(38.1), "1-1/2");
        assert_eq!(inch_label(25.4), "1");
        assert_eq!(inch_label(10.0), "0.3937");
    }
}
