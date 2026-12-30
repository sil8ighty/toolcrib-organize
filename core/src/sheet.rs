//! Flat files of a foam board: DXF and SVG for cutting, and a PDF that prints
//! at true size to try tools on paper first. Arcs stay arcs in all of them.

use crate::foam::{Board, Foam};
use crate::outline::{self as ol, Outline};
use std::f64::consts::FRAC_PI_2;
use std::fmt::Write;

/// A layer: name, AutoCAD color, web color, and what is on it.
struct Layer {
    name: String,
    aci: u8,
    ink: &'static str,
    lines: Vec<Outline>,
}

fn layers(f: &Foam, b: &Board, inch: bool) -> Vec<Layer> {
    let edge = ol::placed(&ol::rect(f.w, f.d, f.corner), false, 0.0, f.w / 2.0, f.d / 2.0);
    let mut out = vec![Layer { name: "FOAM_EDGE".into(), aci: 7, ink: "#000000", lines: vec![edge] }];
    let inks = [(5, "#0000ff"), (3, "#00a000"), (6, "#c000c0"), (30, "#e07000"), (4, "#0090a0"), (52, "#808000"), (8, "#707070")];
    for (k, l) in b.levels.iter().enumerate() {
        let (aci, ink) = if l.through { (1, "#ff0000") } else { inks[k % inks.len()] };
        let name = match (l.through, inch) {
            (true, _) => "CUT_THROUGH".into(),
            (_, true) => format!("POCKET_{:.3}IN_DEEP", l.depth / 25.4),
            (_, false) => format!("POCKET_{:.2}MM_DEEP", l.depth),
        };
        out.push(Layer { name, aci, ink, lines: l.shapes.iter().flatten().cloned().collect() });
    }
    let text: Vec<Outline> = b.labels.iter().flat_map(|l| l.loops.iter().cloned()).collect();
    if !text.is_empty() {
        out.push(Layer { name: "LABELS".into(), aci: 2, ink: "#b09000", lines: text });
    }
    out
}

/// AutoCAD 2000 drawing with closed polylines, one layer for each depth.
pub fn dxf(f: &Foam, inch: bool) -> Result<String, String> {
    let b = f.board()?;
    let all = layers(f, &b, inch);
    let k = if inch { 1.0 / 25.4 } else { 1.0 };
    let mut s = String::new();
    let mut hand = 0x20;
    let mut next = || {
        hand += 1;
        format!("{hand:X}")
    };
    macro_rules! put { ($($c:expr, $v:expr);* $(;)?) => { $( let _ = write!(s, "{}\n{}\n", $c, $v); )* } }
    let n = |v: f64| {
        let t = format!("{v:.6}");
        let t = t.trim_end_matches('0').trim_end_matches('.');
        if t == "-0" { "0".to_string() } else { t.to_string() }
    };
    put! { 999, "ToolCrib Organizer foam layout"; 0, "SECTION"; 2, "HEADER"; 9, "$ACADVER"; 1, "AC1015"; 9, "$DWGCODEPAGE"; 3, "ANSI_1252";
    9, "$INSUNITS"; 70, if inch { 1 } else { 4 }; 9, "$MEASUREMENT"; 70, if inch { 0 } else { 1 }; 9, "$LUNITS"; 70, 2;
    9, "$EXTMIN"; 10, 0; 20, 0; 30, 0; 9, "$EXTMAX"; 10, n(f.w * k); 20, n(f.d * k); 30, 0; 9, "$HANDSEED"; 5, "FFFF"; 0, "ENDSEC";
    0, "SECTION"; 2, "CLASSES"; 0, "ENDSEC"; 0, "SECTION"; 2, "TABLES" }
    let table = |s: &mut String, name: &str, h: &str, count: usize| {
        let _ = write!(s, "0\nTABLE\n2\n{name}\n5\n{h}\n330\n0\n100\nAcDbSymbolTable\n70\n{count}\n");
    };
    table(&mut s, "VPORT", "8", 0);
    put! { 0, "ENDTAB" }
    table(&mut s, "LTYPE", "5", 3);
    for (h, name, about) in [("14", "ByBlock", ""), ("15", "ByLayer", ""), ("16", "Continuous", "Solid line")] {
        put! { 0, "LTYPE"; 5, h; 330, 5; 100, "AcDbSymbolTableRecord"; 100, "AcDbLinetypeTableRecord"; 2, name; 70, 0; 3, about; 72, 65; 73, 0; 40, 0 }
    }
    put! { 0, "ENDTAB" }
    table(&mut s, "LAYER", "2", all.len() + 1);
    for (name, aci) in std::iter::once(("0", 7)).chain(all.iter().map(|l| (l.name.as_str(), l.aci))) {
        let h = if name == "0" { "10".into() } else { next() };
        put! { 0, "LAYER"; 5, h; 330, 2; 100, "AcDbSymbolTableRecord"; 100, "AcDbLayerTableRecord"; 2, name; 70, 0; 62, aci; 6, "Continuous"; 370, -3; 390, "F" }
    }
    put! { 0, "ENDTAB" }
    table(&mut s, "STYLE", "3", 1);
    put! { 0, "STYLE"; 5, "11"; 330, 3; 100, "AcDbSymbolTableRecord"; 100, "AcDbTextStyleTableRecord"; 2, "Standard"; 70, 0; 40, 0; 41, 1; 50, 0; 71, 0; 42, 2.5; 3, "txt"; 4, ""; 0, "ENDTAB" }
    table(&mut s, "VIEW", "6", 0);
    put! { 0, "ENDTAB" }
    table(&mut s, "UCS", "7", 0);
    put! { 0, "ENDTAB" }
    table(&mut s, "APPID", "9", 1);
    put! { 0, "APPID"; 5, "12"; 330, 9; 100, "AcDbSymbolTableRecord"; 100, "AcDbRegAppTableRecord"; 2, "ACAD"; 70, 0; 0, "ENDTAB" }
    table(&mut s, "DIMSTYLE", "A", 0);
    put! { 100, "AcDbDimStyleTable"; 0, "ENDTAB" }
    table(&mut s, "BLOCK_RECORD", "1", 2);
    for (h, name) in [("1F", "*Model_Space"), ("1B", "*Paper_Space")] {
        put! { 0, "BLOCK_RECORD"; 5, h; 330, 1; 100, "AcDbSymbolTableRecord"; 100, "AcDbBlockTableRecord"; 2, name; 340, 0 }
    }
    put! { 0, "ENDTAB"; 0, "ENDSEC"; 0, "SECTION"; 2, "BLOCKS" }
    for (h, e, own, name) in [("17", "18", "1F", "*Model_Space"), ("1C", "1D", "1B", "*Paper_Space")] {
        put! { 0, "BLOCK"; 5, h; 330, own; 100, "AcDbEntity"; 8, 0; 100, "AcDbBlockBegin"; 2, name; 70, 0; 10, 0; 20, 0; 30, 0; 3, name; 1, "";
        0, "ENDBLK"; 5, e; 330, own; 100, "AcDbEntity"; 8, 0; 100, "AcDbBlockEnd" }
    }
    put! { 0, "ENDSEC"; 0, "SECTION"; 2, "ENTITIES" }
    for l in &all {
        for o in &l.lines {
            put! { 0, "LWPOLYLINE"; 5, next(); 330, "1F"; 100, "AcDbEntity"; 8, l.name; 100, "AcDbPolyline"; 90, o.len(); 70, 1; 43, 0 }
            for v in o {
                put! { 10, n(v[0] * k); 20, n(v[1] * k) }
                if v[2].abs() > 1e-7 {
                    put! { 42, format!("{:.9}", v[2]) }
                }
            }
        }
    }
    put! { 0, "ENDSEC"; 0, "SECTION"; 2, "OBJECTS"; 0, "DICTIONARY"; 5, "C"; 330, 0; 100, "AcDbDictionary"; 281, 1; 3, "ACAD_GROUP"; 350, "D"; 3, "ACAD_PLOTSTYLENAME"; 350, "E";
    0, "DICTIONARY"; 5, "D"; 330, "C"; 100, "AcDbDictionary"; 281, 1;
    0, "ACDBDICTIONARYWDFLT"; 5, "E"; 330, "C"; 100, "AcDbDictionary"; 281, 1; 3, "Normal"; 350, "F"; 100, "AcDbDictionaryWithDefault"; 340, "F";
    0, "ACDBPLACEHOLDER"; 5, "F"; 330, "E"; 0, "ENDSEC"; 0, "EOF" }
    Ok(s)
}

/// SVG in true millimetres, one group for each depth.
pub fn svg(f: &Foam) -> Result<String, String> {
    let b = f.board()?;
    let mut s = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{0}mm\" height=\"{1}mm\" viewBox=\"0 0 {0} {1}\" fill=\"none\" stroke-width=\"0.2\">\n",
        f.w, f.d
    );
    for l in layers(f, &b, false) {
        let _ = writeln!(s, "<g id=\"{}\" stroke=\"{}\">", l.name, l.ink);
        for o in &l.lines {
            let _ = writeln!(s, "<path d=\"{}\"/>", path(o, f.d));
        }
        s.push_str("</g>\n");
    }
    s.push_str("</svg>\n");
    Ok(s)
}

/// SVG path with y counted down from `top`.
pub fn path(o: &Outline, top: f64) -> String {
    let mut s = format!("M{:.4} {:.4}", o[0][0], top - o[0][1]);
    for (a, e, k) in ol::pieces(o) {
        let (x, y) = (e[0], top - e[1]);
        let _ = if k.abs() < 1e-7 {
            write!(s, "L{x:.4} {y:.4}")
        } else {
            let r = ol::circle(a, e, k).1;
            write!(s, "A{r:.4} {r:.4} 0 {} {} {x:.4} {y:.4}", (k.abs() > 1.0) as u8, (k < 0.0) as u8)
        };
    }
    s + "Z"
}

/// A PDF that prints at true size on as many pages as it takes. With `only`,
/// just that pocket.
pub fn paper(f: &Foam, only: Option<&str>, a4: bool) -> Result<String, String> {
    let b = f.board()?;
    let cuts: Vec<_> = b.cuts.iter().filter(|c| only.is_none_or(|id| c.id == id)).collect();
    if cuts.is_empty() {
        return Err("There is nothing to print yet.".into());
    }
    const PT: f64 = 72.0 / 25.4;
    const EDGE: f64 = 10.0;
    const FOOT: f64 = 14.0;
    let (pw, ph) = if a4 { (210.0, 297.0) } else { (215.9, 279.4) };
    // The part of the board to print.
    let area = match only {
        None => [0.0, 0.0, f.w, f.d],
        Some(_) => {
            let c = cuts[0].bounds;
            [c[0] - 3.0, c[1] - 3.0, c[2] + 3.0, c[3] + 3.0]
        }
    };
    let (w, d) = (area[2] - area[0], area[3] - area[1]);
    let tiles = |pw: f64, ph: f64| {
        let (uw, uh) = (pw - 2.0 * EDGE, ph - 2.0 * EDGE - FOOT);
        ((w / uw - 1e-9).ceil().max(1.0) as usize, (d / uh - 1e-9).ceil().max(1.0) as usize, uw, uh)
    };
    let (tall, wide) = (tiles(pw, ph), tiles(ph, pw));
    let ((nx, ny, uw, uh), (pw, ph)) = if wide.0 * wide.1 < tall.0 * tall.1 { (wide, (ph, pw)) } else { (tall, (pw, ph)) };

    let mut pages = vec![];
    for j in 0..ny {
        for i in 0..nx {
            let (x0, y0) = (area[0] + i as f64 * uw, area[3] - (j + 1) as f64 * uh);
            let at = |p: [f64; 2]| [(EDGE + p[0] - x0) * PT, (EDGE + FOOT + p[1] - y0) * PT];
            let mut s = String::new();
            let (l, t) = (EDGE * PT, (EDGE + FOOT) * PT);
            let _ = writeln!(s, "0.75 G 0.4 w {:.3} {:.3} {:.3} {:.3} re S", l, t, uw * PT, uh * PT);
            let _ = writeln!(s, "q {:.3} {:.3} {:.3} {:.3} re W n", l, t, uw * PT, uh * PT);
            let mut draw = |o: &Outline, style: &str| {
                let p = at([o[0][0], o[0][1]]);
                let _ = write!(s, "{style} {:.3} {:.3} m ", p[0], p[1]);
                for (a, e, k) in ol::pieces(o) {
                    for c in curves(a, e, k) {
                        let q: Vec<_> = c.iter().map(|p| at(*p)).collect();
                        let _ = if c.len() == 1 {
                            write!(s, "{:.3} {:.3} l ", q[0][0], q[0][1])
                        } else {
                            write!(s, "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c ", q[0][0], q[0][1], q[1][0], q[1][1], q[2][0], q[2][1])
                        };
                    }
                }
                s.push_str("s\n");
            };
            if only.is_none() {
                draw(&ol::placed(&ol::rect(f.w, f.d, f.corner), false, 0.0, f.w / 2.0, f.d / 2.0), "0 G 1 w");
            }
            for c in &cuts {
                draw(&c.tool, "0.65 G 0.4 w");
                for o in &c.loops {
                    draw(o, "0 G 0.9 w");
                }
            }
            if only.is_none() {
                for o in b.labels.iter().flat_map(|l| &l.loops) {
                    draw(o, "0.35 G 0.4 w");
                }
            }
            let _ = writeln!(s, "Q");
            let n = pages.len() + 1;
            let ruler = 100.0 * PT;
            let (rx, ry) = (l, (EDGE + 3.0) * PT);
            let _ = writeln!(s, "0 G 0.8 w {rx:.3} {ry:.3} m {:.3} {ry:.3} l S", rx + ruler);
            for e in [rx, rx + ruler] {
                let _ = writeln!(s, "{e:.3} {:.3} m {e:.3} {:.3} l S", ry - 5.0, ry + 5.0);
            }
            let text = format!("Print at 100%, never fit to page. This line must measure 100 mm \\(3.937 in\\).   Page {n} of {}, row {}, column {}", nx * ny, j + 1, i + 1);
            let _ = writeln!(s, "BT /F 7.5 Tf {:.3} {:.3} Td ({text}) Tj ET", rx, ry + 9.0);
            pages.push(s);
        }
    }

    let mut out = String::from("%PDF-1.4\n");
    let mut at = vec![];
    let mut add = |body: String| {
        at.push(out.len());
        let _ = write!(out, "{} 0 obj\n{body}\nendobj\n", at.len());
    };
    add("<< /Type /Catalog /Pages 2 0 R /ViewerPreferences << /PrintScaling /None >> >>".into());
    let kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
    add(format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), pages.len()));
    add("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into());
    for (i, p) in pages.iter().enumerate() {
        add(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.3} {:.3}] /Contents {} 0 R /Resources << /Font << /F 3 0 R >> >> >>", pw * PT, ph * PT, 5 + 2 * i));
        add(format!("<< /Length {} >>\nstream\n{p}endstream", p.len()));
    }
    let start = out.len();
    let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", at.len() + 1);
    for a in &at {
        let _ = writeln!(out, "{a:010} 00000 n ");
    }
    let _ = write!(out, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n", at.len() + 1);
    Ok(out)
}

/// A line as its end, or an arc as Bezier curves of a quarter turn at most.
fn curves(a: [f64; 2], b: [f64; 2], k: f64) -> Vec<Vec<[f64; 2]>> {
    if k.abs() < 1e-7 {
        return vec![vec![b]];
    }
    let (c, r) = ol::circle(a, b, k);
    let (from, sweep) = ((a[1] - c[1]).atan2(a[0] - c[0]), 4.0 * k.atan());
    let n = (sweep.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.0);
    let step = sweep / n;
    let h = 4.0 / 3.0 * (step / 4.0).tan() * r;
    (0..n as usize)
        .map(|i| {
            let (t0, t1) = (from + i as f64 * step, from + (i + 1) as f64 * step);
            let p = |t: f64, h: f64| [c[0] + r * t.cos() - h * t.sin(), c[1] + r * t.sin() + h * t.cos()];
            vec![p(t0, h), p(t1, -h), p(t1, 0.0)]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foam::{Form, Item, Label, Tool};

    fn board() -> Foam {
        let t = |id: &str, kind: &str, w, l, r| Tool { id: id.into(), name: id.into(), outline: vec![], form: Some(Form { kind: kind.into(), w, l, r }), thick: 0.0 };
        let i = |id: &str, tool: &str, x, y, turn, depth| Item { id: id.into(), tool: tool.into(), x, y, turn, depth, ..Default::default() };
        Foam {
            tools: vec![t("a", "rect", 40.0, 120.0, 6.0), t("b", "round", 50.0, 50.0, 0.0), t("c", "slot", 20.0, 90.0, 0.0)],
            items: vec![i("1", "a", 80.0, 200.0, 0.0, 12.7), i("2", "b", 200.0, 200.0, 0.0, 12.7), i("3", "c", 300.0, 200.0, 30.0, 0.0)],
            labels: vec![Label { id: "l".into(), text: "Pliers 8".into(), of: Some("1".into()), x: 0.0, y: 0.0, turn: 0.0, size: 8.0 }],
            ..Default::default()
        }
    }

    #[test]
    fn dxf_reads_back_as_the_same_pockets() {
        let f = board();
        let b = f.board().unwrap();
        for inch in [false, true] {
            let s = dxf(&f, inch).unwrap();
            let rows: Vec<&str> = s.lines().collect();
            assert_eq!(rows.len() % 2, 0);
            let pairs: Vec<(i32, &str)> = rows.chunks(2).map(|c| (c[0].parse().unwrap(), c[1])).collect();
            // No two things may share a handle.
            let mut hs: Vec<&str> = pairs.iter().filter(|p| p.0 == 5).map(|p| p.1).collect();
            let n = hs.len();
            hs.sort();
            hs.dedup();
            assert_eq!(n, hs.len());
            let mut found = std::collections::BTreeMap::<String, f64>::new();
            let mut k = 0;
            while k < pairs.len() {
                if pairs[k] == (0, "LWPOLYLINE") {
                    let (mut layer, mut o): (String, Outline) = (String::new(), vec![]);
                    k += 1;
                    while pairs[k].0 != 0 {
                        let v = pairs[k].1.parse::<f64>().unwrap_or(0.0);
                        match pairs[k].0 {
                            8 => layer = pairs[k].1.into(),
                            10 => o.push([v, 0.0, 0.0]),
                            20 => o.last_mut().unwrap()[1] = v,
                            42 => o.last_mut().unwrap()[2] = v,
                            _ => {}
                        }
                        k += 1;
                    }
                    *found.entry(layer).or_default() += ol::area(&o);
                } else {
                    k += 1;
                }
            }
            let u = if inch { 25.4 * 25.4 } else { 1.0 };
            let name = if inch { "POCKET_0.500IN_DEEP" } else { "POCKET_12.70MM_DEEP" };
            let want = ol::area(&b.cuts[0].loops[0]) + ol::area(&b.cuts[1].loops[0]);
            assert!((found[name] * u - want).abs() < 0.02, "{} {want}", found[name] * u);
            assert!((found["CUT_THROUGH"] * u - ol::area(&b.cuts[2].loops[0])).abs() < 0.02);
            assert!(found["LABELS"] > 0.0 && found["FOAM_EDGE"] * u > 239_000.0);
        }
    }

    #[test]
    fn paper_covers_the_board() {
        let f = board();
        for a4 in [false, true] {
            let s = paper(&f, None, a4).unwrap();
            let pages = s.matches("/Type /Page /Parent").count();
            assert!((4..=9).contains(&pages), "{pages}");
            assert_eq!(paper(&f, Some("1"), a4).unwrap().matches("/Type /Page /Parent").count(), 1);
            // Every object is where the index says.
            let x: usize = s.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
            for (i, l) in s[x..].lines().skip(3).take_while(|l| l.ends_with("n ")).enumerate() {
                let at: usize = l[..10].parse().unwrap();
                assert!(s[at..].starts_with(&format!("{} 0 obj", i + 1)));
            }
        }
    }

    #[test]
    fn quarter_curves_stay_on_the_arc() {
        for c in curves([10.0, 0.0], [-10.0, 0.0], 1.0) {
            assert!((c[2][0].hypot(c[2][1]) - 10.0).abs() < 1e-9);
        }
        assert!(svg(&board()).unwrap().matches("<path").count() > 8);
    }
}
