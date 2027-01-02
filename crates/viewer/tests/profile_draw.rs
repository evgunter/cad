//! **What a committed profile draws** (`viewer::sketch::committed`):
//! the loops of every profile node the landed evaluation validated,
//! run against a real document and a real evaluation with no renderer.
//!
//! What these rows hold is where the drawing comes from — the VALUE,
//! on the profile's own plane, or for a profile that failed the loops
//! its evaluation kept — and the ways a profile node draws nothing: no
//! loop it wrote has a leg, or a form is editing it and draws it
//! itself.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::{inserted, rectangle};
use editor_core::test_support::evaluate;
use pncad::document::{CancelToken, Doc, EvalOptions, Evaluation, ProfileProgram, RecipeNodeId};
use pncad::geom_core::{Point2, Tol};
use viewer::sketch;

/// The flattening tolerance, in metres. A square has no arcs, so the
/// rows here do not depend on it.
const CHORD: f64 = 1.0e-4;

/// The side of every square these rows draw, in metres.
const SIDE: f64 = 0.02;

/// A document with a square profile of `SIDE` at `origin` on its own
/// plane added, answering the document and the profile's id.
fn square_at(
    doc: &Doc<ProfileProgram>,
    origin: [f64; 2],
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    inserted(doc, rectangle(origin, SIDE, SIDE), tol)
}

fn evaluated(doc: &Doc<ProfileProgram>, tol: Tol) -> Evaluation<f64> {
    evaluate(
        doc,
        None,
        &CancelToken::default(),
        &EvalOptions::default(),
        tol,
    )
}

/// **A committed profile is drawn from its landed value, where the
/// value puts it.**
///
/// The value is on the profile's own plane, so every corner is drawn
/// at its own z = 0. The loop is the square's four corners, closed:
/// the value has no open chain to leave a leg out of.
#[test]
fn a_committed_profile_is_drawn_on_the_plane_its_value_carries() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("profile-draw", tol);
    let (doc, profile) = square_at(&doc, [0.0, 0.0], tol);
    let evaluation = evaluated(&doc, tol);

    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    assert!(drawn.undrawn.is_empty(), "{:?}", drawn.undrawn);
    assert_eq!(
        drawn.drawn.iter().map(|p| p.node).collect::<Vec<_>>(),
        vec![profile],
        "the profile and only the profile",
    );
    let committed = &drawn.drawn[0];
    assert_eq!(committed.loops.len(), 1);
    let square = &committed.loops[0];
    assert!(square.end.closes(), "a validated loop is closed");
    // The canonical form starts at the authored vertex and runs
    // counterclockwise, which for this square is the order it was
    // authored in.
    assert_eq!(
        square.points,
        vec![[0.0, 0.0], [SIDE, 0.0], [SIDE, SIDE], [0.0, SIDE]],
    );
    for [x, y] in &square.points {
        let world = committed.plane.to_world(Point2::new(*x, *y));
        assert!(
            world.z.abs() < 1.0e-12,
            "a corner of the square is drawn at z = {}, off its own plane",
            world.z,
        );
    }
}

/// **The profile a form edits is left to the form.** Two profiles
/// are committed; excepting one leaves exactly the other, and
/// excepting nothing draws both — so the exception is what removed
/// the one, and not a pass that draws nothing.
#[test]
fn the_profile_being_edited_is_the_one_left_out() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("profile-draw-except", tol);
    let (doc, first) = square_at(&doc, [0.0, 0.0], tol);
    let (doc, second) = square_at(&doc, [0.1, 0.0], tol);
    let evaluation = evaluated(&doc, tol);
    let nodes = |except| {
        sketch::committed(&doc, &evaluation, CHORD, except)
            .drawn
            .iter()
            .map(|p| p.node)
            .collect::<Vec<_>>()
    };
    assert_eq!(nodes(None), vec![first, second], "document order");
    assert_eq!(nodes(Some(first)), vec![second]);
    assert_eq!(nodes(Some(second)), vec![first]);
}

/// **A profile whose one loop refused at its first step stands in as
/// the place it is**: it has no leg to draw, so it draws no loop, and
/// its failing place is the circle's centre, lit as a point. Not counted
/// as undrawn: that count is about loops the viewport could not draw.
///
/// The refused profile is a circle whose radius reads a variable,
/// written negative once the profile is in the document, which the
/// evaluator refuses, so the profile has no value. A healthy profile
/// beside it is the control: the pass still draws what did evaluate.
#[test]
fn a_profile_refused_before_any_leg_stands_in_as_its_centre() {
    use pncad::document::{
        Dimension, DocEdit, Formula, FreeValue, FreeVar, LoopProgram, Node, VarName,
    };
    let tol = Tol::witness();
    let r = VarName::from_static("r");
    let doc = common::declared(
        "profile-draw-refused",
        &r,
        FreeVar::continuous(Dimension::Length, 0.005),
        tol,
    );
    let (doc, refused) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [
                        Formula::zero(Dimension::Length),
                        Formula::zero(Dimension::Length),
                    ]
                    .into(),
                    radius: Formula::named(r.clone(), Dimension::Length),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let var = doc.var_named(r.as_str()).expect("declared");
    let (doc, _) = common::edited(
        &doc,
        DocEdit::SetVarValue {
            var: var.into(),
            value: FreeValue::Continuous(-0.005),
        },
        tol,
    );
    let (doc, healthy) = square_at(&doc, [0.0, 0.0], tol);
    let evaluation = evaluated(&doc, tol);
    assert!(
        evaluation.value(refused).is_none(),
        "the fixture: a circle of negative radius has no value",
    );

    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    assert_eq!(
        drawn.drawn.iter().map(|p| p.node).collect::<Vec<_>>(),
        vec![refused, healthy],
    );
    assert!(drawn.undrawn.is_empty(), "{:?}", drawn.undrawn);
    let stand_in = &drawn.drawn[0];
    assert!(stand_in.loops.is_empty(), "no leg to draw");
    assert_eq!(
        mark(stand_in).lit,
        vec![vec![[0.0, 0.0]]],
        "the circle's centre, lit as a point"
    );
}

/// The stand-in mark of a drawing that is one.
fn mark(drawn: &sketch::CommittedOutline) -> &sketch::StandIn {
    match &drawn.kind {
        sketch::OutlineDrawing::StandIn(mark) => mark,
        other => panic!("not a stand-in: {other:?}"),
    }
}

/// **A bulge near the bottom of the exponent range draws as the line
/// validation reads it.** The arc's radius overflows, but validation
/// classifies a sub-tolerance arc a `Line` and keeps no carrier, and
/// the committed pass draws the validated classification — so the
/// loop draws, straight, and nothing is counted undrawn.
#[test]
fn a_validated_sub_tolerance_arc_draws_as_its_line() {
    use pncad::profile::{ArcData, Step, Target};
    use viewer::session::{DocSession, SessionOp};

    let tol = Tol::witness();
    let mut session = DocSession::inline(Doc::empty_derived("profile-draw-undrawable", tol), tol);
    let template = vec![
        Step::Start(Point2::new(0.0, 0.0)),
        Step::ArcTo(ArcData::Bulge {
            target: Target::Point(Point2::new(0.01, 0.0)),
            b: 1.0e-320,
        }),
        Step::LineTo(Target::Point(Point2::new(0.005, 0.01))),
        Step::LineTo(Target::Start),
    ];
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::shape(&template).into()],
        },
    );
    session.pump();
    let (doc, evaluation) = session.landed_pair().expect("the inline seam landed");
    assert!(
        matches!(
            evaluation.value(profile).map(|value| &value.payload),
            Some(pncad::document::ValuePayload::Profile(_))
        ),
        "the fixture: the evaluator validates this profile, so the flattener is what refuses",
    );
    // Validation classifies the sub-tolerance arc a line, and the
    // committed pass draws the validated classification — the loop
    // sweeps consume — so the leg draws straight.
    let drawn = sketch::committed(doc, evaluation, CHORD, None);
    assert_eq!(
        drawn.drawn.iter().map(|p| p.node).collect::<Vec<_>>(),
        vec![profile],
        "the validated loop draws"
    );
    assert!(drawn.undrawn.is_empty(), "{:?}", drawn.undrawn);
}

/// **A profile that fails validation stands in as the loops it wrote,
/// with the failing place lit** (README, the stand-in paragraph).
///
/// The driven case: a plate's outline and a circle typed across its
/// edge, which replay and then cross. Both loops are drawn where the
/// document puts them, the drawing wears the stand-in mark, and what
/// is lit is the two crossing segments: the circle whole, and the
/// outline's right side, the one it crosses. Red if a failed profile
/// draws nothing, if it is drawn as a validated one, or if the lit
/// place is not the crossing.
#[test]
fn a_crossed_profile_stands_in_as_its_loops_with_the_crossing_lit() {
    use pncad::document::{Node, NodeErrorKind, NodeStanding};
    use pncad::profile::ProfileError;

    let tol = Tol::witness();
    let doc = Doc::empty_derived("profile-draw-crossed", tol);
    let (doc, profile) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
                common::circle_at([0.04, 0.0], 0.0125).into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let evaluation = evaluated(&doc, tol);
    let (Err(NodeStanding::Failed { .. }), Some(failed)) =
        (evaluation.usable(profile), evaluation.node_error(profile))
    else {
        panic!("the fixture: the circle crosses the outline");
    };
    assert!(
        matches!(
            failed.kind,
            NodeErrorKind::Profile(ProfileError::NonSimple { .. })
        ),
        "the fixture fails as a crossing: {:?}",
        failed.kind
    );

    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    assert!(drawn.undrawn.is_empty(), "{:?}", drawn.undrawn);
    let [stand_in] = &drawn.drawn[..] else {
        panic!("the failed profile is drawn: {:?}", drawn.drawn);
    };
    assert_eq!(stand_in.node, profile);
    assert_eq!(stand_in.loops.len(), 2, "the outline and the circle");
    assert!(
        stand_in.loops.iter().all(|lp| lp.end.closes()),
        "both loops replayed whole"
    );
    let mark = mark(stand_in);
    assert_eq!(
        mark.lit.len(),
        2,
        "the two crossing segments: {:?}",
        mark.lit
    );
    let on_right_side =
        |polyline: &Vec<[f64; 2]>| polyline.iter().all(|[x, _]| (x - 0.04).abs() < 1.0e-9);
    let around_the_centre = |polyline: &Vec<[f64; 2]>| {
        polyline.len() > 8
            && (polyline.iter()).all(|[x, y]| ((x - 0.04).hypot(*y) - 0.0125).abs() < 1.0e-6)
    };
    assert!(
        mark.lit.iter().any(on_right_side) && mark.lit.iter().any(around_the_centre),
        "the outline's right side and the circle are lit: {:?}",
        mark.lit
    );
    let site = mark
        .site_on(&stand_in.plane)
        .expect("the callout has a place");
    assert!(
        (site.x - 0.04).abs() < 1.0e-9 && site.y.abs() < 1.0e-9 && site.z.abs() < 1.0e-12,
        "halfway along the first segment named, the outline's right side: {site:?}"
    );
}

/// `StandIn::site_on` says "the middle point of the first lit
/// polyline": for a straight lit segment (two points) that is the
/// segment's middle, not its end vertex.
#[test]
fn site_on_a_straight_lit_segment_is_its_middle() {
    let mark = sketch::StandIn {
        lit: vec![vec![[0.04, -0.025], [0.04, 0.025]]],
        arcs: Vec::new(),
    };
    let site = mark
        .site_on(&pncad::profile::SketchPlane::xy())
        .expect("something is lit");
    assert!(
        site.y.abs() < 1.0e-12,
        "the middle of the lit segment, not its end vertex: {site:?}"
    );
}

/// A profile whose circle reads a variable the document then deletes
/// (VR7: its readers stay, unresolved) fails at resolve. README: "A
/// failed profile stands in the same way, as the loops it writes".
#[test]
fn a_profile_reading_a_deleted_variable_stands_in() {
    use pncad::document::{
        Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, NodeStanding, VarName,
    };
    let tol = Tol::witness();
    let r = VarName::from_static("r");
    let doc = common::declared(
        "profile-draw-deleted-var",
        &r,
        FreeVar::continuous(Dimension::Length, 0.005),
        tol,
    );
    let (doc, profile) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
                LoopProgram::Circle {
                    centre: [
                        Formula::zero(Dimension::Length),
                        Formula::zero(Dimension::Length),
                    ]
                    .into(),
                    radius: Formula::named(r.clone(), Dimension::Length),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    assert!(
        evaluated(&doc, tol).value(profile).is_some(),
        "the fixture: valid before the delete"
    );
    let var = doc.var_named(r.as_str()).expect("declared");
    let (doc, _) = common::edited(&doc, DocEdit::DeleteVar { var: var.into() }, tol);
    let evaluation = evaluated(&doc, tol);
    let (Err(NodeStanding::Failed { .. }), Some(failed)) =
        (evaluation.usable(profile), evaluation.node_error(profile))
    else {
        panic!("the fixture: the profile fails once its variable is gone");
    };
    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    assert!(
        drawn.drawn.iter().any(|p| p.node == profile),
        "a profile failed as {:?} draws nothing: the outline it wrote is gone",
        failed.kind
    );
}

/// A plate whose hole's radius is driven to a negative value: the
/// outline replays whole and the hole is refused at its one step. The
/// stand-in draws the outline; README: "with the failing place lit".
#[test]
fn a_hole_refused_at_its_one_step_lights_a_place() {
    use pncad::document::{
        Dimension, DocEdit, Formula, FreeValue, FreeVar, LoopProgram, Node, VarName,
    };
    let tol = Tol::witness();
    let r = VarName::from_static("r");
    let doc = common::declared(
        "profile-draw-hole-refused",
        &r,
        FreeVar::continuous(Dimension::Length, 0.005),
        tol,
    );
    let (doc, profile) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
                LoopProgram::Circle {
                    centre: [
                        Formula::zero(Dimension::Length),
                        Formula::zero(Dimension::Length),
                    ]
                    .into(),
                    radius: Formula::named(r.clone(), Dimension::Length),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let var = doc.var_named(r.as_str()).expect("declared");
    let (doc, _) = common::edited(
        &doc,
        DocEdit::SetVarValue {
            var: var.into(),
            value: FreeValue::Continuous(-0.005),
        },
        tol,
    );
    let evaluation = evaluated(&doc, tol);
    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    let stand_in = drawn
        .drawn
        .iter()
        .find(|p| p.node == profile)
        .expect("the outline stands in");
    let mark = mark(stand_in);
    assert!(
        !mark.lit.is_empty(),
        "the outline is drawn in the stand-in mark with nothing lit: where it failed is not shown"
    );
}

/// A profile drawn on the top of an unplaced cube, failing (two
/// crossing rectangles), stands in on the cube's face; and the cube's
/// space still free-moves, as it did when the failed profile drew
/// nothing (`display::box_check` reads each committed outline's value).
#[test]
fn a_failed_profile_on_a_face_does_not_refuse_its_spaces_free_move() {
    use pncad::document::{Node, NodeStanding};
    use pncad::prelude::{CapEnd, EntityKind, StableName};
    use viewer::session::{DocSession, FaceSelection, SessionOp};

    let tol = Tol::witness();
    let doc = Doc::empty_derived("profile-draw-free-move", tol);
    let (doc, square) = inserted(&doc, common::square(0.02), tol);
    let (doc, cube) = inserted(
        &doc,
        Node::Extrude {
            profile: square.into(),
            distance: common::len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let free_move = |session: &mut DocSession| {
        let begun = session.perform(SessionOp::BeginFreeMove { node: cube });
        assert!(begun.refusal.is_none(), "begin: {:?}", begun.refusal);
        let moved = session.perform(SessionOp::PreviewFreeMove {
            node: cube,
            frame: editor_core::test_support::shift([0.001, 0.0, 0.0]).into(),
        });
        session.perform(SessionOp::CancelFreeMove);
        moved.refusal
    };
    assert!(
        free_move(&mut session).is_none(),
        "the control: the cube free-moves"
    );

    let face = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: cube,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                cube,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: cube,
        body: 0,
    };
    let made = session.perform(SessionOp::DrawOnFace {
        face,
        traced: Vec::new(),
        chains: vec![
            common::rectangle_chain([0.0, 0.0], 0.005, 0.005),
            common::rectangle_chain([0.0025, 0.0025], 0.005, 0.005),
        ],
    });
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    let drawn_profile = made.made.expect("a profile");
    session.pump();
    let (doc, eval) = session.landed_pair().expect("landed");
    let (Err(NodeStanding::Failed { .. }), Some(failed)) =
        (eval.usable(drawn_profile), eval.node_error(drawn_profile))
    else {
        panic!("the fixture: the two rectangles cross");
    };
    let committed = sketch::committed(doc, eval, CHORD, None);
    let stand_in = committed
        .drawn
        .iter()
        .find(|p| p.node == drawn_profile)
        .unwrap_or_else(|| panic!("stands in ({:?})", failed.kind));
    for lp in &stand_in.loops {
        for p in lp.drawn_on(&stand_in.plane) {
            assert!((p.z - 0.01).abs() < 1.0e-9, "on the cube's top face: {p:?}");
        }
    }
    let refused = free_move(&mut session);
    assert!(
        refused.is_none(),
        "a failed profile drawn on the cube refuses the cube's free-move: {refused:?}"
    );
}

/// The driven fixture (plate 80 × 50 mm, circle r 12.5 mm at x = 40 mm):
/// where its callout would stand (`StandIn::site_on`) is not a corner
/// of the plate, which is no part of the crossing.
#[test]
fn the_crossed_fixtures_callout_is_not_at_a_corner() {
    use pncad::document::Node;
    let tol = Tol::witness();
    let doc = Doc::empty_derived("profile-draw-callout", tol);
    let (doc, _) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
                common::circle_at([0.04, 0.0], 0.0125).into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let evaluation = evaluated(&doc, tol);
    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    let stand_in = &drawn.drawn[0];
    let mark = mark(stand_in);
    let site = mark.site_on(&stand_in.plane).expect("lit");
    assert!(
        !((site.x.abs() - 0.04).abs() < 1.0e-9 && (site.y.abs() - 0.025).abs() < 1.0e-9),
        "the callout stands on a corner of the plate: {site:?}; lit[0] = {:?}",
        mark.lit.first()
    );
}

/// S1 under a deleted variable: the rectangle that reads no failing
/// expression is kept, and the circle that read the deleted variable
/// is the failing place, lit. README: "with the failing place lit and
/// the failure's callout at it".
#[test]
fn a_deleted_variable_keeps_the_other_loop_and_lights_the_failing_one() {
    use pncad::document::{
        Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, NodeStanding, VarName,
    };
    let tol = Tol::witness();
    let r = VarName::from_static("r");
    let doc = common::declared(
        "profile-draw-deleted-var",
        &r,
        FreeVar::continuous(Dimension::Length, 0.005),
        tol,
    );
    let (doc, profile) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
                LoopProgram::Circle {
                    centre: [
                        Formula::zero(Dimension::Length),
                        Formula::zero(Dimension::Length),
                    ]
                    .into(),
                    radius: Formula::named(r.clone(), Dimension::Length),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let var = doc.var_named(r.as_str()).expect("declared");
    let (doc, _) = common::edited(&doc, DocEdit::DeleteVar { var: var.into() }, tol);
    let evaluation = evaluated(&doc, tol);
    let (Err(NodeStanding::Failed { .. }), Some(failed)) =
        (evaluation.usable(profile), evaluation.node_error(profile))
    else {
        panic!("the fixture: the profile fails once its variable is gone");
    };
    println!("deleted-var kind: {:?}", failed.kind);
    println!(
        "deleted-var named: {:?}",
        evaluation.written(profile).map(|w| &w.named)
    );
    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    let stand_in = (drawn.drawn.iter())
        .find(|p| p.node == profile)
        .expect("stands in");
    assert_eq!(stand_in.loops.len(), 1, "the rectangle alone is kept");
    let mark = mark(stand_in);
    assert!(
        !mark.lit.is_empty() && mark.site_on(&stand_in.plane).is_some(),
        "the failing loop is lit and the callout has a place: lit {:?}",
        mark.lit
    );
}

/// Claim 5's discriminating case: the outer loop written SECOND, so a
/// refusal counted in canonical (outer-first) order would light the
/// wrong loops. Lit must be the outline's right side and the circle.
#[test]
fn a_crossing_written_hole_first_lights_the_crossing() {
    use pncad::document::Node;
    let tol = Tol::witness();
    let doc = Doc::empty_derived("profile-draw-hole-first", tol);
    let (doc, profile) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                common::circle_at([0.04, 0.0], 0.0125).into(),
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let evaluation = evaluated(&doc, tol);
    let drawn = sketch::committed(&doc, &evaluation, CHORD, None);
    let stand_in = (drawn.drawn.iter())
        .find(|p| p.node == profile)
        .expect("stands in");
    let mark = mark(stand_in);
    let on_right_side =
        |polyline: &Vec<[f64; 2]>| polyline.iter().all(|[x, _]| (x - 0.04).abs() < 1.0e-9);
    let around_the_centre = |polyline: &Vec<[f64; 2]>| {
        polyline.len() > 8
            && (polyline.iter()).all(|[x, y]| ((x - 0.04).hypot(*y) - 0.0125).abs() < 1.0e-6)
    };
    assert!(
        mark.lit.len() == 2
            && mark.lit.iter().any(on_right_side)
            && mark.lit.iter().any(around_the_centre),
        "the outline's right side and the circle are lit: {:?}",
        mark.lit
    );
}

/// The two-crossing-rectangles profile drawn on a cube's top face.
fn failed_on_a_face(tol: Tol) -> (viewer::session::DocSession, RecipeNodeId, RecipeNodeId) {
    use pncad::document::Node;
    use pncad::prelude::{CapEnd, EntityKind, StableName};
    use viewer::session::{DocSession, FaceSelection, SessionOp};
    let doc = Doc::empty_derived("profile-draw-on-face", tol);
    let (doc, square) = inserted(&doc, common::square(0.02), tol);
    let (doc, cube) = inserted(
        &doc,
        Node::Extrude {
            profile: square.into(),
            distance: common::len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    let face = FaceSelection {
        name: StableName {
            kind: EntityKind::Face,
            node: cube,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                cube,
                CapEnd::End,
                geom_core::Tol::witness(),
            )],
        },
        node: cube,
        body: 0,
    };
    let made = session.perform(SessionOp::DrawOnFace {
        face,
        traced: Vec::new(),
        chains: vec![
            common::rectangle_chain([0.0, 0.0], 0.005, 0.005),
            common::rectangle_chain([0.0025, 0.0025], 0.005, 0.005),
        ],
    });
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    let profile = made.made.expect("a profile");
    session.pump();
    (session, cube, profile)
}

/// M2 at the commit door too: the cube's space free-moves AND the move
/// commits with a failed profile standing in on its face.
#[test]
fn a_stand_in_on_a_face_does_not_refuse_the_free_move_commit() {
    use viewer::session::SessionOp;
    let tol = Tol::witness();
    let (mut session, cube, profile) = failed_on_a_face(tol);
    let (doc, eval) = session.landed_pair().expect("landed");
    assert!(eval.value(profile).is_none(), "the fixture fails");
    assert!(
        sketch::committed(doc, eval, CHORD, None)
            .drawn
            .iter()
            .any(|p| p.node == profile),
        "the fixture stands in"
    );
    let begun = session.perform(SessionOp::BeginFreeMove { node: cube });
    assert!(begun.refusal.is_none(), "begin: {:?}", begun.refusal);
    let moved = session.perform(SessionOp::PreviewFreeMove {
        node: cube,
        frame: editor_core::test_support::shift([0.001, 0.0, 0.0]).into(),
    });
    assert!(moved.refusal.is_none(), "preview: {:?}", moved.refusal);
    let committed = session.perform(SessionOp::CommitFreeMove { node: cube });
    assert!(
        committed.refusal.is_none(),
        "commit: {:?}",
        committed.refusal
    );
}

/// The edit preview's plane (`sketch::drawn_plane`, which the profile
/// editor's preview stands on) for a failed profile drawn on a face:
/// the stand-in is drawn on the face, so its plane is known; a `None`
/// here means the editor opened to fix it previews nothing.
#[test]
fn a_failed_profile_on_a_face_has_a_plane_to_preview_its_edit_on() {
    let tol = Tol::witness();
    let (session, _cube, profile) = failed_on_a_face(tol);
    let (doc, eval) = session.landed_pair().expect("landed");
    let stand_in = sketch::committed(doc, eval, CHORD, None)
        .drawn
        .into_iter()
        .find(|p| p.node == profile)
        .expect("the stand-in is drawn on the face");
    assert!(
        sketch::drawn_plane(doc, Some(eval), profile).is_some(),
        "the stand-in stands on {:?}, but the edit preview has no plane",
        stand_in.plane.frame().origin()
    );
}

/// A failed FREE profile stands in (it is drawn), and the free-move
/// admission's refusal of it says it "has no picture" — words the
/// stand-in on screen contradicts (`AdmissionFault::NoSpace`).
#[test]
fn a_failed_free_profiles_free_move_refusal_does_not_say_it_has_no_picture() {
    use pncad::document::Node;
    let tol = Tol::witness();
    let doc = Doc::empty_derived("profile-draw-free-failed", tol);
    let (doc, _) = inserted(
        &doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                common::rectangle_at([0.0, 0.0], 0.08, 0.05).into(),
                common::circle_at([0.04, 0.0], 0.0125).into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let mut session = viewer::session::DocSession::inline(doc, tol);
    session.pump();
    let (doc, eval) = session.landed_pair().expect("landed");
    let drawn = sketch::committed(doc, eval, CHORD, None);
    let [stand_in] = &drawn.drawn[..] else {
        panic!("the failed profile stands in: {:?}", drawn.drawn);
    };
    let node = stand_in.node;
    let refused = viewer::display::free_move_check(
        session.doc(),
        &session.run_standing(),
        session.space_evaluation(),
        node,
    );
    println!("free-move of a failed free profile: {refused:?}");
    if let Err(fault) = refused {
        let said = fault.to_string();
        assert!(
            !said.contains("no picture"),
            "a drawn stand-in is refused as having no picture: {said}"
        );
    }
}
