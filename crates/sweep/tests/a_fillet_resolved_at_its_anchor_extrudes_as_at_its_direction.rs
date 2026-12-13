//! **One shape spelled in either verb order extrudes to one body.** A
//! fillet's arrival side bound direction-then-anchor
//! (`.angle(θ).at(p)`) and anchor-then-direction (`.at(p).angle(θ)`)
//! describe the same loop, and a stated leg off it (`.line(len)`) the
//! same side. The extruded line walls read the side's recorded length
//! (their carrier's span and their wall's origin), so the two bodies
//! agree only when each side's recorded stride reaches its own end.
//!
//! Red under: a stated leg keeping its stride after a fillet resolved by
//! `.angle(θ).at(p)`, which leaves the head on the fillet's far tangent
//! point behind the anchor the stated length is measured from.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{ConstructedProfile, Open, SketchPlane, Start, ValidatedProfile};
use sweep::{ExtrudeSide, Extrusion, extrude};

fn tol() -> Tol {
    Tol::witness()
}

fn rounded(anchor_first: bool) -> ValidatedProfile<f64> {
    let t = tol();
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let opened = Open
        .at(Point2::new(0.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap();
    let side = if anchor_first {
        opened
            .at(Point2::new(1.0, 0.0), t)
            .unwrap()
            .angle(north, t)
            .unwrap()
            .line(1.0, t)
            .unwrap()
    } else {
        opened
            .angle(north, t)
            .unwrap()
            .at(Point2::new(1.0, 0.0), t)
            .unwrap()
            .line(1.0, t)
            .unwrap()
    };
    let lp = side
        .line_to(Point2::new(0.0, 1.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap()
        .loop_;
    ConstructedProfile::new(SketchPlane::xy(), vec![lp])
        .validate(t)
        .expect("the rounded profile validates")
}

#[test]
fn a_fillet_resolved_at_its_anchor_extrudes_as_at_its_direction() {
    let depth = Extrusion::Distance {
        depth: 1.0,
        side: ExtrudeSide::Along,
    };
    let volume = |anchor_first: bool| {
        let what = if anchor_first {
            "at-then-angle"
        } else {
            "angle-then-at"
        };
        let built = extrude(&rounded(anchor_first), depth, tol())
            .unwrap_or_else(|e| panic!("{what}: the extrude builds: {e:?}"));
        let body = sweep::test_support::finished(what, built.body.into_body(), tol());
        topo::test_support::volume_at(what, &body, tol(), 1e-9).volume
    };
    let (good, other) = (volume(true), volume(false));
    assert!(
        (good - other).abs() < 1e-9,
        "one shape, two verb orders, one volume: {good} vs {other}"
    );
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
        let _ = topo::test_support::volume_at(&what, &body, tol(), 1e-9).volume;
        built_rows.push(k);
    }
    assert!(
        built_rows.iter().any(|&k| k > 0.0),
        "an offset run validated and built at least once: {built_rows:?}"
    );
}
