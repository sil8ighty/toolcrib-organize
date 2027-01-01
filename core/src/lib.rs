//! ToolCrib Organizer core: sizes in, build recipe out. No drawing and no
//! geometry engine in here, so it runs the same in a browser or a desktop app.

pub mod bin;
pub mod blocks;
pub mod bounds;
pub mod boxes;
pub mod colors;
pub mod cutter;
pub mod drawer;
pub mod foam;
pub mod hand;
pub mod layout;
pub mod magnets;
pub mod outline;
pub mod rail;
pub mod rails;
pub mod photo;
pub mod recipe;
pub mod rim;
pub mod shape;
pub mod sheet;
pub mod sizing;
pub mod slant;
pub mod split;
pub mod steps;
pub mod text;
pub mod texture;
pub mod tools;
pub mod trace;
pub mod units;
pub mod wall;

use drawer::{Drawer, Item};
use recipe::{Note, Part, Reference};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use units::Unit;

pub static TOOLS: &str = include_str!("../data/tools.json");

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Design {
    Bin(Box<bin::Bin>),
    Socket(tools::Rack),
    Wrench(tools::Rack),
    Collet(tools::Rack),
    Cutter(tools::Rack),
    Hand(tools::Rack),
    Slant(tools::Rack),
    /// A shelf on the wall that tools hang from.
    Rail(tools::Rack),
    /// Rows of holes that rise toward the back.
    Steps(tools::Rack),
    Box(boxes::Boxed),
}

#[derive(Serialize)]
pub struct Output {
    pub parts: Vec<Part>,
    pub refs: Vec<Reference>,
    pub rows: Vec<tools::Resolved>,
    /// Outside size in mm.
    pub size: [f64; 3],
    /// Left, front, right and back limits, tools included, from the centre.
    pub reach: [f64; 4],
    /// Highest point, tools included.
    pub top: f64,
    /// Height of the one filament change that colors every label, if one does.
    pub swap: Option<f64>,
    /// Height of the filament change that starts the colored rim.
    pub rim: Option<f64>,
    /// Where the base's own color ends.
    pub base: Option<f64>,
    /// Every section here that can have a color.
    pub zones: Vec<&'static str>,
    pub notes: Vec<Note>,
    /// Where others like it go beside it.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nest: Vec<boxes::Beside>,
}

/// The same design ready for a back, when it is to hang on a wall. Its feet go,
/// and the depth asked for leaves room for the plate.
fn hung(d: &Design) -> Option<Design> {
    let rack = |r: &tools::Rack| {
        let mut r = r.clone();
        r.base.kind = "flat".into();
        r.base.magnets = false;
        if r.depth > 0.0 {
            r.depth = (r.depth - r.wall.thick()).max(1.0);
        }
        r
    };
    Some(match d {
        Design::Bin(b) if b.wall_back.on() => {
            let mut b = b.clone();
            b.base.kind = "flat".into();
            b.base.magnets = false;
            b.depth = (b.depth - b.wall_back.thick()).max(1.0);
            // Nothing on the back shows, and holes there would be shut.
            b.textured[1] = false;
            b.cutouts[1] = false;
            b.sides[0].clear();
            Design::Bin(b)
        }
        Design::Socket(r) if r.wall.on() => Design::Socket(rack(r)),
        Design::Collet(r) if r.wall.on() => Design::Collet(rack(r)),
        Design::Cutter(r) if r.wall.on() => Design::Cutter(rack(r)),
        Design::Slant(r) if r.wall.on() => Design::Slant(rack(r)),
        Design::Steps(r) if r.wall.on() => Design::Steps(rack(r)),
        Design::Rail(r) => {
            let mut r = r.clone();
            // It is no use without a wall.
            if !r.wall.on() {
                r.wall.hang = "screws".into();
            }
            Design::Rail(rack(&r))
        }
        _ => return None,
    })
}

/// Labels in a color of their own stand on the body, or fill what is sunk.
fn lettered(d: &Design) -> Option<Design> {
    let on = |p: &colors::Colors, style: &mut String, bin: bool| {
        // A bin's labels always show.
        let now = if bin && style == "none" { "raised" } else { style.as_str() };
        let to = match now {
            _ if !p.colors.contains_key("text") => now,
            "raised" => "top",
            "engraved" => "inlay",
            _ => now,
        };
        if to == style {
            return false;
        }
        *style = to.to_string();
        true
    };
    let mut d = d.clone();
    let changed = match &mut d {
        Design::Bin(b) => on(&b.paint, &mut b.label_style, true),
        Design::Socket(r) | Design::Wrench(r) | Design::Collet(r) | Design::Cutter(r) | Design::Hand(r) | Design::Slant(r) | Design::Rail(r) | Design::Steps(r) => {
            on(&r.paint, &mut r.label_style, false)
        }
        Design::Box(_) => false,
    };
    changed.then_some(d)
}

pub fn build(d: &Design) -> Result<Output, String> {
    let own = lettered(d);
    let d = own.as_ref().unwrap_or(d);
    let ready = hung(d);
    let d = ready.as_ref().unwrap_or(d);
    let (mut parts, mut refs, rows, mut size, mut notes, swap, tall, rim, body) = match d {
        Design::Bin(b) => {
            let o = b.build()?;
            (o.parts, vec![], vec![], o.size, o.notes, o.swap, None, &b.rim, o.body)
        }
        Design::Socket(r) | Design::Wrench(r) | Design::Collet(r) | Design::Cutter(r) | Design::Hand(r) | Design::Slant(r) | Design::Rail(r) | Design::Steps(r) => {
            let o = match d {
                Design::Socket(_) => r.within(tools::Rack::sockets),
                Design::Wrench(_) => r.within(tools::Rack::wrenches),
                Design::Cutter(_) => r.within(tools::Rack::cutters),
                Design::Hand(_) => r.within(tools::Rack::hand_tools),
                Design::Slant(_) => r.within(tools::Rack::slanted),
                Design::Rail(_) => r.within(tools::Rack::railed),
                Design::Steps(_) => r.within(tools::Rack::stepped),
                _ => r.within(tools::Rack::collets),
            }?;
            let body = (r.base.z0() + 1.0, o.top);
            (o.parts, o.refs, o.rows, o.size, o.notes, o.swap, o.tall, &r.rim, body)
        }
        Design::Box(b) => {
            let mut o = b.build()?;
            let mut zones = b.paint.split(&mut o.parts, &mut o.notes);
            // A case is a base and a lid already.
            let base = if b.shape == "case" {
                None
            } else {
                zones.insert("base");
                let usual = o.parts.iter().filter(|p| p.zone == "body").map(|p| bounds::of(&p.node)[1][2]).fold(0.0, f64::max);
                b.paint.stand(&mut o.parts, b.foot(), usual, &mut o.notes)
            };
            return Ok(Output {
                parts: o.parts,
                refs: vec![],
                rows: vec![],
                size: o.size,
                reach: o.reach,
                top: o.size[2],
                swap: None,
                rim: None,
                base,
                zones: colors::sorted(&zones),
                notes: o.notes,
                nest: o.nest,
            });
        }
    };
    if ready.is_some() {
        let (hang, back) = match d {
            Design::Bin(b) => {
                let e = recipe::Edge::parse(&b.edge, b.edge_size).size();
                (&b.wall_back, wall::Body { backs: 1, top: size[2], lap: (b.wall / 2.0).min(0.6), under: 1.5 + e, clear: true })
            }
            Design::Socket(r) | Design::Collet(r) | Design::Cutter(r) | Design::Slant(r) | Design::Rail(r) | Design::Steps(r) => {
                let e = r.edges().size();
                (&r.wall, wall::Body { backs: usize::MAX, top: body.1, lap: (e + 0.4).max(0.8), under: 0.6 + e, clear: false })
            }
            _ => unreachable!(),
        };
        let t = hang.thick();
        let h = hang.fit(&mut parts, &mut refs, &back, -t / 2.0, &mut notes)?;
        size = [size[0].max(if parts.iter().filter(|p| p.role == "print").count() == 1 { wall::LEAST } else { 0.0 }), size[1] + t, size[2].max(h)];
    }
    // Blocks come in several heights, so one rim height can't suit them.
    let plain = matches!(d, Design::Wrench(r) | Design::Hand(r) if r.hold == "blocks");
    let (paint, foot) = match d {
        Design::Bin(b) => (&b.paint, b.base.foot()),
        Design::Socket(r) | Design::Wrench(r) | Design::Collet(r) | Design::Cutter(r) | Design::Hand(r) | Design::Slant(r) | Design::Rail(r) | Design::Steps(r) => (&r.paint, r.base.foot()),
        Design::Box(_) => unreachable!(),
    };
    let mut zones = paint.split(&mut parts, &mut notes);
    zones.insert("base");
    if !plain {
        zones.insert("rim");
    }
    let rim = if plain { None } else { rim.paint(&mut parts, body.0, body.1, &mut notes) };
    let base = paint.stand(&mut parts, foot, rim.unwrap_or(body.1), &mut notes);
    // Pieces of one holder have much the same to say.
    let mut said = std::collections::HashSet::new();
    notes.retain(|n| said.insert(n.text.clone()));
    let all = parts.iter().filter(|p| p.name != wall::HOOK).map(|p| &p.node).chain(refs.iter().map(|r| &r.node));
    let [lo, hi] = all.fold(bounds::EMPTY, |b, n| bounds::join(b, bounds::of(n)));
    Ok(Output {
        parts,
        refs,
        rows,
        size,
        reach: [lo[0], lo[1], hi[0], hi[1]],
        top: tall.map_or(hi[2], |t| t.max(size[2])),
        swap,
        rim,
        base,
        zones: colors::sorted(&zones),
        notes,
        nest: vec![],
    })
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "lowercase")]
enum Request {
    Build {
        design: Box<Design>,
    },
    /// How many cutters of one row go in the holder's width and depth.
    Most {
        rack: Box<tools::Rack>,
        row: usize,
    },
    Defaults,
    /// Small drawings of every font, texture and outline to pick from.
    Samples,
    Tools,
    Length {
        text: String,
        unit: String,
    },
    Nominal {
        size: String,
        system: String,
    },
    Sizes {
        text: String,
        system: String,
    },
    Plan {
        drawer: Drawer,
        items: Vec<Item>,
    },
    Plates {
        drawer: Drawer,
        bed: [f64; 2],
    },
    Snap {
        drawer: Drawer,
        items: Vec<Item>,
        item: Item,
    },
    Spot {
        drawer: Drawer,
        items: Vec<Item>,
        item: Item,
    },
    Fill {
        drawer: Drawer,
        items: Vec<Item>,
        want: [f64; 2],
        clearance: f64,
    },
    Trays {
        drawer: Drawer,
        items: Vec<Item>,
        longest: f64,
    },
    Stretch {
        drawer: Drawer,
        items: Vec<Item>,
        ask: layout::Stretch,
    },
    Draw {
        drawer: Drawer,
        items: Vec<Item>,
        from: [f64; 2],
        to: [f64; 2],
        clearance: f64,
        step: f64,
    },
    Room {
        drawer: Drawer,
        items: Vec<Item>,
        at: [f64; 2],
        clearance: f64,
        bed: [f64; 2],
    },
    Arrange {
        drawer: Drawer,
        items: Vec<Item>,
        id: String,
        by: [f64; 2],
        link: bool,
    },
    Wall {
        drawer: Drawer,
        items: Vec<Item>,
        item: Item,
        sides: [bool; 4],
    },
    Fit {
        drawer: Drawer,
        at: drawer::Rect,
        half: bool,
        clearance: f64,
    },
    Carry {
        drawer: Drawer,
        next: Drawer,
        items: Vec<Item>,
        bed: [f64; 2],
    },
    Grow {
        drawer: Drawer,
        items: Vec<Item>,
        id: String,
    },
    Cover {
        drawer: Drawer,
        items: Vec<Item>,
        want: [f64; 2],
        bed: [f64; 2],
    },
    /// Pockets, labels and warnings of a foam board.
    Foam {
        foam: Box<foam::Foam>,
    },
    /// Its solid parts: by color to look at, or whole to make.
    Solid {
        foam: Box<foam::Foam>,
        whole: bool,
        bed: Option<[f64; 2]>,
    },
    Place {
        foam: Box<foam::Foam>,
        item: foam::Item,
    },
    Pack {
        foam: Box<foam::Foam>,
    },
    /// "dxf", "svg" or "pdf"
    Sheet {
        foam: Box<foam::Foam>,
        format: String,
        inch: bool,
        only: Option<String>,
    },
    /// Scale and camera from something of known size in a photo.
    View {
        known: photo::Known,
        lens: photo::Lens,
    },
    /// Traced pixels as a tool in millimetres.
    Shape {
        view: photo::View,
        pts: Vec<[f64; 2]>,
        thick: f64,
        tol: f64,
        #[serde(default)]
        straight: bool,
    },
}

/// Requests that come with a picture.
#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "lowercase")]
enum Seen {
    Find {
        ask: trace::Ask,
    },
    Settle {
        w: usize,
        h: usize,
        pts: [[f64; 2]; 4],
    },
    /// One tool cut out of the photo, straightened and seen from above.
    Lift {
        w: usize,
        h: usize,
        view: photo::View,
        at: [f64; 2],
        turn: f64,
        up: f64,
        /// Left, front, right and back in the tool's own millimetres.
        area: [f64; 4],
        /// Pixels in a millimetre.
        fine: f64,
    },
}

/// SVG path of closed outlines, y down.
fn drawn<'a>(loops: impl IntoIterator<Item = &'a recipe::Loop>, tall: f64) -> String {
    use std::fmt::Write;
    let mut s = String::new();
    for l in loops {
        let mut from = l.start;
        let _ = write!(s, "M{:.2} {:.2}", from[0], tall - from[1]);
        for q in &l.segs {
            match q {
                recipe::Seg::Line(p) => {
                    let _ = write!(s, "L{:.2} {:.2}", p[0], tall - p[1]);
                    from = *p;
                }
                recipe::Seg::Arc(m, p) => {
                    // The curve with these ends that passes through the middle point.
                    let c = [0, 1].map(|k| 2.0 * m[k] - (from[k] + p[k]) / 2.0);
                    let _ = write!(s, "Q{:.2} {:.2} {:.2} {:.2}", c[0], tall - c[1], p[0], tall - p[1]);
                    from = *p;
                }
            }
        }
        s.push('Z');
    }
    s
}

fn samples() -> Value {
    let fonts: Vec<Value> = text::FONTS
        .iter()
        .filter_map(|(id, name, _)| {
            let t = text::layout(id, name, 10.0)?;
            let l: Vec<_> = t.outlines(t.width / 2.0, 5.0, 0.0).into_iter().flatten().collect();
            Some(json!({ "id": id, "name": name, "w": t.width, "d": drawn(&l, 10.0) }))
        })
        .collect();
    let textures: Vec<Value> = texture::KINDS.iter().map(|(id, name)| json!({ "id": id, "name": name, "d": drawn(&texture::swatch(id, 48.0, 30.0), 30.0) })).collect();
    let outlines: Vec<Value> = shape::KINDS
        .iter()
        .map(|(id, name, d)| {
            let s = shape::Shape::new(id, 30.0, 30.0 * d, 3.0);
            json!({ "id": id, "name": name, "ratio": d, "d": drawn([&s.outline(0.0)], 0.0) })
        })
        .collect();
    json!({ "fonts": fonts, "textures": textures, "outlines": outlines, "forms": hand::FORMS, "rails": rail::FORMS, "stands": steps::FORMS })
}

fn handle(input: &[u8]) -> Result<Value, String> {
    let to = |v: Result<Value, serde_json::Error>| v.map_err(|e| e.to_string());
    match serde_json::from_slice(input).map_err(|e| e.to_string())? {
        Request::Build { design } => to(serde_json::to_value(build(&design)?)),
        Request::Most { rack, row } => rack.most(row).map(|n| json!(n)),
        Request::Defaults => Ok(json!({ "bin": bin::Bin::default(), "rack": tools::Rack::default(), "drawer": Drawer::default(), "foam": foam::Foam::default(), "box": boxes::Boxed::default() })),
        Request::Samples => Ok(samples()),
        Request::Tools => to(serde_json::from_str(TOOLS)),
        Request::Length { text, unit } => units::parse_len(&text, Unit::parse(&unit))
            .map(|v| json!(v))
            .ok_or("That is not a length".into()),
        Request::Nominal { size, system } => sizing::nominal(&size, Unit::parse(&system))
            .map(|v| json!(v))
            .ok_or("That is not a size".into()),
        Request::Sizes { text, system } => sizing::expand(&text, Unit::parse(&system)).map(|v| json!(v)),
        Request::Plan { drawer, items } => to(serde_json::to_value(drawer.plan(&items)?)),
        Request::Plates { drawer, bed } => drawer
            .plates(bed)
            .map(|(pieces, notes)| json!({ "pieces": pieces, "notes": notes })),
        Request::Snap { drawer, items, item } => to(serde_json::to_value(drawer.snap(&items, &item)?)),
        Request::Spot { drawer, items, item } => to(serde_json::to_value(drawer.spot(&items, &item)?)),
        Request::Fill {
            drawer,
            items,
            want,
            clearance,
        } => to(serde_json::to_value(drawer.fill_bins(&items, want, clearance)?)),
        Request::Trays { drawer, items, longest } => to(serde_json::to_value(drawer.trays(&items, longest)?)),
        Request::Stretch { drawer, items, ask } => to(serde_json::to_value(drawer.stretch(&items, &ask)?)),
        Request::Draw {
            drawer,
            items,
            from,
            to: end,
            clearance,
            step,
        } => to(serde_json::to_value(drawer.draw(&items, from, end, clearance, step)?)),
        Request::Room {
            drawer,
            items,
            at,
            clearance,
            bed,
        } => to(serde_json::to_value(drawer.room(&items, at, clearance, bed)?)),
        Request::Arrange {
            drawer,
            items,
            id,
            by,
            link,
        } => to(serde_json::to_value(drawer.arrange(&items, &id, by, link)?)),
        Request::Wall {
            drawer,
            items,
            item,
            sides,
        } => to(serde_json::to_value(drawer.to_wall(
            &items,
            &item.id,
            item.body(),
            item.clearance,
            sides,
        ))),
        Request::Fit {
            drawer,
            at,
            half,
            clearance,
        } => to(serde_json::to_value(drawer.fit(at, half, clearance))),
        Request::Carry { drawer, next, items, bed } => to(serde_json::to_value(drawer.carry(&next, &items, bed)?)),
        Request::Grow { drawer, items, id } => to(serde_json::to_value(drawer.grow(&items, &id)?)),
        Request::Cover { drawer, items, want, bed } => to(serde_json::to_value(drawer.cover(&items, want, bed)?)),
        Request::Foam { foam } => to(serde_json::to_value(foam.board()?)),
        Request::Solid { foam, whole, bed } => to(serde_json::to_value(if whole { foam.whole(bed)? } else { foam.parts()? })),
        Request::Place { foam, item } => foam.spot(&item).map(|p| json!(p)),
        Request::Pack { foam } => foam.arrange().map(|(items, left)| json!({ "items": items, "left": left })),
        Request::Sheet { foam, format, inch, only } => match format.as_str() {
            "dxf" => sheet::dxf(&foam, inch),
            "svg" => sheet::svg(&foam),
            _ => sheet::paper(&foam, only.as_deref(), !inch),
        }
        .map(|s| json!(s)),
        Request::View { known, lens } => to(serde_json::to_value(photo::view(&known, &lens)?)),
        Request::Shape { view, pts, thick, tol, straight } => to(serde_json::to_value(photo::shape(&view, &pts, thick, tol, straight)?)),
    }
}

/// JSON in, JSON out: `{"ok": ...}` or `{"error": "..."}`.
pub fn call(input: &[u8]) -> Vec<u8> {
    let v = match handle(input) {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    };
    v.to_string().into_bytes()
}

fn see(head: &[u8], data: &[u8]) -> Result<(Value, Vec<u8>), String> {
    let to = |v: Result<Value, serde_json::Error>| v.map(|v| (v, vec![])).map_err(|e| e.to_string());
    match serde_json::from_slice(head).map_err(|e| e.to_string())? {
        Seen::Find { ask } => {
            let n = ask.w * ask.h * 4;
            if data.len() < n {
                return Err("The photo is incomplete.".into());
            }
            let marks = ask.marks.then(|| &data[n..]);
            to(serde_json::to_value(trace::find(&ask, &data[..n], marks)?))
        }
        Seen::Settle { w, h, pts } => to(serde_json::to_value(trace::settle(w, h, data, pts)?)),
        Seen::Lift {
            w,
            h,
            view,
            at,
            turn,
            up,
            area,
            fine,
        } => {
            let (ow, oh) = (((area[2] - area[0]) * fine).round() as usize, ((area[3] - area[1]) * fine).round() as usize);
            if data.len() < w * h * 4 || ow == 0 || oh == 0 || ow * oh > 9_000_000 {
                return Err("That picture can’t be made.".into());
            }
            let (back, (s, c)) = (photo::invert(&view.m), turn.to_radians().sin_cos());
            let mut out = vec![0u8; ow * oh * 4];
            for y in 0..oh {
                for x in 0..ow {
                    let (u, v) = (area[0] + (x as f64 + 0.5) / fine, area[3] - (y as f64 + 0.5) / fine);
                    let p = view.pixel(&back, [at[0] + u * c - v * s, at[1] + u * s + v * c], up);
                    let (px, py) = (p[0] - 0.5, p[1] - 0.5);
                    if px < 0.0 || py < 0.0 || px >= w as f64 - 1.0 || py >= h as f64 - 1.0 {
                        continue;
                    }
                    let (i, j) = (px as usize, py as usize);
                    let (fx, fy) = (px - i as f64, py - j as f64);
                    let q = |a: usize, b: usize, k: usize| data[((j + b) * w + i + a) * 4 + k] as f64;
                    for k in 0..3 {
                        let t = q(0, 0, k) * (1.0 - fx) + q(1, 0, k) * fx;
                        let b = q(0, 1, k) * (1.0 - fx) + q(1, 1, k) * fx;
                        out[(y * ow + x) * 4 + k] = (t * (1.0 - fy) + b * fy).round() as u8;
                    }
                    out[(y * ow + x) * 4 + 3] = 255;
                }
            }
            Ok((json!([ow, oh]), out))
        }
    }
}

/// The same for pictures. In and out: a four-byte length, that much JSON, then
/// raw bytes.
pub fn look(input: &[u8]) -> Vec<u8> {
    let split = input.get(..4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize);
    let (v, data) = match split.filter(|n| *n <= input.len() - 4) {
        Some(n) => see(&input[4..4 + n], &input[4 + n..]).map_or_else(|e| (json!({ "error": e }), vec![]), |(v, d)| (json!({ "ok": v }), d)),
        None => (json!({ "error": "That request is damaged." }), vec![]),
    };
    let head = v.to_string().into_bytes();
    let mut out = (head.len() as u32).to_le_bytes().to_vec();
    out.extend(head);
    out.extend(data);
    out
}

// The browser side: ask for a buffer, fill it, call, read the reply, free it.

#[unsafe(no_mangle)]
pub extern "C" fn core_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()) as *mut u8
}

/// # Safety
/// `ptr` and `len` must come from `core_alloc` or `core_call`, once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_free(ptr: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// Returns the reply's address in the high half and its length in the low half.
///
/// # Safety
/// `ptr` and `len` must describe a buffer from `core_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_call(ptr: *const u8, len: usize) -> u64 {
    let out = call(unsafe { std::slice::from_raw_parts(ptr, len) }).into_boxed_slice();
    let len = out.len() as u64;
    ((Box::into_raw(out) as *mut u8 as usize as u64) << 32) | len
}

/// Like `core_call`, for requests that come with a picture.
///
/// # Safety
/// `ptr` and `len` must describe a buffer from `core_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_look(ptr: *const u8, len: usize) -> u64 {
    let out = look(unsafe { std::slice::from_raw_parts(ptr, len) }).into_boxed_slice();
    let len = out.len() as u64;
    ((Box::into_raw(out) as *mut u8 as usize as u64) << 32) | len
}
