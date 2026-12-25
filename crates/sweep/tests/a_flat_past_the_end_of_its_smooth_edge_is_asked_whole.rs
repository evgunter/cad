//! **A face beside a smooth edge is asked for its side over all of it, and
//! not as far as the edge runs.** A bar 1 wide and 100 long with one long
//! edge rounded, the round and the bar's side cut away past the first unit
//! of length. The flat top and the round meet smoothly along that unit, and
//! the top runs on 99 past its end.
//!
//! The plane through the edge's end rises over the top along x by 20ε, so
//! both faces leave the vertex under it, and leans along the edge.
//! Leaning by 0.5ε a unit it holds the edge to the band. One way it stands
//! over the top's far end, and the bar is whole on one side. The other way
//! that end stands 50ε over the plane: the top is not on its neighbours' side, and
//! the split refuses (`[topo.split-face]`, `crates/topo/README.md`).
//!
//! Red where a face beside the edge is asked at the edge alone, or goes to
//! its neighbours' side unasked.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::{BooleanResult, SectorReading, SplitPart, SplitReduceError};

const LONG: f64 = 100.0;
const ROUND: f64 = 0.01;

/// The bar's outline with its top on `y = 0`, the round on `−side · x`.
fn outline(side: f64) -> Vec<(Point2<f64>, f64)> {
    let quarter = (std::f64::consts::PI / 8.0).tan();
    let (low, x) = (-2.0, -side * ROUND);
    let points = [(side, low), (side, 0.0), (0.0, 0.0), (x, -ROUND), (x, low)];
    let mut out: Vec<_> = points.iter().map(|&(x, y)| Point2::new(x, y)).collect();
    if side < 0.0 {
        out.reverse();
    }
    // The round is the piece between the edge's corner and the one a round
    // away from it, whichever way the outline runs.
    let round = if side < 0.0 { 1 } else { 2 };
    out.into_iter()
        .enumerate()
        .map(|(i, p)| (p, if i == round { quarter } else { 0.0 }))
        .collect()
}

#[test]
fn a_flat_past_the_end_of_its_smooth_edge_is_asked_whole() {
    let tol = Tol::witness();
    for side in [1.0, -1.0] {
        let bar = sweep::test_support::prism_at(outline(side), 0.0, LONG, tol);
        let bar = sweep::test_support::finished("the bar", bar, tol);
        let (near, far) = if side > 0.0 { (-1.0, 0.0) } else { (0.0, 1.0) };
        let block = [(near, -3.0), (far, -3.0), (far, 1.0), (near, 1.0)];
        let block = block.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let block = sweep::test_support::prism_at(block, 1.0, LONG, tol);
        let block = sweep::test_support::finished("the block", block, tol);
        let BooleanResult::Body(notched) = topo::subtract(&bar, &block, tol).unwrap() else {
            panic!("the notched bar")
        };
        for s in [1.0, -1.0] {
            let cut = |lean: f64| {
                let normal = Vec3::new(-side * 20.0 * tol.eps(), 1.0, lean * tol.eps());
                let normal = (normal * s).normalize();
                let plane = topo::test_support::split_plane(Point3::origin(), normal, tol);
                topo::split(&notched.body, &plane, tol)
            };
            let label = format!("the round on {}x, normal {s}", -side);
            let whole = cut(-0.5).unwrap_or_else(|e| panic!("{label}: {e:?}"));
            assert!(
                matches!(
                    (whole.above, whole.below, s > 0.0),
                    (SplitPart::Empty, SplitPart::Body(_), true)
                        | (SplitPart::Body(_), SplitPart::Empty, false)
                ),
                "{label}: whole under the plane"
            );
            let got = cut(0.5);
            assert!(
                matches!(
                    got,
                    Err(topo::SplitError::Reduce(SplitReduceError::SliverSector {
                        reading: SectorReading::FaceAcrossFromNeighbours { .. },
                        ..
                    }))
                ),
                "{label}: {:.300}",
                format!("{got:?}")
            );
        }
    }
}
