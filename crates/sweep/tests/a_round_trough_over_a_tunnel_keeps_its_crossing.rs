//! **Where an edge of one solid crosses an edge of another at a curved wall,
//! the crossing that the two edges read stands.**
//!
//! A block has a round trough along z, and a tunnel through it whose ridge
//! touches the trough's bottom from below at the origin: one solid, that touches
//! itself there. A wedge in the trough and a bar in the tunnel share nothing
//! with the block. Both are refused, because no reading puts a round wall beside
//! flat ones between two solids, and a touch left unread for a curved wall would
//! be held on its record, with an overlap as well. Red, as passed, where the
//! crossing gives way to that.
//!
//! *Not yet*
//! (`work/censusread/a-round-wall-over-a-ridge-leaves-a-sound-pair-a-crossing.md`):
//! the two are sound.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::test_support::{prism_on, sketch_at, sketch_from_axes};
use topo::{AtRestBody, Body, BooleanResult, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

fn finished(body: Body<f64>) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol()).unwrap()
}

/// Over an (x, y) outline, from `-half` to `half` in z; each corner has the
/// bulge of the side after it.
fn up(outline: &[(f64, f64, f64)], half: f64) -> AtRestBody<f64> {
    let outline = (outline.iter())
        .map(|&(x, y, b)| (Point2::new(x, y), b))
        .collect();
    finished(prism_on(sketch_at(-half), outline, 2.0 * half, tol()))
}

/// Over a (y, z) triangle with its tip at the origin, from -4 to 4 in x.
fn through(deep: f64, half: f64) -> AtRestBody<f64> {
    let from = Point3::new(-4.0, 0.0, 0.0);
    let plane = sketch_from_axes(from, Vec3::unit_y(), Vec3::unit_z(), tol());
    let outline = [(0.0, 0.0), (-deep, half), (-deep, -half)];
    let outline = outline.map(|(y, z)| (Point2::new(y, z), 0.0)).to_vec();
    finished(prism_on(plane, outline, 8.0, tol()))
}

#[test]
fn a_round_trough_over_a_tunnel_keeps_its_crossing() {
    let trough = [
        (-2.0, -3.0, 0.0),
        (2.0, -3.0, 0.0),
        (2.0, 1.0, 0.0),
        (1.0, 1.0, -1.0),
        (-1.0, 1.0, 0.0),
        (-2.0, 1.0, 0.0),
    ];
    let block = match topo::subtract(&up(&trough, 2.0), &through(1.0, 0.5), tol()) {
        Ok(BooleanResult::Body(cut)) => cut.body,
        other => panic!("a body: {other:?}"),
    };
    let wedge = up(&[(0.0, 0.0, 0.0), (0.2, 0.8, 0.0), (-0.2, 0.8, 0.0)], 1.0);
    for (what, tool) in [("wedge", &wedge), ("bar", &through(0.8, 0.2))] {
        for pair in [[&block, tool], [tool, &block]] {
            let mut both = topo::Assembled::<f64>::new();
            for body in pair {
                both.graft_finished(body, None, tol()).unwrap();
            }
            let found = topo::finish_assembled(both, tol()).unwrap().findings;
            assert!(
                (found.iter()).any(|e| matches!(e, ValidationError::TouchInterference { .. })),
                "{what}: {found:?}"
            );
        }
    }
}
