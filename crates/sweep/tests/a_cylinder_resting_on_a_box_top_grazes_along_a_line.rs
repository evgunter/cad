//! **A cylinder resting on a box's top grazes it along a line, and the
//! Boolean never builds the graze wrong.** The cylinder of radius ½
//! about `y`, `0 ≤ y ≤ 1`, and a box whose top `z = −½` (or bottom
//! `z = ½`) holds the line where the wall is tangent to it, `x = 0`.
//! The wall's germ at that line lies in the box's face, whose side is
//! the second order's (`boolean::join`'s `material_beside` passes it and
//! nothing).
//!
//! - Where the box reaches past both rims, the touch line runs rim to
//!   rim, and each op builds at its closed form, the touch a line of
//!   no volume: `∪` the sum, `∩` empty, `∖` the operand. The union's
//!   two solids touch along the line, recorded, and its tier 3′ census on
//!   those records ends at most at the curved cross-solid backstop: it
//!   cannot yet tell whether a curved face of one touches the other.
//! - Where the box's face ends inside the wall, the touch line ends on
//!   the wall at the box's edges, which cross it with no vertex there:
//!   the crossing layer reads each where it meets the line the glue
//!   decided, and each op builds at its closed form as above.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::membership::{self, Region, cuboid};
use geom_core::{Point2, Point3, Tol};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{
    AtRestBody, BooleanError, BooleanResult, intersect, subtract, union, validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The cylinder's volume.
const CYL: f64 = core::f64::consts::PI / 4.0;

fn cylinder() -> AtRestBody<f64> {
    finished(
        "the cylinder",
        revolved_about_y(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(0.5, 0.0), 0.0),
                (Point2::new(0.5, 1.0), 0.0),
                (Point2::new(0.0, 1.0), 0.0),
            ],
            Revolution::Full,
            tol(),
        ),
        tol(),
    )
}

fn the_cylinder() -> Region {
    Box::new(|p: Point3<f64>| (0.5 - p.x.hypot(p.z)).min(p.y).min(1.0 - p.y))
}

fn a_box(y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished(
        "the box",
        topo::test_support::brick::<f64>((-1.0, 1.0), y, z, tol()),
        tol(),
    )
}

/// **Past both rims, every op builds at its closed form.**
#[test]
fn a_box_past_both_rims_builds_every_op_at_its_closed_form() {
    every_op_at_its_closed_form((-0.5, 1.5), (-1.5, -0.5));
}

/// **A box face ending inside the wall builds every op at its closed
/// form**, on the box's top below the wall and its bottom above it: the
/// box's edges cross the touch line on the wall with no vertex there,
/// and the crossing layer reads them where they meet the line the glue
/// decided.
#[test]
fn a_box_face_ending_inside_the_wall_builds_every_op_at_its_closed_form() {
    for z in [(-1.5, -0.5), (0.5, 1.5)] {
        every_op_at_its_closed_form((0.25, 0.75), z);
    }
}

/// Every op of the cylinder and the box over `y`, `z` in both orders, at
/// its closed form: the touch a line of no volume.
fn every_op_at_its_closed_form(y: (f64, f64), z: (f64, f64)) {
    let (cyl, tool) = (cylinder(), a_box(y, z));
    let size = 2.0 * (y.1 - y.0) * (z.1 - z.0);
    let lattice = (
        Point3::new(-1.05, y.0.min(0.0) - 0.05, z.0.min(-0.5) - 0.05),
        Point3::new(1.05, y.1.max(1.0) + 0.05, z.1.max(0.5) + 0.05),
    );
    let b = move || cuboid((-1.0, 1.0), y, z);
    let body = |r: Result<BooleanResult<f64>, BooleanError>, what: &str| match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    let union_region = move || -> Region { Box::new(move |p| the_cylinder()(p).max(b()(p))) };
    for (op, r) in [
        ("cylinder ∪ box", union(&cyl, &tool, tol())),
        ("box ∪ cylinder", union(&tool, &cyl, tol())),
    ] {
        let Ok(BooleanResult::Body(u)) = r else {
            panic!("{op}: {r:?}");
        };
        membership::holds_short_of_tier_3_prime(
            op,
            &u.body,
            CYL + size,
            &union_region(),
            lattice,
            9,
        );
        // C7: the touch is recorded, the wall and the box's face meeting
        // through their interiors, and 3′ on those records ends at most at
        // the census's curved cross-solid backstop.
        assert!(
            u.contacts().face_face().count() >= 1,
            "{op}: the touch's face–face record, got {:?}",
            u.contacts()
        );
        let census = validate_pseudomanifold(&u.body, u.contacts(), tol());
        assert!(
            census.as_ref().err().is_none_or(|errors| {
                crate::common::touch_union::only_the_census_frontier(&u.body, errors)
            }),
            "{op}: 3′ on its records: {census:?}"
        );
    }
    for (op, r, want, region) in [
        (
            "cylinder ∖ box",
            subtract(&cyl, &tool, tol()),
            CYL,
            the_cylinder(),
        ),
        ("box ∖ cylinder", subtract(&tool, &cyl, tol()), size, b()),
    ] {
        membership::holds(op, &body(r, op), want, &region, lattice, 9);
    }
    for (op, r) in [
        ("cylinder ∩ box", intersect(&cyl, &tool, tol())),
        ("box ∩ cylinder", intersect(&tool, &cyl, tol())),
    ] {
        assert!(matches!(r, Ok(BooleanResult::Empty)), "{op}: {r:?}");
    }
}

/// **A fold step handed a tangency off its touch records its row**: the
/// cylinder resting on the box's top edge, the touch line on that edge,
/// so the line runs through the wall's interior but not the box face's,
/// and a third block far from both. The judgement glues the pair tangent
/// along the line and records its row with no face–face touch; the step
/// joining the box is handed that tangency and records the row deciding
/// it records, restating the judgement's. Red where a handed tangency
/// records a row only beside a touch.
#[test]
fn a_fold_step_handed_a_tangency_off_its_touch_records_its_row() {
    let cyl = cylinder();
    let edge = finished(
        "the box on the line",
        topo::test_support::brick::<f64>((0.0, 1.0), (-0.5, 1.5), (-1.5, -0.5), tol()),
        tol(),
    );
    let far = finished(
        "the far block",
        topo::test_support::brick::<f64>((10.0, 11.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let members: Vec<topo::NaryMember<'_, f64>> = [&cyl, &edge, &far]
        .into_iter()
        .zip(0..)
        .map(|(body, rank)| topo::NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    );
    assert!(
        matches!(run.end, topo::NaryEnd::Built),
        "the three build: {:?}",
        run.end
    );
    let [judged] = &run.judgements[..] else {
        panic!("one judgement, the cylinder and the box");
    };
    let tangent = judged
        .body
        .coincidences
        .iter()
        .position(|c| c.relation == topo::Relation::SurfaceTangent)
        .expect("the judgement records the tangency's row");
    assert_eq!(
        judged.body.contacts().face_face().count(),
        0,
        "the premise: the line runs through no box face's interior, so no touch"
    );
    let step = &run.steps[0];
    for (what, contacts) in [
        ("the judgement", judged.body.contacts()),
        ("the step", step.body.contacts()),
    ] {
        assert_eq!(
            contacts.edge_face().count(),
            1,
            "{what} records the box's edge lying in the wall: {contacts:?}"
        );
    }
    assert_eq!(
        step.restated,
        [(
            0,
            vec![topo::JudgedRow {
                judgement: 0,
                row: tangent
            }]
        )],
        "the step records the handed tangency's row first, restating the judgement's: {:?}",
        step.body.coincidences
    );
    assert_eq!(
        step.body.coincidences, judged.body.coincidences,
        "the step joining the box records the rows deciding the pair records"
    );
}
