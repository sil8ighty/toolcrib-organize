//! ToolCrib Organizer core: sizes in, build recipe out. No drawing and no
//! geometry engine in here, so it runs the same in a browser or a desktop app.

pub mod bin;
pub mod bounds;
pub mod cutter;
pub mod drawer;
pub mod layout;
pub mod rails;
pub mod recipe;
pub mod rim;
pub mod sizing;
pub mod text;
pub mod tools;
pub mod units;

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
    pub notes: Vec<Note>,
}

pub fn build(d: &Design) -> Result<Output, String> {
    let (mut parts, refs, rows, size, mut notes, swap, tall, rim, body) = match d {
        Design::Bin(b) => {
            let o = b.build()?;
            (o.parts, vec![], vec![], o.size, o.notes, o.swap, None, &b.rim, o.body)
        }
        Design::Socket(r) | Design::Wrench(r) | Design::Collet(r) | Design::Cutter(r) => {
            let o = match d {
                Design::Socket(_) => r.sockets(),
                Design::Wrench(_) => r.wrenches(),
                Design::Cutter(_) => r.cutters(),
                _ => r.collets(),
            }?;
            let body = (r.base.z0() + 1.0, o.size[2] - r.proud());
            (o.parts, o.refs, o.rows, o.size, o.notes, o.swap, o.tall, &r.rim, body)
        }
    };
    let rim = rim.paint(&mut parts, body.0, body.1, &mut notes);
    let all = parts.iter().map(|p| &p.node).chain(refs.iter().map(|r| &r.node));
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
        notes,
    })
}

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "lowercase")]
enum Request {
    Build {
        design: Box<Design>,
    },
    Defaults,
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
}

fn handle(input: &[u8]) -> Result<Value, String> {
    let to = |v: Result<Value, serde_json::Error>| v.map_err(|e| e.to_string());
    match serde_json::from_slice(input).map_err(|e| e.to_string())? {
        Request::Build { design } => to(serde_json::to_value(build(&design)?)),
        Request::Defaults => Ok(json!({ "bin": bin::Bin::default(), "rack": tools::Rack::default(), "drawer": Drawer::default() })),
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
