//! **A flat seat whose faces' outlines hold arcs is a seat like any other**
//! (`crates/topo/README.md`): a block or a round post stands on a plate, and
//! the at-rest check records the two faces' rest and finds nothing to say of
//! them, wherever an arc in either outline is. Each scene is read as it is
//! drawn and turned as a whole.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, insert, len};
use editor_core::{
    EvalOptions, Frame, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId,
};
use geom_core::Tol;

/// A row of the check: how the two cells stand to each other.
const SEAT: &str = "SameOpposite";
const FLUSH: &str = "SameOriented";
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
        loops,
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

/// The plate, 4 × 3 × 1 with a corner at the origin.
enum Plate {
    Square,
    /// The upright edge at `(4, 0)` rounded by this radius.
    Rounded(f64),
    /// A round hole through it.
    Holed([f64; 2], f64),
}

/// What stands on the plate's top, half a unit high.
enum Part {
    /// A block over this rectangle.
    Block([f64; 2], [f64; 2]),
    /// A round post.
    Post([f64; 2], f64),
    /// A round post whose top is level with the plate's.
    Sunk([f64; 2], f64),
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

/// The turn a scene is read at: a rotation with no axis on a world one.
fn turned(by: bool, [x, y, z]: [f64; 3]) -> Frame {
    if !by {
        return Frame::translation([x, y, z]);
    }
    let ((sa, ca), (sb, cb)) = (libm::sincos(0.4), libm::sincos(0.2));
    let columns = [
        [ca, sa, 0.0],
        [-sa * cb, ca * cb, sb],
        [sa * sb, -ca * sb, cb],
    ];
    let at = |i: usize| columns[0][i] * x + columns[1][i] * y + columns[2][i] * z;
    Frame {
        columns,
        translation: [at(0), at(1), at(2)],
    }
}

/// The check's rows of `part` standing on `plate`, and its findings in
/// words.
fn read(plate: &Plate, part: &Part, turn: bool) -> (Vec<String>, Vec<String>) {
    let doc = ProfileDoc::empty_derived("flat-seats-with-arcs", Tol::witness());
    let outline = rect([0.0; 2], [4.0, 3.0]);
    let (doc, plate) = match *plate {
        Plate::Square => extruded(doc, vec![outline], 1.0),
        Plate::Holed(at, r) => extruded(doc, vec![outline, circle(at, r)], 1.0),
        Plate::Rounded(r) => {
            let (doc, raw) = extruded(doc, vec![outline], 1.0);
            let corner = upright(&doc, raw, [4.0, 0.0]);
            let fillet = Node::Fillet {
                radius: len(r),
                selection: Operand::select(raw, vec![corner]),
            };
            insert(doc, fillet)
        }
    };
    let foot = if matches!(part, Part::Sunk(..)) {
        0.5
    } else {
        1.0
    };
    let (doc, part) = match *part {
        Part::Block(lo, hi) => extruded(doc, vec![rect(lo, hi)], 0.5),
        Part::Post(at, r) | Part::Sunk(at, r) => extruded(doc, vec![circle(at, r)], 0.5),
    };
    let (doc, _) = fixture::in_world(doc, plate, &turned(turn, [0.0; 3]));
    let (doc, _) = fixture::in_world(doc, part, &turned(turn, [0.0, 0.0, foot]));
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

/// Asserts that `part` on `plate` leaves `rows` and no finding, drawn and
/// turned.
fn quiet(what: &str, plate: &Plate, part: &Part, rows: &[&str]) {
    for turn in [false, true] {
        let (held, found) = read(plate, part, turn);
        assert_eq!(found, Vec::<String>::new(), "{what}, turned: {turn}");
        assert_eq!(held, rows, "{what}, turned: {turn}");
    }
}

/// The block of the scenes, flush with the plate's front.
const FRONT: Part = Part::Block([0.3, 0.0], [2.3, 1.5]);

/// **A plate with one rounded corner takes a block as quietly as a square
/// one**: the scene of [`an_arc_away_from_the_part_changes_nothing`] that is
/// read on every run.
#[test]
fn a_rounded_corner_away_from_the_part_changes_nothing() {
    let (rows, found) = read(&Plate::Rounded(0.25), &FRONT, false);
    assert_eq!(found, Vec::<String>::new());
    assert_eq!(rows, [SEAT, FLUSH]);
}

/// **An arc away from the part changes nothing**: a square plate, one with a
/// corner rounded, and one with a hole each take the block as quietly.
#[test]
fn an_arc_away_from_the_part_changes_nothing() {
    quiet("square", &Plate::Square, &FRONT, &[SEAT, FLUSH]);
    for r in [0.05, 0.25] {
        quiet("rounded", &Plate::Rounded(r), &FRONT, &[SEAT, FLUSH]);
    }
    let hole = Plate::Holed([3.2, 2.2], 0.3);
    quiet("a hole", &hole, &FRONT, &[SEAT, FLUSH]);
}

/// What the check says of `part` on `plate`, drawn and turned: how many rests
/// it finds and cannot record, and how many pairs it cannot place because one
/// face is curved. It asserts that no row is recorded, as none is of a document
/// with either.
fn left(what: &str, plate: &Plate, part: &Part) -> [[usize; 2]; 2] {
    [false, true].map(|turn| {
        let (rows, found) = read(plate, part, turn);
        assert_eq!(
            rows,
            Vec::<String>::new(),
            "{what}, turned: {turn}: {found:#?}"
        );
        let count = |words: &str| found.iter().filter(|f| f.contains(words)).count();
        [
            count("(a Rest contact) at their shared region"),
            count("a curved face of one"),
        ]
    })
}

/// **A flat seat whose rim is a wall's foot is found, and the wall is what is
/// left undecided**: a block over a hole, wholly or partly, one that overhangs
/// the rounded corner, and a round post. The two flat faces' rest is the one
/// contact found; the hole's, the corner's or the post's wall meets the other
/// flat face along the rim, and no reading places a curved face there
/// (`work/atrest/a-flat-seat-on-a-rim-leaves-the-rims-wall-undecided.md`).
#[test]
fn a_seat_over_a_rim_is_found_and_its_wall_is_left() {
    let block = Part::Block([0.5, 0.5], [2.5, 2.0]);
    let over = Part::Block([3.0, -0.5], [4.5, 1.0]);
    for (what, plate, part) in [
        ("wholly over a hole", Plate::Holed([1.5, 1.2], 0.4), &block),
        ("partly over a hole", Plate::Holed([2.6, 1.2], 0.4), &block),
        ("over the rounded corner", Plate::Rounded(0.25), &over),
        ("a post", Plate::Square, &Part::Post([2.0, 1.5], 0.5)),
    ] {
        for [rests, walls] in left(what, &plate, part) {
            assert_eq!(rests, 1, "{what}: the seat");
            assert!(walls > 0, "{what}: the wall");
        }
    }
}

/// **Two flat faces that touch at an arc's edge alone are no rest**: a post
/// beside the plate, its foot level with the plate's top, the foot's circle
/// tangent to the top's side.
#[test]
fn two_faces_touching_at_an_arcs_edge_are_no_rest() {
    let beside = Part::Post([-0.5, 1.5], 0.5);
    for [rests, _] in left("beside", &Plate::Square, &beside) {
        assert_eq!(rests, 0);
    }
}

/// **A part over the void an arc leaves touches nothing**: a block over the
/// rounded corner's cut-off tip, and a post over the middle of a hole. Each is
/// inside the plate's box and over none of its top.
#[test]
fn a_part_over_the_void_an_arc_leaves_touches_nothing() {
    let tip = Part::Block([3.96, -0.2], [4.2, 0.04]);
    quiet("over the tip", &Plate::Rounded(0.25), &tip, &[]);
    let middle = Part::Post([1.5, 1.2], 0.2);
    quiet(
        "over the hole",
        &Plate::Holed([1.5, 1.2], 0.4),
        &middle,
        &[],
    );
}

/// **An arc away from an edge two parts share changes nothing**: a block
/// above the plate and beside it, its foot's side on the side of the top. The
/// touch is recorded as it is beside a square plate.
#[test]
fn an_arc_away_from_a_shared_side_changes_nothing() {
    let beside = Part::Block([1.0, 3.0], [2.0, 4.0]);
    for plate in [
        Plate::Square,
        Plate::Rounded(0.25),
        Plate::Holed([3.2, 1.2], 0.3),
    ] {
        quiet("beside", &plate, &beside, &[TOUCH; 3]);
    }
}

/// **A post that stands level in a wider hole touches nothing**, the two tops
/// on one plane facing one way.
#[test]
fn a_post_level_in_a_wider_hole_touches_nothing() {
    let post = Part::Sunk([1.5, 1.2], 0.2);
    quiet("in the hole", &Plate::Holed([1.5, 1.2], 0.4), &post, &[]);
}
