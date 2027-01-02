//! **A torus cut in two by a plane unites again**, in both operand orders. The
//! two parts' walls are faces of the torus's one record that meet along the
//! section, a fitted spline or, through the hole, two exact ovals (`Spiric`).
//! Each part holds its own copy of that edge, and the union reads the two as
//! one edge: in the search, at the corners, and where it describes the edge
//! between the walls (`topo`'s `describe_edges`). So it does for a pipe's bend.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{arc_polygon, brick, revolved_about_y};
use topo::test_support::{finished, volume_at};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The width a volume is asked at, in metres of mean displacement of its
/// boundary.
const WIDTH: f64 = 1e-4;

fn built(what: &str, got: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    }
}

/// The torus of radii 2 and 1 about `y`, cut by the plane `x = c`: through its
/// hole, outside it, on its spine and between.
#[test]
fn a_torus_cut_in_two_unites_again() {
    let tol = Tol::witness();
    let (big, small) = (2.0, 1.0);
    let whole = 2.0 * PI * PI * big * small * small;
    let ring = arc_polygon(2, small, Point2::new(big, 0.0));
    let torus = finished(
        "the torus",
        revolved_about_y(ring, Revolution::Full, tol),
        tol,
    );
    // Vertices, edges and faces: the torus's two walls, each cut in three
    // outside the hole, with one closed handle, and through it each in two.
    let (outside, through) = ([6, 12, 6], [4, 8, 4]);
    for (x, want) in [
        (0.5, through),
        (1.2, outside),
        (1.5, outside),
        (1.7, outside),
        (2.0, outside),
        (2.3, outside),
        (2.6, outside),
    ] {
        let block = finished(
            "the block",
            brick::<f64>((x, 5.0), (-3.0, 3.0), (-5.0, 5.0), tol),
            tol,
        );
        let low = built("torus less block", topo::subtract(&torus, &block, tol));
        let high = built("torus in block", topo::intersect(&torus, &block, tol));
        for (order, a, b) in [("low first", &low, &high), ("high first", &high, &low)] {
            let what = format!("cut at {x}, {order}");
            let got = built(&what, topo::union(a, b, tol));
            let read = volume_at(&what, &got, tol, WIDTH);
            let off = (read.volume - whole).abs();
            let cells = [
                got.vertices().count(),
                got.edges().count(),
                got.faces().count(),
            ];
            assert_eq!(cells, want, "{what}: vertices, edges, faces");
            assert!(
                off <= read.volume_pad,
                "{what}: {off:e} off, pad {:e}",
                read.volume_pad
            );
        }
    }
}

/// **A pipe cut through its bend unites again**: a rod of radius ¼ along a
/// line of 1 and round a ring of radius 1 through 1 rad, cut flat past the
/// joint and off the bend's axis, so the cut leaves an oval of the torus.
#[test]
fn a_pipe_cut_through_its_bend_unites_again() {
    let tol = Tol::witness();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(1.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let section = profile::Profile::new(
        profile::SketchPlane::xy(),
        vec![bulge_loop(arc_polygon(2, 0.25, Point2::new(0.0, 0.0)))],
    );
    let legs = [
        sweep::PathLeg::Line { length: 1.0 },
        sweep::PathLeg::Turn { axis, angle: 1.0 },
    ];
    let pipe = sweep::path_sweep(&section.validate(tol).unwrap(), &legs, tol).unwrap();
    let pipe = finished("the pipe", pipe.body.into_body(), tol);
    // The section's area along the path's length.
    let whole = PI * 0.25 * 0.25 * 2.0;
    let wide = (-3.0, 3.0);
    let block = finished("the block", brick::<f64>(wide, wide, (1.2, 3.0), tol), tol);
    let low = built("pipe less block", topo::subtract(&pipe, &block, tol));
    let high = built("pipe in block", topo::intersect(&pipe, &block, tol));
    for (what, a, b) in [("low first", &low, &high), ("high first", &high, &low)] {
        let got = built(what, topo::union(a, b, tol));
        let read = volume_at(what, &got, tol, WIDTH);
        let off = (read.volume - whole).abs();
        assert!(
            off <= read.volume_pad,
            "{what}: {off:e} off, pad {:e}",
            read.volume_pad
        );
    }
}
