//! **A finished body reads no face's cover short of the face's own
//! points**: the wedge reach's bound from above
//! (`topo::wedge_reach::EdgeReach`, `geom_brep::checked_above`) falls
//! short of its bound from below only where a door's face is not yet on
//! its own surface or boundary, so the at-rest gate over a finished body
//! counts none (`geom_brep::inverted_reaches`). A count here is a cover
//! that does not hold its face, a defect at that cover's source.

use geom_core::Tol;
use sweep::Revolution;
use sweep::test_support::{finished, lofted_cylinder, sphere_zone, spool};

#[test]
fn the_at_rest_gate_reads_no_cover_short_of_its_points() {
    let tol = Tol::witness();
    for (name, body) in [
        ("lofted cylinder", lofted_cylinder(2.0, tol)),
        ("sphere zone", sphere_zone(0.5, Revolution::Full, tol)),
        ("spool", spool(Revolution::Full, tol)),
    ] {
        let before = geom_brep::inverted_reaches();
        let _ = finished(name, body, tol);
        assert_eq!(
            geom_brep::inverted_reaches(),
            before,
            "{name}: the at-rest gate read a cover short of its face's points"
        );
    }
}
