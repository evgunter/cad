//! **A given pair is the n-ary door's own.** A fold step of
//! [`topo::nary_boolean`] is given the judgements' verdicts on the
//! member it joins, read through the lineage the door advances; no
//! public input states a glue, so a glue no record over the bodies it
//! joins states cannot be written
//! (`work/flush/a-glue-verdict-is-not-bound-to-the-bodies-it-judged.md`).
//! That no public route states one is pinned by `nary_boolean`'s
//! `compile_fail` doctests.
#![allow(clippy::panic, clippy::expect_used, clippy::unwrap_used)]

use crate::common;
use common::{brick, finished};
use geom_core::Tol;
use topo::{Body, FaceKey, NaryEnd, NaryMember, NaryOp, Relation, Surface};

fn tol() -> Tol {
    Tol::witness()
}

fn face_at_z(body: &Body<f64>, z: f64) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(Surface::Plane { frame, .. })
                    if frame.axis().z.abs() == 1.0 && frame.origin().z == z
            )
        })
        .map(|(k, _)| k)
        .expect("a face on z")
}

/// A brick resting on a cube's top, beside a block far from both: the
/// one judgement's one verdict is the touch it decided, and the step
/// that joins the brick glues that pair as given, records its row as
/// deciding it does, restating the judgement's, and decides no face pair
/// of its own.
#[test]
fn a_rest_touch_is_the_unions_one_verdict_and_glues_as_given() {
    let a = finished(
        "a",
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let b = finished(
        "b",
        brick::<f64>((0.25, 0.75), (0.25, 0.75), (1.0, 2.0), tol()),
        tol(),
    );
    let far = finished(
        "far",
        brick::<f64>((5.0, 6.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let members: Vec<NaryMember<'_, f64>> = [&a, &b, &far]
        .into_iter()
        .zip(0..)
        .map(|(body, rank)| NaryMember { body, rank })
        .collect();
    let built = topo::nary_boolean(
        NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    assert!(
        matches!(built.end, NaryEnd::Built) && built.pairwise,
        "a union of three bodies builds, judged pairwise: {:?}",
        built.end
    );
    let [judged] = &built.judgements[..] else {
        panic!(
            "one judgement, the cube and the brick, whose boxes alone meet: {:?}",
            built
                .judgements
                .iter()
                .map(|j| (j.a, j.b))
                .collect::<Vec<_>>()
        );
    };
    let [verdict] = &judged.body.verdicts[..] else {
        panic!("one verdict, the touch: {:?}", judged.body.verdicts);
    };
    assert_eq!(
        (
            judged.a,
            judged.b,
            verdict.a(),
            verdict.b(),
            verdict.relation()
        ),
        (
            0,
            1,
            face_at_z(&a, 1.0),
            face_at_z(&b, 1.0),
            Relation::SameOpposite
        ),
        "the verdict is the cube's top against the brick's bottom, opposed"
    );
    let step = &built.steps[0];
    // The step records the given touch's row, which restates the
    // judgement's, and still records the brick's four bottom corners on
    // the cube's top: there by the glue, each quoting its own offset.
    let top = topo::RowCell::Input {
        input: topo::Operand::A,
        cell: topo::Cell::Face(face_at_z(&a, 1.0)),
    };
    let judged_row = topo::JudgedRow {
        judgement: 0,
        row: judged
            .body
            .coincidences
            .iter()
            .position(|c| c.relation == Relation::SameOpposite)
            .expect("the judgement records the touch's row"),
    };
    assert_eq!(
        step.restated,
        [(0, vec![judged_row])],
        "the step's first row restates the judgement's touch: {:?}",
        step.body.coincidences
    );
    assert_eq!(
        step.body.coincidences[0], judged.body.coincidences[judged_row.row],
        "the handed touch records the row deciding it does"
    );
    assert!(
        step.member == 1
            && step.body.coincidences.len() == 5
            && step.body.coincidences[1..].iter().all(|c| c.site == topo::DecisionSite::VertexFusion
                && matches!(
                    c.cells,
                    [topo::RowCell::Input { input: topo::Operand::B, cell: topo::Cell::Vertex(_) }, t]
                        if t == top
                )),
        "a given step decides no pair of its own, only the corners on the top: {:?}",
        step.body.coincidences
    );
    let volume = |body: &topo::AtRestBody<f64>| {
        topo::test_support::pinned_volume("the measured body", body, tol()).volume
    };
    // Another step follows, so this one's body is no finished one to
    // measure; the last step's is the judged body beside the far block.
    assert!(
        step.body.body.finished().is_none(),
        "a step before the last"
    );
    assert_eq!(
        step.body.body.faces().count(),
        judged.body.body.faces().count(),
        "the given glue builds the judged body"
    );
    let whole = built.steps[1]
        .body
        .body
        .finished()
        .expect("the last step's");
    let apart = volume(&judged.body.body) + volume(&far);
    assert!(
        (volume(whole) - apart).abs() <= 1e-9,
        "the union holds the judged body and the far block: {} and {apart}",
        volume(whole)
    );
}

fn face_at_x(body: &Body<f64>, x: f64) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(Surface::Plane { frame, .. })
                    if frame.axis().x.abs() == 1.0 && frame.origin().x == x
            )
        })
        .map(|(k, _)| k)
        .expect("a face on x")
}

/// **A cut step restates its tools' contact in the tools' own senses**:
/// two holes through a plate sharing the face x = 1. The tools' union
/// judgement decides their two faces on x = 1 opposed (`SameOpposite`).
/// The step cutting the second tool meets the first hole's wall, the
/// first tool's face turned, and records the pair aligned
/// (`SameOriented`), restating the judgement's row: the restated row is
/// about the two tools' faces as they stand, which the step reads one of
/// turned. Red where the step's row is not the judged row's turned
/// relation, or restates another row.
#[test]
fn a_cut_step_restates_its_tools_contact_in_the_tools_own_senses() {
    let plate = finished(
        "plate",
        brick::<f64>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let a = finished(
        "a",
        brick::<f64>((0.5, 1.0), (0.25, 0.75), (-1.0, 2.0), tol()),
        tol(),
    );
    let b = finished(
        "b",
        brick::<f64>((1.0, 1.5), (0.25, 0.75), (-1.0, 2.0), tol()),
        tol(),
    );
    let members: Vec<NaryMember<'_, f64>> = [&plate, &a, &b]
        .into_iter()
        .zip(0..)
        .map(|(body, rank)| NaryMember { body, rank })
        .collect();
    let built = topo::nary_boolean(
        NaryOp::Subtract,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    assert!(
        matches!(built.end, NaryEnd::Built),
        "the plate cut by both holes builds: {:?}",
        built.end
    );
    let place = built
        .judgements
        .iter()
        .position(|j| (j.a, j.b) == (1, 2))
        .expect("the two tools are judged");
    let faces = (face_at_x(&a, 1.0), face_at_x(&b, 1.0));
    let judged_row = built.judgements[place]
        .body
        .coincidences
        .iter()
        .position(|c| c.face_pair() == Some(faces))
        .expect("the tools' judgement records their shared face");
    assert_eq!(
        built.judgements[place].body.coincidences[judged_row].relation,
        Relation::SameOpposite,
        "the tools' faces on x = 1 rest on each other, as the tools stand"
    );
    let judged = topo::JudgedRow {
        judgement: place,
        row: judged_row,
    };
    let step = &built.steps[1];
    let restating: Vec<_> = step
        .restated
        .iter()
        .filter(|(_, rows)| rows.contains(&judged))
        .map(|&(k, _)| step.body.coincidences[k].relation)
        .collect();
    assert_eq!(
        restating,
        [Relation::SameOriented],
        "the step cutting the second tool restates the judged row once, on the first hole's \
         wall read turned: {:?}",
        step.body.coincidences
    );
}
