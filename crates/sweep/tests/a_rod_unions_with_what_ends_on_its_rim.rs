//! **A rod unions with a body built on its end cap**, two bodies whose
//! walls both end on the cap's rim: a half ball, whose sphere leaves the
//! rim G1 off the rod's cylinder (a π junction whose relative curvature
//! is definite all round), and a frustum, whose cone leaves it at a
//! corner (no junction: the crossing lanes meet it as any corner). The
//! glue door routes each rim before it reads anything of the pair, and
//! each union is the two volumes' sum, sound at tier 3 and 3′, in both
//! member orders.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult, FinishedBody as _};

/// The rod: radius 1, `y ∈ [−2, 0]`, about the sketch `y` axis.
fn rod() -> AtRestBody<f64> {
    let body = revolved_about_y(
        vec![
            (Point2::new(0.0, -2.0), 0.0),
            (Point2::new(1.0, -2.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(0.0, 0.0), 0.0),
        ],
        Revolution::Full,
        Tol::witness(),
    );
    finished("the rod", body, Tol::witness())
}

/// The unit ball's half above `y = 0`, on the rod's cap.
fn half_ball() -> AtRestBody<f64> {
    let body = revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), (PI / 8.0).tan()),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        Tol::witness(),
    );
    finished("the half ball", body, Tol::witness())
}

/// A frustum on the rod's cap: radius 1 at `y = 0` to 0.8 at `y = 1`.
fn frustum() -> AtRestBody<f64> {
    let body = revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(0.8, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        Tol::witness(),
    );
    finished("the frustum", body, Tol::witness())
}

#[track_caller]
fn unions_at(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, want: f64) {
    for (order, x, y) in [("rod first", a, b), ("rod second", b, a)] {
        let what = format!("{what}, {order}");
        let Ok(BooleanResult::Body(bb)) = topo::union(x, y, Tol::witness()) else {
            panic!("{what}: the union builds one body");
        };
        assert_eq!(bb.body.solids().count(), 1, "{what}: one solid");
        assert_eq!(
            topo::validate_geometric(&bb.body, Tol::witness()),
            Ok(()),
            "{what}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&bb.body, bb.contacts(), Tol::witness()),
            Ok(()),
            "{what}: tier 3′"
        );
        let v = topo::test_support::pinned_volume("the union", &bb.body, Tol::witness()).volume;
        assert!(
            (v - want).abs() <= 1e-12 * want,
            "{what}: volume {v} against the closed form {want}"
        );
    }
}

#[test]
fn a_rod_unions_with_a_half_ball_on_its_cap() {
    unions_at("half ball", &rod(), &half_ball(), 2.0 * PI + 2.0 / 3.0 * PI);
}

/// **The two bodies moved off the origin union alike.** The rim is one
/// closed edge, both its ends at one vertex. Centred at the origin, its
/// carrier's point a whole turn on is `2.4e-16` off the vertex, `sin 2π` as
/// it rounds; centred 5 off it, that rounds away and the two ends are one
/// point to the bit. Red where which end the junction is at is read off the
/// two ends' distances from it, which tie here.
#[test]
fn a_rod_unions_with_a_half_ball_on_its_cap_off_the_origin() {
    let off = geom_core::RigidMotion::translation(geom_core::Vec3::new(5.0, 0.0, 5.0)).unwrap();
    let moved = |body: AtRestBody<f64>| body.moved(&off, Tol::witness()).unwrap();
    unions_at(
        "half ball off the origin",
        &moved(rod()),
        &moved(half_ball()),
        2.0 * PI + 2.0 / 3.0 * PI,
    );
}

#[test]
fn a_rod_unions_with_a_frustum_on_its_cap() {
    let frustum_volume = PI / 3.0 * (1.0 + 0.8 + 0.64);
    unions_at("frustum", &rod(), &frustum(), 2.0 * PI + frustum_volume);
}

/// **A fold step handed a rim junction records its row**: the rod, the
/// half ball on its cap and a block far from both. The judgement glues
/// the rod and the ball as a junction on the cap's rim and records its
/// row; the step joining the ball is handed that junction and records the
/// row deciding it records, restating the judgement's. Red where a handed
/// junction records no row.
#[test]
fn a_fold_step_handed_a_rim_junction_records_its_row() {
    let far = finished(
        "the far block",
        topo::test_support::brick::<f64>((10.0, 11.0), (0.0, 1.0), (0.0, 1.0), Tol::witness()),
        Tol::witness(),
    );
    let (rod, ball) = (rod(), half_ball());
    let members: Vec<topo::NaryMember<'_, f64>> = [&rod, &ball, &far]
        .into_iter()
        .zip(0..)
        .map(|(body, rank)| topo::NaryMember { body, rank })
        .collect();
    let run = topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        Tol::witness(),
    );
    assert!(
        matches!(run.end, topo::NaryEnd::Built),
        "the three build: {:?}",
        run.end
    );
    let [judged] = &run.judgements[..] else {
        panic!("one judgement, the rod and the ball");
    };
    let junction = judged
        .body
        .coincidences
        .iter()
        .position(|c| c.relation == topo::Relation::RimJunction)
        .expect("the judgement records the junction's row");
    let step = &run.steps[0];
    let restating: Vec<topo::Relation> = step
        .restated
        .iter()
        .filter(|(_, rows)| {
            rows.contains(&topo::JudgedRow {
                judgement: 0,
                row: junction,
            })
        })
        .map(|&(k, _)| step.body.coincidences[k].relation)
        .collect();
    assert_eq!(
        restating,
        [topo::Relation::RimJunction],
        "the step joining the ball records the handed junction's row once, restating the \
         judgement's: {:?}",
        step.body.coincidences
    );
}
