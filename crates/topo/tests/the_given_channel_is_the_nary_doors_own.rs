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
    // judgement's, and still decides the brick's four bottom corners on
    // the cube's top, by value.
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
    let volume = |out: &topo::BooleanBody<f64>| {
        topo::test_support::pinned_volume("the measured body", &out.body, tol()).volume
    };
    assert_eq!(
        (volume(&step.body), step.body.body.faces().count()),
        (volume(&judged.body), judged.body.body.faces().count()),
        "the given glue builds the judged body"
    );
}
