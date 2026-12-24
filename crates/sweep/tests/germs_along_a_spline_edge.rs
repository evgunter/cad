//! **The join along spline edges of both solids leaves what it leaves
//! along the circles they lie on.** Two round prisms stand one on the
//! other with their arcs in common, and the join's germs run along those
//! arcs. The arcs are restated on rational splines of the same points
//! between the reduction and the join
//! (`topo::test_support::JoinedOperands::on_splines`), so that the join alone
//! reads them, and the prisms' level walls need no merging. And a whole
//! union along an ellipse edge of both, which needs no restating.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished, prism_at};
use topo::{Body, BooleanOp, BooleanResult};

/// The edges of `body` in millionths: whether each is a spline, its ends
/// sorted, which the splines' uneven pace does not move.
type Shape = Vec<(bool, [[i64; 3]; 2])>;

fn shape(body: &Body<f64>) -> Shape {
    #[allow(clippy::cast_possible_truncation)]
    let key = |p: Point3<f64>| [p.x, p.y, p.z].map(|c| (c * 1e6).round() as i64);
    let mut out: Shape = body
        .edges()
        .filter_map(|(_, e)| {
            let curve = body.get_curve_geom(e.curve)?.certified()?;
            let (t0, t1) = curve.params();
            let mut ends = [t0, t1].map(|t| key(curve.carrier().eval(t)));
            ends.sort_unstable();
            Some((matches!(curve.carrier(), geom::Curve3::Nurbs(_)), ends))
        })
        .collect();
    out.sort_unstable();
    out
}

#[test]
fn the_join_along_spline_arcs_leaves_what_it_leaves_along_circles() {
    let tol = Tol::witness();
    let q = (core::f64::consts::PI / 8.0).tan();
    let on = |z: f64, corners: &[(f64, f64, f64)]| {
        let corners = corners.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
        prism_at(corners.collect(), z, 1.0, tol)
    };
    let drum = [(1.0, 0.0, q), (0.0, 1.0, q), (-1.0, 0.0, q), (0.0, -1.0, q)];
    let half = [(1.0, 0.0, q), (0.0, 1.0, q), (-1.0, 0.0, 0.0)];
    let quarter = [(1.0, 0.0, q), (0.0, 1.0, 0.0), (0.0, 0.0, 0.0)];
    let below = on(0.0, &drum);
    for (name, above, arcs) in [
        ("drum", on(1.0, &drum), 4),
        ("half", on(1.0, &half), 2),
        ("quarter", on(1.0, &quarter), 1),
    ] {
        for (order, a, b) in [("on top", &below, &above), ("below", &above, &below)] {
            let join = |skew| {
                topo::test_support::JoinedOperands::on_splines(BooleanOp::Union, a, b, skew, tol)
                    .unwrap()
            };
            let circles = join(None);
            assert_eq!(circles.restated, [arcs; 2], "{name} {order}");
            assert!(matches!(circles.polygons, Ok(1)), "{name} {order}");
            for skew in [1.0, 30.0, 1.0 / 30.0] {
                let what = format!("{name} {order}, skew {skew}");
                let splines = join(Some(skew));
                assert!(
                    matches!(splines.polygons, Ok(1)),
                    "{what}: {:?}",
                    splines.polygons
                );
                for (on_circles, on_splines) in circles.clones.iter().zip(&splines.clones) {
                    let (want, got) = (shape(on_circles), shape(on_splines));
                    assert!(want.iter().all(|&(spline, _)| !spline), "{what}");
                    let ends = |s: &Shape| {
                        let mut ends: Vec<_> = s.iter().map(|&(_, ends)| ends).collect();
                        ends.sort_unstable();
                        ends
                    };
                    assert_eq!(ends(&got), ends(&want), "{what}: the edges' ends");
                    // Each arc and the chord that copies it.
                    let splines = got.iter().filter(|&&(spline, _)| spline).count();
                    assert_eq!(splines, 2 * arcs, "{what}: the chords copy the splines");
                }
            }
        }
    }
}

/// **The halves of a drum cut by a tilted plane unite to its volume**, in
/// either order, and a quarter drum's to the quarter drum: the germs run
/// along the cut's rim, whose curved edges are arcs of one ellipse on both
/// halves. The drum's own walls stay parted along the ellipse, being one
/// cylinder all the way round, which no merge closes.
#[test]
fn two_halves_unite_along_the_ellipse_they_share() {
    let tol = Tol::witness();
    let q = (core::f64::consts::PI / 8.0).tan();
    let tilt =
        Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), 0.3);
    let above = brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (1.0, 9.0), tol);
    let tilt = geom_core::test_support::rigid(&tilt, tol);
    let above = topo::transform_rigid(&above, &tilt).unwrap();
    let above = finished("the half space", above, tol);
    let built = |r: Result<BooleanResult<f64>, _>| match r {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the operation builds: {other:?}"),
    };
    let volume = |body: &topo::AtRestBody<f64>| {
        let resolution = topo::test_support::pinned_resolution(tol);
        topo::mass_properties(body, tol, resolution)
            .unwrap()
            .enclosure
            .volume
    };
    let drum = [(1.0, 0.0, q), (0.0, 1.0, q), (-1.0, 0.0, q), (0.0, -1.0, q)];
    let quarter = [(1.0, 0.0, q), (0.0, 1.0, 0.0), (0.0, 0.0, 0.0)];
    for (name, corners, arcs, counts) in [
        ("drum", &drum[..], 4, (10, 20)),
        ("quarter", &quarter[..], 1, (5, 9)),
    ] {
        let corners = corners.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
        let whole = finished(name, prism_at(corners.collect(), 0.0, 2.0, tol), tol);
        let below = built(topo::subtract(&whole, &above, tol));
        let top = built(topo::intersect(&whole, &above, tol));
        for half in [&below, &top] {
            let on_ellipse = half
                .edges()
                .filter_map(|(_, e)| half.get_curve_geom(e.curve)?.certified())
                .filter(|c| matches!(c.carrier(), geom::Curve3::Ellipse(_)))
                .count();
            assert_eq!(on_ellipse, arcs, "{name}: a half's rim");
        }
        for (a, b) in [(&below, &top), (&top, &below)] {
            let united = built(topo::union(a, b, tol));
            let off = volume(&united) - volume(&whole);
            assert!(off.abs() < 1e-9, "{name}: {off:e}");
            let got = (united.faces().count(), united.edges().count());
            assert_eq!(got, counts, "{name}");
        }
    }
}
