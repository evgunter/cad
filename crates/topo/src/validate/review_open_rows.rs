//! **A kept rung in band under a bound, at the at-rest gate** (review of
//! PR 11053): a block whose top is a spline sheet that runs on past it, and
//! whose wall `x = 1` moves with the box; a cavity, one of whose corners
//! stands past that wall in the sheet's own plane. The corner's way to the
//! top's trim is read as an `f64` bound, which shrinks with the box, so it
//! may be in band over the box and past it at a member.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, identity_map, prism_ops,
};
use crate::{Body, ValidationError};
use geom_core::test_support::fixture;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Decide, Point3, Tol};

/// A flat biquadratic net at `z = 1`, over `[-0.5, 1.5]²`.
fn sheet<T: Decide>() -> geom::NurbsSurface<T> {
    use geom_core::spline::KnotVector;
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..9)
        .map(|k| identity_map::<T>(f64::from(k / 3) - 0.5, f64::from(k % 3) - 0.5, 1.0))
        .collect();
    geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap()
}

/// The block `[0, 1 + p] × [0, 1] × [0, 1]`, its top on [`sheet`].
fn block<T: Decide + AtRestPolicy>(wall: T) -> Option<Body<T>> {
    let tol = Tol::witness();
    let mut body = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| {
        let at = identity_map::<T>(x, y, z);
        if x == 1.0 { Point3::new(wall, at.y, at.z) } else { at }
    };
    let foot = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let ops = prism_ops(&mut body, &foot, (0.0, 1.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut body, tol);
    let top = ops.seed.face;
    let outer = body.get_face(top).unwrap().outer;
    let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
    else {
        unreachable!("the block's top is a cycle")
    };
    let redescriptions: Vec<_> = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|he| {
            let h = body.get_half_edge(he).unwrap();
            let edge = body.get_edge(h.edge).unwrap();
            let mate = if edge.he_plus == he { edge.he_minus } else { edge.he_plus };
            let side = body
                .get_loop(body.get_half_edge(mate).unwrap().parent_loop)
                .unwrap()
                .face;
            let in_side =
                geom_brep::EdgeDescriptionSpec::chart(body.get_face(side).unwrap().surface);
            (h.edge, crate::construction::Redescription::KeepsCurve(in_side))
        })
        .collect();
    body.lifting_rechart_refusals_for_tests(|b| {
        b.set_face_surfaces_describing(
            vec![crate::construction::Rechart::new(
                geom::Surface::Nurbs(std::sync::Arc::new(sheet::<T>())),
                top,
                geom_brep::FaceSense::ALONG,
            )],
            &redescriptions,
            tol,
        )
    })
    .ok()?;
    crate::pcurves::mint_pcurves(&mut body, tol).ok()?;
    Some(body)
}

/// Where the cavity's one corner stands: `1 + out`, `y`, `1 + up`.
#[derive(Clone, Copy, Debug)]
struct Corner {
    out: f64,
    y: f64,
    up: f64,
}

fn hollow<T: Decide + AtRestPolicy>(p: T, k: f64, corner: Corner) -> Option<Body<T>> {
    let tol = Tol::witness();
    let mut body = block(fixture::<T>(1.0) + fixture::<T>(k) * p)?;
    let mut cavity = Body::<T>::new();
    // A slanted prism: an affine image, so its faces stay plane, whose one
    // corner at `x = 1`, `z = 1` is the only one near the block's boundary.
    let at = |x: f64, y: f64, z: f64| {
        identity_map::<T>(
            x + corner.out - 0.5 * (1.0 - z),
            y,
            1.0 + corner.up - 0.5 * (1.0 - x) - (1.0 - z),
        )
    };
    let foot = [(0.6, 0.25), (1.0, corner.y), (0.6, 0.75)];
    prism_ops(&mut cavity, &foot, (0.6, 1.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut cavity, tol);
    crate::graft_disjoint_all_keyed(&mut body, &cavity.revert().ok()?).ok()?;
    Some(body.with_solids_merged_for_tests())
}

macro_rules! gate {
    ($p:expr, $k:expr, $c:expr) => {
        hollow($p, $k, $c).map(|body| super::validate_geometric(&body, Tol::witness()))
    };
}

/// What the gate says: `Some(true)` it passes, `None` it refuses.
fn said(read: Option<Result<(), Vec<ValidationError>>>) -> Option<bool> {
    matches!(read, Some(Ok(()))).then_some(true)
}

#[test]
fn review_the_premise_a_cavity_by_a_spline_tops_trim_at_f64() {
    let eps = Tol::witness().eps();
    for out in [-0.2, 0.0, 5.0 * eps, 9.0 * eps, 9.9 * eps, 10.2 * eps, 11.0 * eps, 30.0 * eps] {
        let c = Corner { out, y: 0.43, up: if out < -0.1 { -0.2 } else { 0.0 } };
        eprintln!("{out:e}: built {} {:?}", hollow(0.0, 1.0, c).is_some(), gate!(0.0, 1.0, c));
    }
}

#[test]
fn review_a_corner_about_a_spline_tops_trim_is_read_so_at_every_member() {
    let eps = Tol::witness().eps();
    let mut draw = Draw(0x11053);
    let mut tally = Tally::default();
    let n: usize = std::env::var("RV_N").ok().and_then(|n| n.parse().ok()).unwrap_or(400);
    let mut passed = 0;
    for _ in 0..n {
        let part = |draw: &mut Draw| (draw.word() % 10_000) as f64 / 10_000.0;
        let corner = Corner {
            out: (9.2 + 2.2 * part(&mut draw)) * eps,
            y: 0.3 + 0.4 * part(&mut draw),
            up: (1.6 * part(&mut draw) - 0.8) * eps,
        };
        let k = draw.pick(&[1.0, -1.0]);
        let half = draw.pick(&[0.01, 0.04, 0.1, 0.3]) * eps;
        passed += usize::from(said(gate!(0.0, k, corner)).is_some());
        trial(
            &mut tally,
            (half, Tol::witness()),
            |p| said(gate!(p, k, corner)),
            |p| said(gate!(p, k, corner)),
            || format!("{corner:?} k {k} ±{half:e}"),
        );
    }
    eprintln!("spline top: middle passes {passed}; {tally:?}");
    assert_eq!((tally.wrong, tally.refused, tally.certified), (0, 0, 0), "{:?}", tally.shown);
}

/// The block `[0, 4]³` less a cavity whose corner by the wall `x = 4` stands
/// `low` off it at the cavity's foot and `high + p` off it at its top: an
/// affine image of a prism, so its faces stay plane.
fn sheared<T: Decide + AtRestPolicy>(p: T, low: f64, high: f64) -> Body<T> {
    let tol = Tol::witness();
    let side = (0.0, 4.0);
    let mut body = crate::test_support_fixtures::brick::<T>(side, side, side, tol);
    let mut cavity = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| {
        let at = identity_map::<T>(x, y, z);
        let up = fixture::<T>((z - 1.0) / 2.0);
        let off = fixture::<T>(low) + (fixture::<T>(high) + p - fixture::<T>(low)) * up;
        Point3::new(at.x + off, at.y, at.z)
    };
    let foot = [(1.0, 1.0), (4.0, 1.5), (3.0, 3.0), (1.0, 3.0)];
    prism_ops(&mut cavity, &foot, (1.0, 3.0), at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut cavity, tol);
    crate::graft_disjoint_all_keyed(&mut body, &cavity.revert().unwrap()).unwrap();
    body.with_solids_merged_for_tests()
}

/// **A box whose every member passes is split where it is not certified**:
/// one corner of the cavity in band of the wall from inside throughout, one
/// across the band's edge.
#[test]
fn review_a_box_open_beside_a_corner_in_band_throughout_is_left_to_split() {
    use geom_core::Interval;
    let eps = Tol::witness().eps();
    let k = Tol::witness().k();
    let mut seen = Vec::new();
    for low in [-0.5 * k * eps, -0.4 * k * eps] {
        for half in [0.01, 0.04].map(|w| w * eps) {
            let high = -k * eps;
            for p in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                assert_eq!(
                    super::validate_geometric(&sheared(p * half, low, high), Tol::witness()),
                    Ok(()),
                    "every member passes"
                );
            }
            let read = |lo: f64, hi: f64| {
                let bracket = geom_core::k_stats::Bracket::open();
                let got = super::validate_geometric(
                    &sheared(Interval::from_bounds(lo, hi), low, high),
                    Tol::witness(),
                );
                let log = bracket.finish();
                let first = log.escalations.first();
                (got.is_ok(), first.map(|e| (e.source.terminal_sliver, e.predicate())))
            };
            seen.push((read(-half, half), read(-half, -0.5 * half), read(0.5 * half, half)));
        }
    }
    eprintln!("whole, lower end, upper end: {seen:?}");
    for (whole, lower, upper) in &seen {
        assert!(
            !(matches!(whole.1, Some((true, _))) && (lower.1.is_none() || upper.1.is_none())),
            "refused as a terminal sliver where a split answers: {whole:?} {lower:?} {upper:?}"
        );
    }
}
