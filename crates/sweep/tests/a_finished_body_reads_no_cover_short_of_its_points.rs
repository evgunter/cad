//! **A finished body bounds every edge's reach from above**: each face's
//! cover holds the face's stored vertices (`topo::wedge_reach::WedgeReach`
//! asks it once per face), so no face is read as uncovered at rest and
//! every certified edge's reach has a bound from above. A face whose
//! cover misses one of its vertices would read none here: on a plane
//! face that is the cover's own bug and panics, on a curved face a vertex
//! off its surface, which the finish's check 2 refuses first.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Tol};
use sweep::Revolution;
use sweep::test_support::{finished, lofted_cylinder, sphere_zone, spool};

#[test]
fn the_at_rest_gate_reads_no_cover_short_of_its_points() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness tolerance is a band");
    for (name, body) in [
        ("lofted cylinder", lofted_cylinder(2.0, tol)),
        ("sphere zone", sphere_zone(0.5, Revolution::Full, tol)),
        ("spool", spool(Revolution::Full, tol)),
    ] {
        let body = finished(name, body, tol);
        let mut read = 0;
        for (edge, _) in body.edges() {
            let Some(reach) = topo::edge_wedge_reach(&body, edge, band) else {
                continue;
            };
            read += 1;
            assert!(
                reach.bounds().above_for_tests(band).is_some(),
                "{name}: {edge:?}'s reach has no bound from above at rest"
            );
        }
        assert!(read > 0, "{name}: the body has certified edges");
    }
}
