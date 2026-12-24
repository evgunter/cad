//! **FILLET-H6 review probes (lane r2)** — the cap-rim `Smooth` arm's
//! reachability, read as an inequality rather than as prose.
//!
//! The direction gates admit an in-plane component of at most ε
//! against a normal component of at least `K·ε`, so an admitted
//! extrusion vector `w` parts from the sketch normal `n` by at most
//! `1/K`. One consequence is quantitative, and the unit's own suite
//! does not assert it: the wedge is NOT definite wherever the lever arm
//! is, at any K. The arm gate asks `arm ≥ K·ε` and the wedge gate asks
//! `sin θ · arm ≥ K·ε`, so any `sin θ < 1` at the smallest admitted arm
//! lands in-band — a typed `SliverRim`, the third outcome between the
//! upgrade and the conventional description.
//!
//! The row is stated symbolically in `K` and ε so it reads the
//! run's tolerance rather than a fixture's metres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_brep::{DihedralClass, classify_dihedral};
use geom_core::tolerance::{DEFAULT_K, K_FLOOR};
use geom_core::{Band, Point3, Tol, Vec3};

/// The cap surface an extrusion mints: a plane of normal `n`.
///
/// The in-plane reference is the kernel's own
/// ([`Vec3::orthonormal_basis`], the door for an axis and a reference
/// pair off it), not a world-axis cone chosen here: `n` is unit, which
/// is that door's precondition.
fn cap_plane(n: Vec3<f64>) -> Surface<f64> {
    let (u, _) = n.orthonormal_basis();
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), n, u),
    }
}

/// The wall surface an extrusion mints for a line leg: the plane
/// through the leg's chord direction and the extrusion vector `w`
/// (`extrude::side_surface`'s Newell plane over the quad, whose two
/// rulings are `w`).
fn wall_plane(chord: Vec3<f64>, w: Vec3<f64>) -> Surface<f64> {
    let m = chord.cross(w).normalize();
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), m, chord.normalize()),
    }
}

/// The worst extrusion vector the two direction gates admit at
/// ambiguity multiplier `k`: in-plane component exactly ε (the
/// coincidence threshold `sweep::ExtrusionRead::Obliquity` still calls Zero)
/// against a normal component of exactly `k·ε` (the escalation
/// threshold `sweep::ExtrusionRead::NormalComponent` still calls definite).
fn worst_admitted_w(eps: f64, k: f64) -> Vec3<f64> {
    Vec3::new(eps, 0.0, k * eps)
}

/// `classify_dihedral`'s class at a cap rim built from the worst
/// admitted extrusion vector, on a line leg of chord length `arm`,
/// under a band of ratio `k`.
fn worst_rim_verdict(eps: f64, k: f64, arm: f64) -> Result<DihedralClass, String> {
    let band = Band::new(eps, k * eps).unwrap();
    let w = worst_admitted_w(eps, k);
    // The leg runs perpendicular to the tilt, which is what maximizes
    // the wall's tilt away from the cap.
    let cap = cap_plane(Vec3::new(0.0, 0.0, 1.0));
    let wall = wall_plane(Vec3::new(0.0, 1.0, 0.0), w);
    let arm = geom_core::test_support::fixture_lever(arm);
    classify_dihedral(
        &cap,
        &wall,
        Point3::new(0.0, 0.0, 0.0),
        geom_brep::ReachBounds::exact(arm),
        band,
    )
    .map(|d| d.class())
    .map_err(|e| format!("{e:?}"))
}

/// **The wedge is not definite wherever the arm is, at any K.** With
/// the arm at its smallest admitted value `K·ε`, the wedge margin is
/// `sin θ · K·ε`, which clears the escalation threshold `K·ε` only for
/// `sin θ ≥ 1`. Any admitted obliquity at all therefore escalates —
/// typed (`SliverRim`), which is a third rim outcome beside the
/// transverse upgrade and the conventional description.
#[test]
fn the_smallest_admitted_arm_escalates_under_any_admitted_obliquity() {
    let eps = Tol::witness().eps();
    for k in [K_FLOOR.next_up(), DEFAULT_K] {
        let v = worst_rim_verdict(eps, k, k * eps);
        // It is the WEDGE that escalates, not the arm: the arm gate is
        // satisfied exactly.
        assert!(
            matches!(&v, Err(e) if e.contains(geom_brep::WedgeRead::Wedge.key())),
            "K = {k}: the wedge escalates at the smallest admitted arm, got {v:?}",
        );
    }
    // With the arm four decades above the gate the wedge clears it.
    assert_eq!(
        worst_rim_verdict(eps, DEFAULT_K, 1e4 * eps),
        Ok(DihedralClass::Transverse),
    );
}
