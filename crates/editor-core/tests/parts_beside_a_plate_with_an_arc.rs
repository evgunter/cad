//! **Two parts that touch along straight edges are read alike whether or not
//! an arc is elsewhere in the outline of a flat face of theirs**
//! (`crates/topo/README.md`): a block stands beside and above a plate, or
//! beside it and level with it, and an arc away from the block changes neither
//! the rows nor the findings. Each scene is read as it is drawn and turned as
//! a whole.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, insert, len};
use editor_core::{
    EvalOptions, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId,
};
use geom_core::{RigidMotion, Tol};

/// A row of the check: how the two cells stand to each other.
const TOUCH: &str = "OnCarrier";

fn circle(at: [f64; 2], r: f64) -> LoopProgram<editor_core::Formula> {
    LoopProgram::Circle {
        centre: at.map(len),
        radius: len(r),
    }
}

/// The rectangle from `lo` to `hi`.
fn rect(lo: [f64; 2], hi: [f64; 2]) -> LoopProgram<editor_core::Formula> {
    LoopProgram::Rectangle {
        centre: [len(0.5 * (lo[0] + hi[0])), len(0.5 * (lo[1] + hi[1]))],
        width: len(hi[0] - lo[0]),
        height: len(hi[1] - lo[1]),
    }
}

/// `loops` extruded by `high` from the ground.
fn extruded(
    doc: ProfileDoc,
    loops: Vec<LoopProgram<editor_core::Formula>>,
    high: f64,
) -> (ProfileDoc, RecipeNodeId) {
    let program = ProfileProgram {
        loops: loops.into_iter().map(Into::into).collect(),
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile) = insert(doc, Node::Profile(program));
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(high),
        slide: editor_core::straight(),
    };
    insert(doc, extrude)
}

/// An outline with straight sides, and where it holds an arc.
#[derive(Clone, Copy, Debug)]
enum Arc {
    /// Nowhere.
    None,
    /// At one corner of the rectangle, rounded by this radius: `(x, y)` says
    /// whether the corner is at the high end along each.
    Corner([bool; 2], f64),
    /// Round a hole through it.
    Hole([f64; 2], f64),
}

/// A block over the rectangle from `lo` to `hi`, from `foot` up by `high`.
#[derive(Clone, Copy, Debug)]
struct Block {
    lo: [f64; 2],
    hi: [f64; 2],
    foot: f64,
    high: f64,
    arc: Arc,
}

/// The plate, 4 × 3 × 1 with a corner at the origin.
const fn plate(arc: Arc) -> Block {
    Block {
        lo: [0.0; 2],
        hi: [4.0, 3.0],
        foot: 0.0,
        high: 1.0,
        arc,
    }
}

/// The upright edge of `body` at `(x, y)`.
fn upright(doc: &ProfileDoc, body: RecipeNodeId, at: [f64; 2]) -> editor_core::StableName {
    let ev = fixture::run(doc, &EvalOptions::default());
    editor_core::all_edges(&ev, body)
        .into_iter()
        .find(|name| {
            let e = editor_core::edge_frame(&ev, body, name).expect("a frame");
            e.axis.z.abs() > 0.5 && (e.origin.x - at[0]).hypot(e.origin.y - at[1]) < 1e-9
        })
        .expect("an upright edge there")
}

/// The scene as drawn, or turned about an axis on no world one, and lifted
/// first by `up`.
fn turned(by: bool, up: f64) -> RigidMotion<f64> {
    let lift = RigidMotion::translation(geom_core::Vec3::new(0.0, 0.0, up)).unwrap();
    if !by {
        return lift;
    }
    let shift = [0.1, 0.2, 0.3];
    editor_core::rotate_then_translate([0.6, -0.3, 0.7], 0.8, shift, fixture::band())
        .expect("an axis with a direction")
        .compose(lift)
        .unwrap()
}

/// `block` in the document, turned as a whole.
fn placed(doc: ProfileDoc, block: &Block, turn: bool) -> ProfileDoc {
    let outline = rect(block.lo, block.hi);
    let (doc, body) = match block.arc {
        Arc::None => extruded(doc, vec![outline], block.high),
        Arc::Hole(at, r) => extruded(doc, vec![outline, circle(at, r)], block.high),
        Arc::Corner(high, r) => {
            let (doc, raw) = extruded(doc, vec![outline], block.high);
            let at = [0, 1].map(|k| if high[k] { block.hi[k] } else { block.lo[k] });
            let corner = upright(&doc, raw, at);
            let fillet = Node::Fillet {
                radius: len(r),
                selection: Operand::select(raw, vec![corner]),
            };
            insert(doc, fillet)
        }
    };
    fixture::in_world(doc, body, &turned(turn, block.foot)).0
}

/// The check's rows of `parts`, and its findings in words.
fn read(parts: [&Block; 2], turn: bool) -> (Vec<String>, Vec<String>) {
    let doc = ProfileDoc::empty_derived("parts-beside-a-plate", Tol::witness());
    let doc = parts.into_iter().fold(doc, |doc, b| placed(doc, b, turn));
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    let mut rows: Vec<String> = crate::coincidence_door::at_rest_rows(&doc, &ev)
        .iter()
        .map(|(_, row)| format!("{:?}", row.relation))
        .collect();
    rows.sort();
    let findings = fixture::at_rest(&doc, &ev).expect("the product gathers");
    (rows, findings.iter().map(ToString::to_string).collect())
}
#[test]
fn arcs_probe() {
    let eps = Tol::witness().eps();
    let h = 30.0 * eps;
    let plates = [
        Arc::None,
        Arc::Corner([true, false], 0.25),
        Arc::Hole([3.2, 1.2], 0.3),
    ];
    let show = |what: &str, p: [&Block; 2]| {
        for turn in [false, true] {
            let (rows, found) = read(p, turn);
            println!("ARCS {what} turn {turn}: {rows:?} / {}", found.len());
            let mut by = std::collections::BTreeMap::new();
            for f in &found {
                *by.entry(f.chars().take(230).collect::<String>())
                    .or_insert(0) += 1;
            }
            for (f, n) in by {
                println!("      {n} x {f}");
            }
        }
    };
    for arc in plates {
        for (dy, dz) in [
            (0.0, 0.0),
            (-h, -h),
            (-h, 0.0),
            (h, 0.0),
            (0.0, -h),
            (0.0, h),
            (3.0 * eps, 0.0),
            (-3.0 * eps, 0.0),
            (-3.0 * eps, -3.0 * eps),
            (-3.0 * eps, -h),
            (-h, -3.0 * eps),
        ] {
            let b = Block {
                lo: [1.0, 3.0 + dy],
                hi: [2.0, 4.0],
                foot: 1.0 + dz,
                high: 0.5,
                arc: Arc::None,
            };
            show(
                &format!("above-beside {arc:?} dy {} dz {}", dy / eps, dz / eps),
                [&plate(arc), &b],
            );
        }
        for dy in [0.0, -h, h] {
            let b = Block {
                lo: [1.0, 3.0 + dy],
                hi: [2.0, 4.0],
                foot: 0.0,
                high: 1.0,
                arc: Arc::None,
            };
            show(&format!("level {arc:?} dy {}", dy / eps), [&plate(arc), &b]);
        }
        let corner = Block {
            lo: [4.0, 3.0],
            hi: [5.0, 4.0],
            foot: 1.0,
            high: 0.5,
            arc: Arc::None,
        };
        show(&format!("at a corner {arc:?}"), [&plate(arc), &corner]);
        for mine in [Arc::Corner([true, true], 0.2), Arc::Hole([1.5, 3.6], 0.2)] {
            let b = Block {
                lo: [1.0, 3.0],
                hi: [2.0, 4.0],
                foot: 1.0,
                high: 0.5,
                arc: mine,
            };
            show(&format!("both {arc:?} {mine:?}"), [&plate(arc), &b]);
        }
        let b = Block {
            lo: [3.0, 3.0],
            hi: [5.0, 4.0],
            foot: 1.0,
            high: 0.5,
            arc: Arc::None,
        };
        show(&format!("past the end {arc:?}"), [&plate(arc), &b]);
        let b = Block {
            lo: [4.0, -1.0],
            hi: [5.0, 1.0],
            foot: 1.0,
            high: 0.5,
            arc: Arc::None,
        };
        show(&format!("beside the arc's side {arc:?}"), [&plate(arc), &b]);
    }
}
