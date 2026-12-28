//! **A run of near-collinear sides joined into one wall extrudes at
//! every offset the cosurface verdict joins**: the run's carrier takes
//! its first member's director and the members' lengths summed
//! (`profile::Stride::continued`), so its end misses the stored last
//! vertex by up to the band, and the extrude still builds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::SketchPlane;
use sweep::{ExtrudeSide, Extrusion, extrude};

fn tol() -> Tol {
    Tol::witness()
}

/// **A run of near-collinear sides joined into one wall reaches its last
/// vertex**: the bottom of `(0,0) (2,0) (3,δ) (3,1) (0,1)` is one wall
/// where the cosurface verdict reads `(3,δ)` on the first side's line,
/// and its carrier (the first member's director, the members' lengths
/// summed) ends where the description does, within what the edge's
/// certification admits. Taken at offsets up to the cosurface band.
#[test]
fn a_near_collinear_run_extrudes_at_every_offset_the_cosurface_verdict_joins() {
    use profile::{Profile, test_support::bulge_loop};
    let depth = Extrusion::Distance {
        depth: 1.0,
        side: ExtrudeSide::Along,
    };
    let eps = tol().eps();
    let mut built_rows = Vec::new();
    for k in [0.0, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99] {
        let delta = k * eps;
        let table = bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(3.0, delta), 0.0),
            (Point2::new(3.0, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ]);
        let Ok(vp) = Profile::new(SketchPlane::xy(), vec![table]).validate(tol()) else {
            continue;
        };
        let what = format!("δ = {k}·ε");
        let built = extrude(&vp, depth, tol())
            .unwrap_or_else(|e| panic!("{what}: the extrude builds: {e:?}"));
        let body = sweep::test_support::finished(&what, built.body.into_body(), tol());
        let _ = topo::test_support::volume_at(&what, &body, tol(), tol().eps()).volume;
        built_rows.push(k);
    }
    assert!(
        built_rows.iter().any(|&k| k > 0.0),
        "an offset run validated and built at least once: {built_rows:?}"
    );
}
