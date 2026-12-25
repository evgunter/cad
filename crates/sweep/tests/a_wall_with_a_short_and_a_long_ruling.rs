//! **A lean along a ruling is read on that ruling, and not on another of
//! the same wall.** A thin tube whose end is cut slanted: its bore's ruling
//! through the cut's vertex is 0.01 long and the opposite one 0.41. Leant
//! along the axis by 0.29·ε over the short ruling, the tangent plane stands
//! 12·ε off the opposite one, and within ε of the short one all along it:
//! the half that keeps it has its section face through its wedge
//! (`[topo.split-face]`, `crates/topo/README.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use topo::ValidationError;

#[test]
fn a_lean_shown_by_the_opposite_ruling_leaves_no_wall_on_the_plane() {
    const SHORT: f64 = 0.01;
    const SLOPE: f64 = 2.0;
    let (r, outer) = (0.1, 0.102);
    let tol = Tol::witness();
    if tol.eps() < 1e-9 {
        test_utils::vacuity::stood_down("the slanted tube", "the join refuses the section");
        return;
    }
    let ring = [(r, 0.0), (outer, 0.0), (outer, 1.0), (r, 1.0)];
    let ring = ring.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let tube = sweep::test_support::revolved_about_y(ring, sweep::Revolution::Full, tol);
    let tube = sweep::test_support::finished("the tube", tube, tol);
    let slant = topo::test_support::split_plane(
        Point3::new(r, SHORT, 0.0),
        Vec3::new(SLOPE, 1.0, 0.0).normalize(),
        tol,
    );
    let tube = topo::split(&tube, &slant, tol).expect("the slanted end");
    let tube = tube.below.body().expect("the end by the origin");
    for s in [1.0, -1.0] {
        for c in [12.0, 20.0] {
            let lean = c * tol.eps() / (SHORT + 2.0 * r * SLOPE);
            let normal = Vec3::new(s, -s * lean, 0.0).normalize();
            let plane = topo::test_support::split_plane(Point3::new(r, 0.0, 0.0), normal, tol);
            let Ok(cut) = topo::split(tube, &plane, tol) else {
                continue;
            };
            for half in [&cut.above, &cut.below].map(|half| half.body().expect("two halves")) {
                let read = topo::validate_pseudomanifold(half, half.records(), tol);
                let through = read.err().into_iter().flatten().find(|finding| {
                    matches!(finding, ValidationError::FaceThroughEdgeWedge { .. })
                });
                assert!(through.is_none(), "leant {c}·ε, normal {s}: {through:?}");
            }
        }
    }
}
