//! **A revolved ring torus holds the ring its wall decided**
//! (`[sizes]`): the revolve's wall classifier mints the torus's
//! [`geom::RingTorus`] on the run's band, where an arc clear of the axis
//! is read as a torus wall, the tube under the convention's row and then
//! the ring under its own, and the face's surface holds exactly that
//! ring. No reader downstream decides it again.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec2};

/// The full circle of radius `r` about `(big_r, 0)` in the sketch's `xy`
/// plane, revolved about its `y`-axis.
fn ring_profile(big_r: f64, r: f64, tol: Tol) -> profile::ValidatedProfile<f64> {
    profile::Profile::new(
        profile::SketchPlane::<f64>::xy(),
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(big_r - r, 0.0), 1.0),
            (Point2::new(big_r + r, 0.0), 1.0),
        ])],
    )
    .validate(tol)
    .unwrap()
}

/// Mutant: the ring decided before the tube (the order moves). A mutant
/// moving the wall's band is equivalent at every reachable profile: the
/// classifier has decided the arc's radius and its reach `R − r` on the
/// run's band before the mint, so the mint's refusal is a kernel
/// invariant (`swept::ARC_RING_PAST_THE_BAND`), not an input's.
#[test]
fn a_revolved_torus_holds_the_ring_its_wall_decided() {
    let tol = Tol::witness();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let vp = ring_profile(2.0, 0.5, tol);
    let bracket = geom_core::k_stats::Bracket::open();
    let built = sweep::revolve(&vp, axis, sweep::Revolution::Full, tol).unwrap();
    let verdicts = bracket.finish().verdicts;
    let rows: Vec<geom_core::Predicate> = verdicts
        .iter()
        .map(|v| v.predicate)
        .filter(|&p| {
            p == geom::RadiusMint::TorusTube.erased() || p == geom::RingConvention::Ring.erased()
        })
        .collect();
    assert!(
        !rows.is_empty()
            && rows.chunks(2).all(|w| w
                == [
                    geom::RadiusMint::TorusTube.erased(),
                    geom::RingConvention::Ring.erased()
                ]),
        "each wall decides its tube, then its ring: {rows:?}"
    );
    let body = built.body;
    let mut walls = 0;
    for (fk, _) in body.faces() {
        if let Ok(geom::Surface::Torus { ring, .. }) = body.face_surface(fk) {
            assert_eq!(ring.major_radius().to_bits(), 2.0_f64.to_bits());
            assert_eq!(ring.minor_radius().to_bits(), 0.5_f64.to_bits());
            walls += 1;
        }
    }
    assert!(walls > 0, "the revolve builds a torus wall");
}
