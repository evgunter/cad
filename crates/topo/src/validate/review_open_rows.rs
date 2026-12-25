//! **A kept rung in band under a bound, at the at-rest gate** (review of
//! PR 11053), and a box it leaves open: a block whose top is a spline sheet that runs on past it, and
//! a cavity that moves with the box, one of whose corners stands past the
//! block's wall `x = 1` in the sheet's own plane. The corner's way to the
//! top's trim is read as an `f64` bound, which shrinks with the box, so it
//! may be in band over the box and past it at a member.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::Body;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{
    FaceGeometry, describe_as_intersections, identity_map, prism_ops,
};
use geom_core::test_support::fixture;
use geom_core::{Decide, Point3, Tol};

/// A flat biquadratic net at `z = 1`, over `[-0.5, 1.5]²`, three times as
/// fast at its far end in `x` as at its near one: a way in the chart is
/// metered at the least speed, so it reads shorter than it is at the wall.
fn sheet<T: Decide>() -> geom::NurbsSurface<T> {
    use geom_core::spline::KnotVector;
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let control = (0..9)
        .map(|k| {
            Point3::new(
                [-0.5, 0.0, 1.5][(k / 3) as usize],
                f64::from(k % 3) - 0.5,
                1.0,
            )
        })
        .collect();
    geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 9])
        .unwrap()
        .fixture_at(T::from_f64)
}

/// The block `[0, 1 + p] × [0, 1] × [0, 1]`, its top on [`sheet`].
fn block<T: Decide + AtRestPolicy>(wall: T) -> Option<Body<T>> {
    let tol = Tol::witness();
    let mut body = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| {
        let at = identity_map::<T>(x, y, z);
        if x == 1.0 {
            Point3::new(wall, at.y, at.z)
        } else {
            at
        }
    };
    let foot = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let ops = prism_ops(
        &mut body,
        &foot,
        (0.0, 1.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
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
            let mate = if edge.he_plus == he {
                edge.he_minus
            } else {
                edge.he_plus
            };
            let side = body
                .get_loop(body.get_half_edge(mate).unwrap().parent_loop)
                .unwrap()
                .face;
            let in_side =
                geom_brep::EdgeDescriptionSpec::chart(body.get_face(side).unwrap().surface);
            (
                h.edge,
                crate::construction::Redescription::KeepsCurve(in_side),
            )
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
    let mut body = block(fixture::<T>(1.0))?;
    let mut cavity = Body::<T>::new();
    // A slanted prism: an affine image, so its faces stay plane, whose one
    // corner at `x = 1`, `z = 1` is the only one near the block's boundary.
    let at = |x: f64, y: f64, z: f64| {
        let at = identity_map::<T>(
            x + corner.out - 0.5 * (1.0 - z),
            y,
            1.0 + corner.up - 0.5 * (1.0 - x) - (1.0 - z),
        );
        Point3::new(at.x + fixture::<T>(k) * p, at.y, at.z)
    };
    let foot = [(0.6, 0.25), (1.0, corner.y), (0.6, 0.75)];
    prism_ops(
        &mut cavity,
        &foot,
        (0.6, 1.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut cavity, tol);
    crate::graft_disjoint_all_keyed(&mut body, &cavity.revert().ok()?).ok()?;
    Some(body.with_solids_merged_for_tests())
}

/// What the gate says of `$body`, how many escalations it leaves, and
/// whether the first is one no smaller box decides, which is what the driver
/// refuses a leaf outright by (`editor_core::drive`, `log_read`).
macro_rules! gate {
    ($body:expr) => {{
        let body = $body;
        let bracket = geom_core::k_stats::Bracket::open();
        let got = super::validate_geometric(&body, Tol::witness());
        let left = bracket.finish().escalations;
        let first = left.first().map(|e| topo_sliver(&e.source));
        (got, left.len(), first)
    }};
}

fn topo_sliver(source: &geom_core::Indeterminate) -> bool {
    crate::clearance::sliver(source).is_some()
}

/// **A corner in band of a spline top's trim, however narrow the box**: every
/// member passes, and main certifies each box. The rung's own search leaves
/// some thousands of readings all over the band, so one of them stands across
/// an edge of it and the ladder is open.
#[test]
fn review_a_box_by_a_spline_tops_trim_is_not_open_at_every_width() {
    let eps = Tol::witness().eps();
    let corner = Corner {
        out: 20.0 * eps,
        y: 0.43,
        up: 0.0,
    };
    let mut seen = Vec::new();
    for half in [0.05, 1e-2, 1e-3, 1e-4, 1e-5].map(|w| w * eps) {
        for p in [-half, 0.0, half] {
            assert_eq!(gate!(hollow(p, 1.0, corner).unwrap()).0, Ok(()));
        }
        let over = geom_core::Interval::from_bounds(-half, half);
        let (got, open, first) = gate!(hollow(over, 1.0, corner).unwrap());
        assert_eq!(got, Ok(()));
        eprintln!(
            "±{:e} ε: {open} open, first a sliver: {first:?}",
            half / eps
        );
        seen.push(open);
    }
    assert!(seen.contains(&0), "open at every width: {seen:?}");
}

/// The block `[0, 4]³` less a cavity whose corner by the wall `x = 4` stands
/// `low` off it at the cavity's foot (its top where not `up`) and `high + p`
/// off it at the other: an
/// affine image of a prism, so its faces stay plane.
fn sheared<T: Decide + AtRestPolicy>(p: T, low: f64, high: f64, up: bool) -> Body<T> {
    let tol = Tol::witness();
    let side = (0.0, 4.0);
    let mut body = crate::test_support_fixtures::brick::<T>(side, side, side, tol);
    let mut cavity = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| {
        let at = identity_map::<T>(x, y, z);
        let up = fixture::<T>(if up { z - 1.0 } else { 3.0 - z } / 2.0);
        let off = fixture::<T>(low) + (fixture::<T>(high) + p - fixture::<T>(low)) * up;
        Point3::new(at.x + off, at.y, at.z)
    };
    let foot = [(1.0, 1.0), (4.0, 1.5), (3.0, 3.0), (1.0, 3.0)];
    prism_ops(
        &mut cavity,
        &foot,
        (1.0, 3.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut cavity, tol);
    crate::graft_disjoint_all_keyed(&mut body, &cavity.revert().unwrap()).unwrap();
    body.with_solids_merged_for_tests()
}

/// **A box whose every member passes is split where it is not certified**:
/// one corner of the cavity in band of the wall from inside throughout, one
/// across the band's edge, in either order. Red where the first escalation is
/// the corner's that is in band throughout: the driver then refuses the leaf
/// as a terminal sliver, though each half of it certifies.
#[test]
fn review_a_box_open_beside_a_corner_in_band_throughout_is_left_to_split() {
    use geom_core::Interval;
    let (eps, k) = (Tol::witness().eps(), Tol::witness().k());
    let half = 0.01 * eps;
    let mut refused = Vec::new();
    for up in [true, false] {
        for low in [-0.5 * k * eps, 0.5 * k * eps] {
            for high in [-k * eps, k * eps] {
                let body = |p| sheared(p, low, high, up);
                let passes = |p: f64| gate!(body(p)).0 == Ok(());
                if ![-half, -0.5 * half, 0.0, 0.5 * half, half]
                    .into_iter()
                    .all(passes)
                {
                    continue;
                }
                let read = |lo, hi| gate!(sheared(Interval::from_bounds(lo, hi), low, high, up));
                let whole = read(-half, half);
                let ends = [read(-half, -0.1 * half), read(0.1 * half, half)];
                eprintln!("up {up} low {low:e} high {high:e}: {whole:?}, ends {ends:?}");
                if whole.2 == Some(true) && ends.iter().any(|e| e.1 == 0) {
                    refused.push((up, low, high));
                }
            }
        }
    }
    assert!(
        refused.is_empty(),
        "refused as slivers, though a split decides them: {refused:?}"
    );
}
