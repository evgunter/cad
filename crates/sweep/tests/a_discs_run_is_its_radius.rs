//! **How far a face runs from its rim** (`topo::edge_wedge_reach`, the run
//! an edge's class is read over): a face that the rim's whole circle bounds
//! runs its radius, however many arcs the rim is cut in, and one that
//! circle does not bound alone runs no further than its stations stand.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Curve3;
use geom_brep::ReadRun;
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point2, RigidMotion, Sym, SymBudget, SymRules, Tol, Vec3,
};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use sweep::test_support::{arc_polygon, extruded};
use sweep::{TubeWindow, tube_along_arc};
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
            let run = ReadRun::run(&reach)?.length().structure_ends()?.pair();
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
/// ball flat past a plane, a rim whole round both of its faces, the disc and
/// what is left of the sphere, less than half of it or more. Every
/// point either face is read at lies on the rim, so the lesser of the two
/// reads 0 where one of them is not raised.
#[test]
fn a_spheres_cap_and_the_rest_of_it_run_the_rims_radius() {
    let tol = Tol::witness();
    let half = 0.75_f64.sqrt();
    let part = |low: f64, high: f64| {
        let at = |y: f64| if y.abs() < 1.0 { half } else { 0.0 };
        let turn = high.asin() - low.asin();
        let mut outline = vec![
            (Point2::new(at(low), low), (turn / 4.0).tan()),
            (Point2::new(at(high), high), 0.0),
        ];
        let flat = if low.abs() < 1.0 { low } else { high };
        outline.push((Point2::new(0.0, flat), 0.0));
        sweep::test_support::revolved_about_y(outline, sweep::Revolution::Full, tol)
    };
    for half in [part(0.5, 1.0), part(-1.0, 0.5)] {
        let rims: Vec<_> = runs(&half).into_iter().filter(|(r, _)| *r < 0.9).collect();
        assert!(!rims.is_empty(), "the cut's rim");
        for (r, (lo, hi)) in rims {
            assert!(
                (r - 0.75_f64.sqrt()).abs() < 1e-12 && (lo - r).abs() < 1e-12 && lo <= hi,
                "radius {r}, run {lo:e} {hi:e}"
            );
        }
    }
}

/// **A face with a hole runs to its middle where the hole leaves it one**: a
/// thin annulus has none and runs its width, and a disc with a small hole
/// beside its rim runs its radius from the rim. Red where a hole is not
/// counted, or where any hole keeps a face from its middle.
#[test]
fn a_face_with_a_hole_runs_to_the_middle_that_it_still_has() {
    for (_, (_, hi)) in runs(&drum::<f64>(&[(2, 2.0, 0.0), (2, 1.99, 0.0)])) {
        assert!(hi < 0.01 + 1e-12, "the annulus is 0.01 wide: {hi:e}");
    }
    for (r, (lo, hi)) in runs(&drum::<f64>(&[(2, 2.0, 0.0), (2, 0.1, 1.85)])) {
        if r > 1.0 {
            assert!(2.0 - 1e-12 < lo && hi < 2.0 + 1e-12, "{lo:e} {hi:e}");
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
/// cap's rim states the one circle, the seam of one half a turn on. So they
/// do off the axes with sizes that round: turned about a skew axis at `f64`,
/// and about the sketch's normal at `Sym<Interval>` with the tube's radius
/// over a box, where a bend turned about a skew axis does not finish. Red (a
/// run of 0) where only a quadric past the rim raises a cap.
#[test]
fn a_bends_caps_run_the_tubes_radius() {
    fn at<T: Decide + topo::AtRestPolicy + geom_brep::ScalarLanes>(
        minor: T,
        half: f64,
        axis: [f64; 3],
    ) {
        let num = T::from_f64;
        let axis = Vec3::new(num(axis[0]), num(axis[1]), num(axis[2])).normalize();
        let origin = geom_core::Point3::origin();
        let turned = RigidMotion::rotation_about_normalized_axis(origin, axis, num(0.9));
        let turned = turned.expect("a turn");
        for (frame, major, turn) in [(RigidMotion::identity(), 2.0, 1.0), (turned, 1.9, 0.7)] {
            let window = TubeWindow::Arc {
                t0: T::zero(),
                t1: num(turn),
            };
            let tube = tube_along_arc(frame, num(major), window, minor, Tol::witness());
            let body = tube.expect("a bend").body;
            let rims: Vec<_> = runs(&body).into_iter().filter(|(r, _)| *r < 1.0).collect();
            assert_eq!(rims.len(), 4, "{}: two arcs at either end", T::NAME);
            for (r, (lo, hi)) in rims {
                let room = half + 1e-12;
                assert!(
                    (lo - r).abs() < room && (hi - r).abs() < room && lo <= hi,
                    "{}: radius {r} ± {half}, run {lo:e} {hi:e}",
                    T::NAME
                );
            }
        }
    }
    at::<f64>(0.37, 0.0, [1.0, -2.0, 0.7]);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let half = Tol::witness().eps() / 16.0;
        let (lo, hi) = (0.37 - half, 0.37 + half);
        let symbol = ParamSymbol::new(test_utils::symbol_id("a_bends_tube_radius"));
        let minor = Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi);
        at::<Sym<Interval>>(minor, half, [0.0, 0.0, 1.0]);
    });
}

/// **A disc cut out of a ring runs from its rim to its middle**, though its
/// rim is no circle: a slot sawn beside a ring's axis has two flat faces, each
/// bounded by a spiric oval round the tube. Red (a run of 0) where only a
/// circle or an ellipse raises a face.
#[test]
fn a_disc_sawn_out_of_a_ring_runs_to_its_middle() {
    let tol = Tol::witness();
    let end = |y| (Point2::new(2.0, y), 1.0);
    let whole = sweep::test_support::revolved_about_y(
        vec![end(-0.5), end(0.5)],
        sweep::Revolution::Full,
        tol,
    );
    let blade = [(1.0, -2.0), (3.0, -2.0), (3.0, 2.0), (1.0, 2.0)];
    let blade = extruded(
        SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, -0.05)),
        vec![bulge_loop(
            blade.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
        )],
        0.1,
        tol,
    );
    let [whole, blade] = [whole, blade].map(|b| topo::finish(topo::Built::of(b), tol).unwrap());
    let sawn = topo::subtract(&whole, &blade, tol).expect("a ring is sawn");
    let sawn = &sawn.body().expect("a body").body;
    let band = Band::linear(tol).expect("a band");
    let mut rims = 0;
    for (edge, _) in sawn.edges() {
        let carrier = sawn.edge(edge).unwrap().certified().unwrap().carrier();
        if !matches!(carrier, Curve3::Spiric { .. }) {
            continue;
        }
        rims += 1;
        let reach = topo::edge_wedge_reach(sawn, edge, band).expect("a reach");
        let run = ReadRun::run(&reach).expect("a run").length();
        assert!((0.45..=0.5 + 1e-9).contains(&run), "{edge:?}: {run:e}");
    }
    assert!(rims >= 2, "a rim at either face: {rims}");
}
