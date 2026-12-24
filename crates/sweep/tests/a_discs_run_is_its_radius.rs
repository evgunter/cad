//! **How far a face runs from its rim** (`topo::edge_wedge_reach`, the run
//! an edge's class is read over): a face that the rim's whole circle bounds
//! runs its radius, however many arcs the rim is cut in, and one that
//! circle does not bound alone runs no further than its stations stand.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_brep::ReadAcross;
use geom_core::{Band, Decide, Interval, Point2, Tol};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::test_support::{arc_polygon, extruded};
use topo::Body;

const HEIGHT: f64 = 5.0;

/// Each circular edge's radius and the narrower face's run from it, as the
/// scalar's enclosures.
fn runs<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes>(
    body: &Body<T>,
) -> Vec<(f64, (f64, f64))> {
    let band = Band::linear(Tol::witness()).expect("a band");
    let read: Vec<_> = body
        .edges()
        .filter_map(|(key, _)| {
            let curve = body.edge(key)?.certified()?;
            let Curve3::Circle(circle) = curve.carrier() else {
                return None;
            };
            let reach = topo::edge_wedge_reach(body, key, band)?;
            let run = ReadAcross::run(&reach).length().structure_ends()?.pair();
            Some((circle.radius().middle()?, run))
        })
        .collect();
    assert!(!read.is_empty(), "the body has rims");
    read
}

/// The solid over loops of arcs, each its count, its radius and its centre's
/// `x`, the first the outer one and the rest holes.
fn drum<T: Decide + topo::AtRestPolicy>(loops: &[(usize, f64, f64)]) -> Body<T> {
    let loops = loops.iter().map(|&(n, r, x)| {
        let arcs = arc_polygon(n, r, Point2::new(x, 0.0)).into_iter();
        let at = |x: f64| T::from_f64(x);
        bulge_loop(
            arcs.map(|(p, bulge)| (Point2::new(at(p.x), at(p.y)), at(bulge)))
                .collect(),
        )
    });
    extruded(
        SketchPlane::xy(),
        loops.collect(),
        T::from_f64(HEIGHT),
        Tol::witness(),
    )
}

/// **A cap runs its radius from its rim**, and the wall beside it is the
/// longer. Red (a run of 0, or an enclosure of it) where the run is read off
/// the cap's stations, all of which lie on the rim.
#[test]
fn a_cap_runs_its_radius_however_its_rim_is_cut() {
    fn at<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes>() {
        for arcs in [2, 3, 5] {
            for (r, (lo, hi)) in runs(&drum::<T>(&[(arcs, 2.0, 0.0)])) {
                assert!(
                    (r - 2.0).abs() < 1e-12 && 2.0 - 1e-12 < lo && hi < 2.0 + 1e-12,
                    "{} arcs at {}: {lo:e} {hi:e}",
                    arcs,
                    T::NAME
                );
            }
        }
    }
    at::<f64>();
    at::<Interval>();
}

/// **A face that is not flat runs it too, on either side of the rim**: a
/// ball cut by a plane, a rim in two arcs whole round both of its faces, the
/// disc and what is left of the sphere, less than half of it or more. Every
/// point either face is read at lies on the rim, so the lesser of the two
/// reads 0 where one of them is not raised.
#[test]
fn a_spheres_cap_and_the_rest_of_it_run_the_rims_radius() {
    for z in [-0.5, 0.5] {
        let (body, _) = topo::test_support::sphere_cap(z, Tol::witness());
        for (r, (lo, hi)) in runs(&body) {
            assert!(
                (r - 0.75_f64.sqrt()).abs() < 1e-12 && (lo - r).abs() < 1e-12 && lo <= hi,
                "cut at {z}: radius {r}, run {lo:e} {hi:e}"
            );
        }
    }
}

/// **A face with a hole is not raised, however near its rim the hole is**:
/// a thin annulus runs its width, and a disc with a small hole beside its
/// rim no further than the hole's far side, or its width from the hole.
/// Red where a face is raised for having a circle among its edges.
#[test]
fn a_face_with_a_hole_runs_no_further_than_its_stations() {
    for (_, (_, hi)) in runs(&drum::<f64>(&[(2, 2.0, 0.0), (2, 1.99, 0.0)])) {
        assert!(hi < 0.01 + 1e-12, "the annulus is 0.01 wide: {hi:e}");
    }
    for (r, (_, hi)) in runs(&drum::<f64>(&[(2, 2.0, 0.0), (2, 0.1, 1.85)])) {
        if r > 1.0 {
            assert!(hi < 0.25 + 1e-12, "the hole's far side: {hi:e}");
        }
    }
}

/// **Two arcs of two circles are no one circle**: a lens runs its width from
/// either arc, and not the radius of the arc.
#[test]
fn a_lens_is_no_disc() {
    let corner = |x: f64| (Point2::new(x, 0.0), 0.1);
    let loops = vec![bulge_loop(vec![corner(-1.0), corner(1.0)])];
    let lens = extruded(SketchPlane::xy(), loops, HEIGHT, Tol::witness());
    for (r, (_, hi)) in runs(&lens) {
        assert!(r > 5.0 && hi < 0.2 + 1e-12, "radius {r}, run {hi:e}");
    }
}

/// **A bend's end caps run the tube's radius**, though the wall past their
/// rims is a torus, which a plane can meet in two circles: every arc of a
/// cap's rim states the one circle, the seam of one half a turn on. Red where only a quadric past the
/// rim raises a cap.
#[test]
fn a_bends_caps_run_the_tubes_radius() {
    let window = sweep::TubeWindow::Arc { t0: 0.0, t1: 1.0 };
    let frame = geom_core::RigidMotion::identity();
    let tube = sweep::tube_along_arc(frame, 2.0, window, 0.5, Tol::witness()).expect("a bend");
    let rims: Vec<_> = runs(&tube.body)
        .into_iter()
        .filter(|(r, _)| (r - 0.5).abs() < 1e-12)
        .collect();
    assert!(rims.len() >= 2, "a rim at either end");
    for (r, (lo, hi)) in rims {
        assert!(
            (lo - r).abs() < 1e-12 && lo <= hi,
            "radius {r}, run {lo:e} {hi:e}"
        );
    }
}
