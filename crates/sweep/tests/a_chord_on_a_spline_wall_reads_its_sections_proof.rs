//! **A chord on a spline wall is a stretch of its section's own curve and
//! reads that curve's proof** (`geom_brep::locus_certificate`), as a chord
//! on two analytic faces does
//! (`a_ball_and_rod_boolean_reads_what_its_doors_keep.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use geom_brep::Certified;
use geom_brep::locus_certificate::counts;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{
    ball_poled_z, cylinder_of_arcs_at, finished, loft_prism, lofted_cylinder,
};

/// **A lofted cylinder less a ball proves no edge again**: four spline
/// walls cut by one sphere off their axis, every locus certificate asked
/// for is read, and none derived. Counted on this thread around the one
/// operation, the reads held at least at the count measured. Red where the join drops the
/// component's certificate, where a chord stores its component's net cut
/// to its span, and where a door drops the parent edge's.
#[test]
fn a_lofted_cylinder_less_a_ball_proves_no_edge_again() {
    let tol = Tol::witness();
    let wall = finished("the wall", lofted_cylinder(2.0, tol), tol);
    let ball = ball_poled_z(1.5, Vec3::new(0.11, 0.06, 2.0), tol);
    let ball = finished("the ball", ball, tol);
    let (r0, d0) = counts::of(Certified::Locus);
    let made = topo::boolean::subtract(&wall, &ball, tol).expect("the difference");
    let (r1, d1) = counts::of(Certified::Locus);
    assert!(made.body().is_some(), "the difference is one body");
    let (reads, derived) = (r1 - r0, d1 - d0);
    assert!(
        reads >= 45 && derived == 0,
        "locus (reads, derivations): {reads}, {derived}"
    );
}

/// **Two chords of one section on a spline wall become one edge again**
/// where the vertex between them goes: a rod of two half walls lies across
/// a loft's wall, its section with the wall crosses the seam between the
/// halves, and the common part's edges there run from end to end. The four
/// faces are the two half walls, one flat cap and the spline wall, meeting at
/// the four points a tetrahedron's four faces do, so the edges are six.
/// Red where a chord stores a net of its own, which joins to no other.
#[test]
fn two_chords_of_one_section_on_a_spline_wall_join_into_one_edge() {
    let tol = Tol::witness();
    let prism = finished("the loft", loft_prism(tol), tol);
    let rod = cylinder_of_arcs_at(2, 0.3, Point2::new(0.0, 0.0), -0.6, 1.2, tol);
    let laid = Affine3::translation(Vec3::new(0.1, -1.0, 0.1))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 1.3);
    let laid = geom_core::test_support::rigid(&laid, tol);
    let rod = finished("the rod", topo::transform_rigid(&rod, &laid).unwrap(), tol);
    let made = topo::boolean::intersect(&prism, &rod, tol).expect("the common part");
    let body = &made.body().expect("one body").body;
    assert_eq!((body.faces().count(), body.edges().count()), (4, 6));
}

/// Three circles of radii 1, 1.3 and 0.9 lofted through at degree 2, each
/// two arcs.
fn vase(tol: Tol) -> <f64 as topo::AtRestPolicy>::Finished {
    let sections: Vec<_> = [1.0, 1.3, 0.9]
        .iter()
        .map(|&r| {
            let ends = [(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
            vec![profile::test_support::bulge_loop(ends.to_vec())]
        })
        .collect();
    let places = sweep::test_support::stacked_at(&[0.0, 1.0, 2.0]);
    let loft = sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, 2, tol);
    finished("the vase", loft.expect("it lofts").body.into_body(), tol)
}

/// **A lofted wall less a box proves no edge on its spline walls again**: a
/// box across the rim, level and tilted, whose flat faces cut the walls. A
/// search reads each plane from the foot nearest the wall, a rounding off it,
/// and its proof names the plane as the box states it; the difference turns
/// the box's faces, and the proof covers a plane run back. What is proved at
/// a door is between two flat faces, the box's own and the rim's, and is held
/// at the count measured. Red where a proof keeps the plane from the origin
/// it was read at (24 and 32), where it names the stated one only from an
/// origin exactly on it (12 and 24), and where a plane run back is another
/// plane.
#[test]
fn a_lofted_wall_less_a_box_proves_no_edge_on_its_walls_again() {
    let tol = Tol::witness();
    let wall = vase(tol);
    for (turn, reads, flat) in [(0.0, 56, 8), (0.13, 48, 16)] {
        let tool = sweep::test_support::brick::<f64>((0.5, 3.0), (-0.21, 0.17), (1.6, 2.5), tol);
        let tool = finished("the box", tool, tol);
        let laid = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn);
        let laid = geom_core::test_support::rigid(&laid, tol);
        let tool = topo::transform_rigid(&tool, &laid).unwrap();
        let tool = finished("the box, laid", tool, tol);
        let (r0, d0) = counts::of(Certified::Locus);
        let made = topo::boolean::subtract(&wall, &tool, tol).expect("the difference");
        let (r1, d1) = counts::of(Certified::Locus);
        assert!(made.body().is_some(), "the difference is one body");
        let (read, derived) = (r1 - r0, d1 - d0);
        assert!(
            read >= reads && derived <= flat,
            "turned {turn}: locus (reads, derivations): {read}, {derived}"
        );
    }
}
