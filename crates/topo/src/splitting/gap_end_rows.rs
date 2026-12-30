//! **An edge's end in the band's gap of the split plane is refused as its
//! vertex's** ([`crate::SplitReduceError::SliverVertex`]).

use crate::gap_end_fixtures::{
    GAP, Seat, assert_the_ends_own, band, ends_at, flattened_cube, stood_off,
};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Point3, Tol, Vec3};

/// **The split refuses the same end as its vertex's question**
/// ([`crate::SplitReduceError::SliverVertex`]): the flattened cube with one
/// corner's edges past the split plane and its vertex on it, each corner in
/// turn. Red where the refusal is a crossing's,
/// or names the edge's other vertex.
#[test]
fn a_gap_end_off_the_split_plane_is_its_vertexs() {
    let seat = Seat {
        at: Point3::new(1.0, 1.0, 1.0),
        tangents: [Vec3::unit_x(), Vec3::unit_y()],
        normal: Vec3::unit_z(),
    };
    let gap = GAP * band().zero();
    let past = seat.point(0.0, 0.0, 2.0 * gap);
    let plane = crate::test_support_fixtures::split_plane(past, seat.normal, Tol::witness());
    let mut read = Vec::new();
    for corner in 0..8 {
        let (mut a, v) = flattened_cube(corner, seat);
        // From its stand off the edges' ends on the far side to one on the
        // plane's.
        for _ in 0..2 {
            stood_off(&mut a, seat.point(0.0, 0.0, gap), seat.normal);
        }
        read.push(ends_at(&a, v)[0]);
        let a = crate::finish(crate::Built::of(a), Tol::witness())
            .expect("a vertex within the band is valid");
        let err = crate::split(&a, &plane, Tol::witness()).expect_err("an end in the gap refuses");
        let crate::SplitError::Reduce(err @ crate::SplitReduceError::SliverVertex { vertex, diag }) =
            &err
        else {
            panic!("corner {corner}: the vertex's refusal: {err:?}");
        };
        assert_eq!(*vertex, v, "corner {corner}");
        assert_the_ends_own(&format!("corner {corner}"), diag);
        assert_eq!(
            err.render(geom_brep::recourse::Reading::Build),
            format!(
                "whether a vertex lies on the split plane is undecided: {}. Recourse: {}",
                diag.payload(),
                geom_core::SPLIT_PLANE_RECOURSE
            ),
            "corner {corner}"
        );
    }
    for end in [SpanEnd::Start, SpanEnd::Stop] {
        assert!(
            read.contains(&end),
            "a corner read at its {end:?}: {read:?}"
        );
    }
}
