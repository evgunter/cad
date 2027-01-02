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

/// What an overlap's finding says.
const OVERLAP: &str = " overlap, bounded by ";

fn circle(at: [f64; 2], r: f64) -> LoopProgram<editor_core::Formula> {
    LoopProgram::Circle {
        centre: at.map(len).into(),
        radius: len(r),
    }
}

/// The rectangle from `lo` to `hi`.
fn rect(lo: [f64; 2], hi: [f64; 2]) -> LoopProgram<editor_core::Formula> {
    LoopProgram::Rectangle {
        centre: [len(0.5 * (lo[0] + hi[0])), len(0.5 * (lo[1] + hi[1]))].into(),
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
    said(&parts.into_iter().fold(doc, |doc, b| placed(doc, b, turn)))
}

/// [`read`] of a document.
fn said(doc: &ProfileDoc) -> (Vec<String>, Vec<String>) {
    let ev = fixture::run(doc, &EvalOptions::default());
    assert_eq!(crate::corpus::failures(&ev), Vec::<String>::new());
    let mut rows: Vec<String> = crate::coincidence_door::at_rest_rows(doc, &ev)
        .iter()
        .map(|(_, row)| format!("{:?}", row.relation))
        .collect();
    rows.sort();
    let findings = fixture::at_rest(doc, &ev).expect("the product gathers");
    (rows, findings.iter().map(ToString::to_string).collect())
}

/// The plate's outlines with an arc: a corner rounded, and a round hole.
const ARCS: [Arc; 2] = [Arc::Corner([true, false], 0.25), Arc::Hole([3.2, 1.2], 0.3)];

/// The two places of a scene.
const TURNS: [bool; 2] = [false, true];

/// A block over `x` and `y`, from `foot` up by `high`.
const fn block(x: [f64; 2], y: [f64; 2], foot: f64, high: f64, arc: Arc) -> Block {
    Block {
        lo: [x[0], y[0]],
        hi: [x[1], y[1]],
        foot,
        high,
        arc,
    }
}

/// The scene is quiet, with `rows` on record.
fn quiet(parts: [&Block; 2], turn: bool, rows: &[&str]) {
    let (said, findings) = read(parts, turn);
    let what = format!("{parts:?}, turned {turn}");
    assert_eq!(findings, Vec::<String>::new(), "{what}");
    assert_eq!(said, rows, "{what}");
}

/// Each of `parts` with an arc somewhere in an outline, as they stand without
/// one: the block above and beside the plate, the foot of its side on the edge
/// of the plate's top.
fn above_and_beside(plate_arc: Arc, block_arc: Arc) {
    let b = block([1.0, 2.0], [3.0, 4.0], 1.0, 0.5, block_arc);
    for turn in TURNS {
        quiet([&plate(plate_arc), &b], turn, &[TOUCH; 3]);
    }
}

/// **One scene, one place: an arc away from the edge that the two share
/// leaves the contact on record and nothing to say.** Red where the two flat
/// faces on one plane are not read as sharing no area, or where a pair of
/// flat faces with an arc is refused though no arc is near the other.
#[test]
fn a_block_beside_a_plate_with_a_hole_is_on_record() {
    let b = block([1.0, 2.0], [3.0, 4.0], 1.0, 0.5, Arc::None);
    quiet([&plate(ARCS[1]), &b], false, &[TOUCH; 3]);
}

/// **An arc in the plate's outline changes nothing for a block above and
/// beside it.**
#[test]
fn an_arc_in_the_plate_changes_nothing_for_a_block_beside_it() {
    for arc in [Arc::None, ARCS[0], ARCS[1]] {
        above_and_beside(arc, Arc::None);
    }
}

/// **Nor does one in the block's foot**, whose corners stand on the plate's
/// edge, in the one outline or in both. Red where a corner of a flat face
/// with an arc elsewhere has no reading.
#[test]
fn an_arc_in_the_blocks_foot_changes_nothing() {
    let of_foot = [Arc::Corner([true, true], 0.2), Arc::Hole([1.5, 3.6], 0.2)];
    for (plate_arc, block_arc) in [
        (Arc::None, of_foot[0]),
        (Arc::None, of_foot[1]),
        (ARCS[0], of_foot[1]),
        (ARCS[1], of_foot[0]),
    ] {
        above_and_beside(plate_arc, block_arc);
    }
}

/// **Nor where the two touch at a corner of the plate**: at that corner
/// alone, and along an edge that runs on past it.
#[test]
fn a_touch_at_the_plates_corner_is_on_record_with_an_arc_elsewhere() {
    let at_corner = block([4.0, 5.0], [3.0, 4.0], 1.0, 0.5, Arc::None);
    let past_it = block([3.0, 5.0], [3.0, 4.0], 1.0, 0.5, Arc::None);
    for arc in [Arc::None, ARCS[0], ARCS[1]] {
        for turn in TURNS {
            quiet([&plate(arc), &at_corner], turn, &[TOUCH]);
            quiet([&plate(arc), &past_it], turn, &[TOUCH; 3]);
        }
    }
}

/// **A block level with the plate and beside it**: the walls rest on each
/// other, and the tops and the bottoms run on in one plane, whatever arc one
/// of them holds.
#[test]
fn a_block_level_with_the_plate_rests_on_its_side() {
    let b = block([1.0, 2.0], [3.0, 4.0], 0.0, 1.0, Arc::None);
    for arc in [Arc::None, ARCS[0], ARCS[1]] {
        for turn in TURNS {
            let rows = ["SameOpposite", "SameOriented", "SameOriented"];
            quiet([&plate(arc), &b], turn, &rows);
        }
    }
}

/// **Where a rounded corner's circle would run on, there is no edge.** A block
/// stands on the plate's top, flush with one side and hanging over the end,
/// and one corner of its foot is inside the top at a point of the circle that
/// the rounding is an arc of, a quarter turn past the arc. It rests as on the
/// plate that is not rounded. Red where the top's edges are cleared by their
/// whole curves.
#[test]
fn a_corner_on_the_circle_that_a_rounding_is_an_arc_of_rests() {
    let b = block([3.75, 4.75], [0.5, 3.0], 1.0, 0.5, Arc::None);
    for turn in TURNS {
        let (plain, findings) = read([&plate(Arc::None), &b], turn);
        assert_eq!(findings, Vec::<String>::new());
        assert!(!plain.is_empty(), "the block rests on the plate");
        let plain: Vec<&str> = plain.iter().map(String::as_str).collect();
        quiet([&plate(ARCS[0]), &b], turn, &plain);
    }
}

/// **Near neighbours of the touch are read as they stand.** A block thirty ε
/// into the plate, below its top and inside its side, overlaps it; one that
/// stands three ε in, either way or both, is undecided or overlaps; and one
/// thirty ε off, either way, touches nothing. No arc makes one of the first
/// two quiet. Red where a flat pair is passed by that the sweeps did not read.
#[test]
fn a_hair_of_overlap_is_loud_and_a_gap_is_quiet() {
    let eps = Tol::witness().eps();
    let (far, near) = (30.0 * eps, 3.0 * eps);
    for arc in [Arc::None, ARCS[0], ARCS[1]] {
        let at = |dy: f64, dz: f64, turn: bool| {
            let b = block([1.0, 2.0], [3.0 + dy, 4.0], 1.0 + dz, 0.5, Arc::None);
            (
                read([&plate(arc), &b], turn),
                format!("{arc:?} {dy} {dz} {turn}"),
            )
        };
        for turn in TURNS {
            let ((rows, findings), what) = at(-far, -far, turn);
            assert!(rows.is_empty() && !findings.is_empty(), "{what}");
            let same = |f: &String| f.contains(OVERLAP);
            assert!(findings.iter().all(same), "{what}: {findings:?}");
            let in_band = [
                (near, 0.0),
                (-near, 0.0),
                (-near, -near),
                (-near, -far),
                (-far, -near),
            ];
            for (dy, dz) in in_band {
                let ((rows, findings), what) = at(dy, dz, turn);
                assert!(rows.is_empty() && !findings.is_empty(), "{what}: {rows:?}");
            }
            for (dy, dz) in [(far, 0.0), (0.0, far)] {
                let ((rows, findings), what) = at(dy, dz, turn);
                assert_eq!(findings, Vec::<String>::new(), "{what}");
                assert_eq!(rows, Vec::<String>::new(), "{what}");
            }
        }
        // Level with the plate, and into its side.
        let b = block([1.0, 2.0], [3.0 - far, 4.0], 0.0, 1.0, Arc::None);
        let (rows, findings) = read([&plate(arc), &b], false);
        assert!(rows.is_empty() && !findings.is_empty(), "{arc:?}: {rows:?}");
    }
}

/// **A post level in a wider hole touches nothing**, the two tops on one plane
/// and facing one way. The region door has no answer for a face that stands
/// in the other's hole
/// (`work/charttail/a-flat-face-standing-in-anothers-hole-is-refused-by-the-region-door.md`),
/// and the two faces' own edges have.
#[test]
fn a_post_level_in_a_wider_hole_touches_nothing() {
    for turn in TURNS {
        let at = [1.5, 1.2];
        let doc = ProfileDoc::empty_derived("post-in-a-hole", Tol::witness());
        let doc = placed(doc, &plate(Arc::Hole(at, 0.4)), turn);
        let (doc, post) = extruded(doc, vec![circle(at, 0.2)], 1.0);
        let (doc, _) = fixture::in_world(doc, post, &turned(turn, 0.0));
        assert_eq!(said(&doc), (Vec::new(), Vec::new()), "turned {turn}");
    }
}

/// **What stays loud: a touch that runs to where the arc starts.** The block
/// stands beside the side that ends at the rounded corner, over the arc's
/// end, so the arc meets the block's foot there and nothing parts the two
/// (`work/atrest/a-touch-that-runs-to-where-an-arc-starts-is-undecided.md`).
/// Without the arc the same block is on record.
#[test]
fn a_touch_that_runs_to_where_the_arc_starts_stays_loud() {
    let b = block([4.0, 5.0], [-1.0, 1.0], 1.0, 0.5, Arc::None);
    for turn in TURNS {
        quiet([&plate(Arc::None), &b], turn, &[TOUCH; 3]);
        let (rows, findings) = read([&plate(ARCS[0]), &b], turn);
        assert_eq!(rows, Vec::<String>::new());
        assert!(!findings.is_empty());
    }
}

/// **Two discs side by side touch at a point of their rims**, their tops and
/// their bottoms in one plane, and that is not passed by: the plates share no
/// area, and the rims' touch is a finding of its own. One disc above the other's
/// top touches it in the same point. Where the two seams are at the touch it is
/// two vertices, and anywhere else a crossing of two rims, neither at a vertex.
/// Red where the walls' refusal alone is left to say so.
#[test]
fn two_discs_that_touch_at_their_rims_stay_loud() {
    let vertices = "two vertices at one position";
    let rims = "two edges crossing";
    let beside = [
        ([1.0, 0.0], vertices),
        ([0.0, 1.0], rims),
        ([0.6, 0.8], rims),
    ];
    let poses = [0.0, 1.0].into_iter().flat_map(|foot| {
        let turned = TURNS.into_iter().map(move |turn| (foot, turn));
        turned.flat_map(move |pose| beside.map(|beside| (pose, beside)))
    });
    for ((foot, turn), (at, said_as)) in poses {
        let doc = ProfileDoc::empty_derived("discs-beside", Tol::witness());
        let one = |doc, at: [f64; 2], foot: f64| {
            let (doc, body) = extruded(doc, vec![circle(at, 0.5)], 1.0);
            fixture::in_world(doc, body, &turned(turn, foot)).0
        };
        let doc = one(one(doc, [0.0, 0.0], 0.0), at, foot);
        let (rows, findings) = said(&doc);
        assert_eq!(rows, Vec::<String>::new());
        assert!(
            (findings.iter()).any(|f| f.contains(said_as)),
            "one at {at:?}, a foot at {foot}, turned {turn}: {findings:?}"
        );
    }
}
