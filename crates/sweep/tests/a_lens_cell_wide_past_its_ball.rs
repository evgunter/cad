//! **A lens cell wide past its ball is split, never refused at once**:
//! the witness shape of `embedchart/lens-exits` (PR 9552) in the
//! program's five poses, at both scalars.
//!
//! The shape is `B ∖ A` of `verbs_germarms2`'s family, at the pose
//! `h = 2` with the seams turned 45°, re-posed: two equal unit rods
//! whose axes meet at right angles, each spun about its own axis, then
//! both moved by a generic rigid motion. It holds two solids, each with a
//! lens at a node of the two walls. At depth 10 the walk asks that node
//! over cells reaching about 0.64 and 0.75 of the radius, far past the
//! ball the pencil concedes (5.5e-5), and reaching no other boundary. In
//! the turned frame, each arc plane's rate across its arc straddles zero
//! over cells that wide. The pencil reads that side as undecided over the
//! cell, so the pair splits, and every solid is `Embedded`. Before PR
//! 9552 those two solids refused `SecondOrder` at the node.
//!
//! The result is asked as built, turned about a generic axis, a hundred
//! units out, mirrored across a generic plane (its rows completed:
//! `topo::mirror_body` carries none), and on non-dyadic coordinates.
//! Each solid is asked the injectivity question alone, at the census
//! door's budgets.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

fn tol() -> Tol {
    Tol::witness()
}

/// The scalars a row builds its body at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + Real
    + geom_core::Certifies
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + Real
        + geom_core::Certifies
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

fn at<T: Scalar>(x: f64) -> T {
    T::from_f64(x)
}

fn v3<T: Scalar>(x: f64, y: f64, z: f64) -> Vec3<T> {
    Vec3::new(at(x), at(y), at(z))
}

/// The unit rod about `z`, from `z = −h` to `h`.
fn rod<T: Scalar>(h: f64) -> Body<T> {
    let lp = profile::circle(Point2::new(at(0.0), at(0.0)), at::<T>(1.0), tol()).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(at(0.0), at(0.0), at(-h)));
    let profile = Profile::new(plane, vec![lp.into()])
        .validate(tol())
        .unwrap();
    topo::LeafBody::into_body(
        extrude(
            &profile,
            Extrusion::Distance {
                depth: at(2.0 * h),
                side: ExtrudeSide::Along,
            },
            tol(),
        )
        .unwrap()
        .body,
    )
}

/// `b` turned `angle` about `axis` through the origin, then moved by
/// `shift`.
fn moved<T: Scalar>(b: &Body<T>, axis: [f64; 3], angle: f64, shift: [f64; 3]) -> Body<T> {
    let motion = geom_core::RigidMotion::rotation_about_normalized_axis(
        Point3::new(at(0.0), at(0.0), at(0.0)),
        v3::<T>(axis[0], axis[1], axis[2]).normalize(),
        at(angle),
    )
    .and_then(|m| m.translated(v3(shift[0], shift[1], shift[2])))
    .unwrap();
    topo::transform_rigid(b, &motion).unwrap()
}

/// `B ∖ A` at `h = 2`, the seams turned 45°, re-posed.
fn witness<T: Scalar>() -> topo::AtRestBody<T> {
    let (h, phi) = (2.0, PI / 4.0);
    let a = moved(&rod::<T>(h), [0.0, 0.0, 1.0], phi, [0.0; 3]);
    let b = moved(
        &moved(&rod::<T>(h), [1.0, 0.0, 0.0], PI / 2.0, [0.0; 3]),
        [0.0, 1.0, 0.0],
        phi,
        [0.0; 3],
    );
    let repose = |x: &Body<T>| moved(x, [1.0, 2.0, 3.0], 0.7, [0.3, -0.45, 0.6]);
    let (a, b) = (
        finished("operand A", repose(&a), tol()),
        finished("operand B", repose(&b), tol()),
    );
    match topo::subtract(&b, &a, tol()) {
        Ok(topo::BooleanResult::Body(res)) => res.body,
        other => panic!("B ∖ A builds, got {other:?}"),
    }
}

/// The five poses of `body`.
fn posed<T: Scalar>(body: &topo::AtRestBody<T>) -> Vec<(&'static str, topo::AtRestBody<T>)> {
    let rigid = |what: &str, axis: [f64; 3], angle: f64, shift: [f64; 3]| {
        finished(what, moved(body, axis, angle, shift), tol())
    };
    let across = topo::Reflection::across(
        Point3::new(at(0.1), at(-0.2), at(0.4)),
        v3(1.0, 2.0, 3.0),
        tol(),
    )
    .unwrap();
    let mirrored =
        topo::test_support::completed(topo::mirror_body(body, &across, tol()).unwrap(), tol())
            .expect("the mirror image's rows complete");
    vec![
        ("as built", body.clone()),
        ("turned", rigid("turned", [2.0, 3.0, 6.0], 0.9, [0.0; 3])),
        (
            "a hundred units out",
            rigid(
                "a hundred units out",
                [0.0, 0.0, 1.0],
                0.0,
                [100.0, -100.0, 100.0],
            ),
        ),
        ("mirrored", finished("mirrored", mirrored, tol())),
        (
            "on non-dyadic coordinates",
            rigid(
                "on non-dyadic coordinates",
                [0.0, 0.0, 1.0],
                0.0,
                [0.1, 1.0 / 3.0, -0.7],
            ),
        ),
    ]
}

/// Every solid of every pose is `Embedded`.
fn every_pose_is_embedded<T: Scalar>(scalar: &str) {
    let band = geom_core::Band::linear(tol()).unwrap();
    for (pose, body) in posed(&witness::<T>()) {
        let of = body.geometric();
        let solids: Vec<_> = of.body().solids().map(|(s, _)| s).collect();
        assert_eq!(solids.len(), 2, "{scalar}, {pose}: B ∖ A holds two solids");
        for solid in solids {
            let faces = of.body().faces_of_solid(solid).unwrap_or_default();
            let budgets = Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            };
            let verdict = topo::clearance::embedded(&of, faces, band, budgets).verdict;
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{scalar}, {pose}, {solid:?}: embedded, got {verdict:?}"
            );
        }
    }
}

#[test]
fn a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_f64() {
    every_pose_is_embedded::<f64>("f64");
}

#[test]
fn a_lens_cell_wide_past_its_ball_is_embedded_in_every_pose_at_interval() {
    // Pinned red at the least ε (main pinned it at 1e-12, on a minted
    // edge 3v1): the boolean refuses `B ∖ A` before any pose is asked, a
    // keyed edge's line-chart incidence read in an enclosure about
    // 1.3e-12 past the band's zero (measured at 1.37e-12)
    // (`work/embedchart/the-lens-witness-does-not-build-at-interval-at-1e-12.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[test_utils::least_eps()],
        "the lens witness at Interval",
        &[
            "B ∖ A builds, got Err(CrossingInsertion { operand: A, edge: EdgeKey(7v1)",
            "DescriptionUncertified { edge: Keyed(EdgeKey(7v1))",
            "Enclosure { lo: 0.0, hi: 2.6558755195153543e-12",
            "band: Band { zero: 1.37e-12, escalate: 1.37e-11 }",
            "predicate: Some(\"geom_brep::ChartIncidence::Line\")",
        ],
        || every_pose_is_embedded::<Interval>("Interval"),
    );
}
