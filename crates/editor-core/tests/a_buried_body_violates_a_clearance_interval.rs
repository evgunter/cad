//! **A body seat selects its material** (ERROR-DESIGN E3): a clearance
//! between two body seats is the distance between their materials, so a
//! block buried in another's material is at separation 0 though every
//! face of it stands clear of every face of the other.
//!
//! What this suite claims, in the order the rows make the claims:
//!
//! 1. A small block wholly inside a large one, its faces 1 m from the
//!    large block's, violates `clearance ≥ 1 mm` at `Interval` and over a
//!    leaf of the drive, and its witness is a point of the small block
//!    the `f64` rebuild decides lies in the large one's material.
//! 2. The same pair proves `≤ 1 mm`, the buried point its witness; the
//!    seats swapped, the point is of the second seat.
//! 3. A face seat inside a body seat's material reads the same way, and
//!    two face seats read their faces alone.
//! 4. A core in a cavity holds: the cavity's wall is a shell of the
//!    hollow block's, and the core lies outside the material it bounds.
//! 5. Blocks side by side hold `≥ 1 mm` and exceed `≤ 1 mm`.
//! 6. A block inside a twisted spline loft is buried in it: the
//!    containment door reads the loft's spline walls. One beside it
//!    holds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::clearance::{ClearanceReport, ClearanceVerdict, Evidence, Selection, Which};
use editor_core::{
    ClearanceBounds, Dimension, Distribution, DocEdit, Formula, FreeVar, Node, ProfileDoc,
    RecipeNodeId, UnitSym, VarName,
};
use geom_core::Tol;

use fixture::{Recorder, len};

/// The bound every row asks, in metres: a millimetre.
const C: f64 = 0.001;

/// The analysis box's half-width, in metres (M10-5's, for its reason).
fn half() -> f64 {
    Tol::witness().eps() / 64.0
}

/// `place`, uniform over [`half`] around 0: what slides each placed
/// block along x, so a leaf has a box to stand on.
fn declare_place(r: &mut Recorder) {
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("place"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half(),
                hi: half(),
            }),
        }),
    });
}

/// A `side`-wide square prism at `(at, at)`, `side` deep.
fn prism(r: &mut Recorder, at: f64, side: f64) -> RecipeNodeId {
    let (lo, hi) = (at, at + side);
    crate::m10_5_clearance_interval::extruded(r, &[(lo, lo), (hi, lo), (hi, hi), (lo, hi)], side)
}

/// [`prism`] placed in `target`'s space, slid `place` along x and `lift`
/// along z: two seats of one clearance are read in one space. The copy,
/// then the prism whose names it carries.
fn block(
    r: &mut Recorder,
    target: RecipeNodeId,
    at: f64,
    side: f64,
    lift: f64,
) -> (RecipeNodeId, RecipeNodeId) {
    let body = prism(r, at, side);
    let copy = crate::m10_5_clearance_interval::slid_by(
        r,
        target,
        body,
        [
            Formula::named(VarName::from_static("place"), Dimension::Length),
            Formula::zero(Dimension::Length),
            len(lift),
        ],
    );
    (copy, body)
}

/// The leaf: `place` at [`half`] around its nominal.
fn leaf(doc: &ProfileDoc) -> ParamBox {
    ParamBox::from_axes(
        [(
            doc.var_named("place").expect("the fixture declares it"),
            BoxAxis::Varying {
                lo: -half(),
                hi: half(),
            },
        )]
        .into_iter()
        .collect(),
    )
}

/// A 3 m block, and a 1 m block in its middle, 1 m from each of its
/// faces.
struct Nested {
    doc: ProfileDoc,
    large: RecipeNodeId,
    small: RecipeNodeId,
    /// The prism `small` is a copy of, which minted its names.
    small_prism: RecipeNodeId,
}

fn nested() -> Nested {
    let mut r = Recorder::new();
    declare_place(&mut r);
    let large = prism(&mut r, 0.0, 3.0);
    let (small, small_prism) = block(&mut r, large, 1.0, 1.0, 1.0);
    Nested {
        doc: r.doc,
        large,
        small,
        small_prism,
    }
}

/// The clearance between `a` and `b` at `bounds`, asked as an assertion
/// and read at `Interval` over no box.
fn at_interval(
    doc: &ProfileDoc,
    (a, b): (editor_core::Operand, editor_core::Operand),
    bounds: ClearanceBounds<f64>,
) -> ClearanceReport {
    let Ok(bounds) = bounds.try_map(|&c| Ok::<_, core::convert::Infallible>(len(c)));
    let (doc, id) = fixture::insert(doc.clone(), Node::clearance(a, b, bounds));
    let ev = editor_core::test_support::evaluate_any::<geom_core::Interval>(
        &doc,
        None,
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions::default(),
        Tol::witness(),
    );
    let value = ev
        .usable(id)
        .unwrap_or_else(|e| panic!("the assertion evaluated: {e:?}"));
    let editor_core::ValuePayload::Assertion(editor_core::AssertionVerdict::Clearance(report)) =
        &value.payload
    else {
        panic!("a clearance assertion's value is the sweep's report");
    };
    (**report).clone()
}

/// The clearance between `a` and `b` at `bounds` over [`leaf`], through
/// the drive's leaf door (`drive::assertion_at`).
fn over_leaf(
    doc: &ProfileDoc,
    (a, b): (&Selection, &Selection),
    bounds: ClearanceBounds<f64>,
) -> ClearanceReport {
    fixture::clearance_within(doc, &leaf(doc), (a, b), bounds, Tol::witness())
        .expect("each selection is a seat")
}

/// The buried point of a report's witness, and its side.
fn buried(report: &ClearanceReport) -> (Which, geom_core::Point3<f64>) {
    let w = match report.verdict() {
        ClearanceVerdict::Violated(w) | ClearanceVerdict::Within(w) => w,
        other => panic!("a witnessed verdict: {other:?}\n{}", report.render()),
    };
    let Evidence::Buried(b) = w.evidence else {
        panic!("the witness is a buried point: {:?}", w.evidence);
    };
    (b.side, b.point)
}

/// Whether `p` lies strictly inside the box `[lo, hi]³`.
fn within(p: geom_core::Point3<f64>, (lo, hi): (f64, f64)) -> bool {
    [p.x, p.y, p.z].iter().all(|&c| lo < c && c < hi)
}

/// **Row 1, the pin**: the small block's faces are 1 m from the large
/// block's, and it is buried in its material: `≥ 1 mm` is violated, at
/// `Interval` and over a leaf, by a point of the small block (the first
/// seat) inside the large one. Red if the clearance reads faces alone,
/// which holds it.
#[test]
fn a_block_buried_in_a_block_violates_a_lower_bound() {
    let Nested {
        doc, large, small, ..
    } = nested();
    let report = at_interval(
        &doc,
        (small.into(), large.into()),
        ClearanceBounds::AtLeast(C),
    );
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Violated(_)),
        "a buried block violates ≥ 1 mm at Interval: {}",
        report.render()
    );
    let (side, point) = buried(&report);
    assert_eq!(side, Which::First, "the point is the small block's");
    assert!(
        within(point, (1.0 - 1e-9, 2.0 + 1e-9)),
        "a vertex of the small block: {point:?}"
    );
    let report = over_leaf(
        &doc,
        (&Selection::body_of(small), &Selection::body_of(large)),
        ClearanceBounds::AtLeast(C),
    );
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Violated(_)),
        "a buried block violates ≥ 1 mm over the leaf: {}",
        report.render()
    );
    assert_eq!(buried(&report).0, Which::First, "over the leaf too");
}

/// **Row 2**: the buried pair proves `≤ 1 mm`, the point its witness,
/// and with the seats swapped the point is the second seat's.
#[test]
fn a_buried_block_proves_an_upper_bound_from_either_seat() {
    let Nested {
        doc, large, small, ..
    } = nested();
    let report = at_interval(
        &doc,
        (large.into(), small.into()),
        ClearanceBounds::AtMost(C),
    );
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Within(_)),
        "a buried block is within any upper bound: {}",
        report.render()
    );
    assert_eq!(
        buried(&report).0,
        Which::Second,
        "the small block is the second seat"
    );
    let band = at_interval(
        &doc,
        (large.into(), small.into()),
        ClearanceBounds::Within { lo: C, hi: 2.0 },
    );
    assert!(
        matches!(band.verdict(), ClearanceVerdict::Violated(_)),
        "a band above 0 is broken by the shared material: {}",
        band.render()
    );
}

/// **Row 3**: a face seat inside a body seat's material is at 0 from it
/// too; two face seats read their faces alone, which stand 1 m apart.
#[test]
fn a_face_seat_reads_its_face_in_the_other_seats_material() {
    let Nested {
        doc,
        large,
        small,
        small_prism,
    } = nested();
    // A wall of `at`, by the name the extrude `minted` gave it.
    let face = |at: RecipeNodeId, minted: RecipeNodeId, seg: u32| {
        editor_core::Operand::select(
            at,
            vec![fixture::fname(minted, fixture::wall(&doc, minted, seg))],
        )
    };
    let report = at_interval(
        &doc,
        (face(small, small_prism, 0), large.into()),
        ClearanceBounds::AtLeast(C),
    );
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Violated(_)),
        "a face in the large block's material violates: {}",
        report.render()
    );
    assert_eq!(buried(&report).0, Which::First);
    let faces = at_interval(
        &doc,
        (face(small, small_prism, 0), face(large, large, 0)),
        ClearanceBounds::AtLeast(C),
    );
    assert!(
        matches!(faces.verdict(), ClearanceVerdict::Holds),
        "two face seats select their faces, 1 m apart: {}",
        faces.render()
    );
}

/// **Row 4**: a core in a cavity holds. The hollow block's material is
/// what its two shells bound, the cavity's wall among them, and the core
/// lies outside it: the containment door counts every shell.
#[test]
fn a_core_in_a_cavity_holds() {
    let mut r = Recorder::new();
    declare_place(&mut r);
    let outer = prism(&mut r, 0.0, 3.0);
    let (void, _) = block(&mut r, outer, 0.5, 2.0, 0.5);
    let hollow = r.insert(Node::Subtract {
        from: outer.into(),
        tool: void.into(),
    });
    let (core, _) = block(&mut r, outer, 1.0, 1.0, 1.0);
    let report = at_interval(
        &r.doc,
        (core.into(), hollow.into()),
        ClearanceBounds::AtLeast(C),
    );
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Holds),
        "a core 0.5 m inside a cavity's walls holds ≥ 1 mm: {}",
        report.render()
    );
    let swapped = at_interval(
        &r.doc,
        (hollow.into(), core.into()),
        ClearanceBounds::AtMost(C),
    );
    assert!(
        matches!(swapped.verdict(), ClearanceVerdict::Exceeded),
        "and is past ≤ 1 mm from either seat: {}",
        swapped.render()
    );
}

/// **Row 5**: two blocks side by side hold, and exceed an upper bound:
/// neither is in the other's material.
#[test]
fn blocks_side_by_side_hold() {
    let mut r = Recorder::new();
    declare_place(&mut r);
    let a = prism(&mut r, 0.0, 1.0);
    let (b, _) = block(&mut r, a, 2.0, 1.0, 0.0);
    let report = at_interval(&r.doc, (a.into(), b.into()), ClearanceBounds::AtLeast(C));
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Holds),
        "blocks 1 m apart hold ≥ 1 mm: {}",
        report.render()
    );
    let exceeded = at_interval(&r.doc, (a.into(), b.into()), ClearanceBounds::AtMost(C));
    assert!(
        matches!(exceeded.verdict(), ClearanceVerdict::Exceeded),
        "and exceed ≤ 1 mm: {}",
        exceeded.render()
    );
}

/// A loft whose walls are free-form (NURBS) and twisted: a square
/// section `side` wide at z 0 and at `side`, and between them at
/// `side/2` a diamond about the same centre whose corners stand a
/// quarter `side` past the square's sides, each corner on the square's
/// side it bulges from. Each wall turns a quarter turn, so its box spans
/// the square's middle, and no ray from a point inside misses every
/// wall's box.
fn free_form(r: &mut Recorder, side: f64) -> RecipeNodeId {
    let (c, reach) = (side / 2.0, side * 0.75);
    let square = vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
    let diamond = vec![
        (c, c - reach),
        (c + reach, c),
        (c, c + reach),
        (c - reach, c),
    ];
    let mut sections = Vec::new();
    for (z, outline) in [(0.0, &square), (c, &diamond), (side, &square)] {
        let profile = r.insert(Node::Profile(fixture::desc(vec![outline.clone()])));
        sections.push((profile, z));
    }
    let (first, _) = sections[0];
    r.insert(Node::Loft {
        first: first.into(),
        then: sections[1..]
            .iter()
            .map(|&(profile, z)| editor_core::LoftSection {
                id: None,
                profile: profile.into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(z),
                }],
            })
            .collect(),
        points: Default::default(),
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(2),
        first_id: None,
    })
}

/// **Row 6**: a block inside a twisted loft is buried in its material:
/// the containment door reads the loft's spline walls, though no ray
/// from the block misses every wall's box, and `≥ 1 mm` is violated by
/// a point of the block. A block beside the loft holds. Red if a spline
/// wall stops the material read (a refusal), or if the block's point is
/// read outside the loft.
#[test]
fn a_block_in_a_free_form_body_is_buried_in_it() {
    let mut r = Recorder::new();
    declare_place(&mut r);
    let loft = free_form(&mut r, 4.0);
    let (inside, _) = block(&mut r, loft, 1.0, 1.0, 1.0);
    let (beside, _) = block(&mut r, loft, 8.0, 1.0, 1.0);
    let report = at_interval(
        &r.doc,
        (inside.into(), loft.into()),
        ClearanceBounds::AtLeast(C),
    );
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Violated(_)),
        "a block in a free-form body violates ≥ 1 mm: {}",
        report.render()
    );
    let (side, point) = buried(&report);
    assert_eq!(side, Which::First, "the point is the block's");
    assert!(
        within(point, (1.0 - 1e-9, 2.0 + 1e-9)),
        "a vertex of the block: {point:?}"
    );
    let report = at_interval(
        &r.doc,
        (beside.into(), loft.into()),
        ClearanceBounds::AtLeast(C),
    );
    assert!(
        matches!(report.verdict(), ClearanceVerdict::Holds),
        "a block beside the loft holds ≥ 1 mm: {}",
        report.render()
    );
}
