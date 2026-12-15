//! **A circle grazing a torus is answered nowhere within the zero band,
//! and truly in its gap.** Circles grazing a torus, at any tilt, judged
//! against the exact oracle
//! ([`crate::curve_face::conic_oracle::exact`]) at
//! `ε = 1e-6, 1e-9, 1e-12` and the zero band rather than `Kε`: none
//! within it is answered, and every answer in the gap is true.

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/circle_torus.rs",
    "crates/geom-brep/src/curve_face/circle_roots.rs",
    "crates/geom-brep/src/half_angle.rs",
    "crates/geom-brep/src/quartic.rs",
    "crates/geom-core/src/bisect.rs",
    "crates/geom-brep/src/curve_face/conic_oracle.rs",
    "crates/geom-brep/src/curve_face/conic_oracle/",
    "crates/geom-brep/src/implicit.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/running.rs",
    "crates/geom-core/src/real.rs",
];

use core::f64::consts::{PI, TAU};

use super::*;
use crate::curve_face::conic_oracle::{exact, graze};
use geom_core::{Point3, Vec3};
use test_utils::fuzz;

const EPS_ROWS: [f64; 3] = [1e-6, 1e-9, 1e-12];

/// **A circle grazing a torus is answered nowhere within the zero band,
/// and truly in its gap** Each pose crosses, grazes or
/// clears a torus `R = 1` of tube `0.05 ≤ r < 1` at a point anywhere on
/// the tube by a depth drawn inside the zero band, inside its gap, or
/// zero, at any tilt. The torus door reads its clear margin through the
/// torus's ceiling on `|F|/|res|`, so no piece reads clear short of the
/// band; an answer it gives must be true, and none within `ε` (an
/// extreme in the zero band on the arc) may be given. Each is read on a drawn arc and judged on that arc alone
/// (`conic_oracle::arc_truth`): an arc whose own extremes are clear of
/// the band is answered whatever the rest of the turn holds.
#[test]
fn a_circle_grazing_a_torus_is_answered_truly_or_not_at_all() {
    let mut rng = fuzz::start("conic_quadric_in_band_torus_sweep");
    let n = fuzz::scaled(100);
    let mut wrong = Vec::new();
    for eps in EPS_ROWS {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for i in 0..3 * n {
            let small = rng.range(0.05, 1.0);
            let torus = geom::Surface::Torus {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(1.0, small, geom_core::Tol::witness()),
            };
            let (phi, psi) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
            let radial = Vec3::new(phi.cos(), phi.sin(), 0.0);
            let z = Vec3::new(0.0, 0.0, 1.0);
            let on =
                Point3::origin() + radial * (1.0 + small * psi.cos()) + z * (small * psi.sin());
            let normal = radial * psi.cos() + z * psi.sin();
            let (along_phi, along_psi) = (
                Vec3::new(-phi.sin(), phi.cos(), 0.0),
                z * psi.cos() - radial * psi.sin(),
            );
            let g = rng.range(0.0, TAU);
            let tangent = (along_phi * g.cos() + along_psi * g.sin()).normalize();
            let rho = rng.log_uniform(0.01, 100.0);
            let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
            let depth = match i % 3 {
                0 => side * rng.range(0.0, eps),
                1 => side * rng.range(eps, 10.0 * eps),
                _ => 0.0,
            };
            let c = graze(on, normal, tangent, (rho, depth, rng.range(0.0, TAU)));
            let (m, h) = (rng.range(-PI, PI), rng.range(0.01, PI));
            let truth = exact::truth(&c, &torus);
            if truth.residual_depth >= 10.0 * eps {
                continue;
            }
            let arc = (m - h, m + h);
            let on_arc = crate::curve_face::conic_oracle::arc_truth(
                |t| crate::implicit_residual(&torus, c.eval(t)),
                arc,
                &truth.roots,
                10.0 * eps,
            );
            // The door's test reader, and beside it the production reading
            // (`cross`), each judged the same way.
            let production =
                Ok(crate::curve_face::conic_oracle::cross_reading(&c, arc, &torus, band).as_door());
            for got in [
                circle_torus_roots(&c, arc.0, arc.1, &torus, band),
                production,
            ] {
                let found = match &got {
                    Ok(Err(_)) | Err(_) => continue,
                    Ok(Ok(CircleRoots::Miss | CircleRoots::On(_))) => &[][..],
                    Ok(Ok(CircleRoots::Certified(found))) => found.roots(),
                };
                let lies = matches!(got, Ok(Ok(CircleRoots::On(_))));
                let Some(holds) =
                    crate::curve_face::conic_oracle::holds_on_arc(found, &on_arc, arc, eps)
                else {
                    continue;
                };
                if lies || !holds {
                    wrong.push(format!(
                        "ε {eps:e}, depth {depth:e} (true {:.3e}, {} true roots, on the arc \
                     {arc:?} {on_arc:?}): {got:?}\n  {c:?} torus R 1 r {small}",
                        truth.depth,
                        truth.roots.len()
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} grazes answered wrongly or within the zero band ({}):\n{}",
        wrong.len(),
        fuzz::replay(),
        wrong.join("\n")
    );
}

/// **A circle of radius `1e2` passing `15ε` clear of a torus is a
/// `Miss`**, at ε `1e-12`: a torus `R = 1`, `r = 0.25` about the origin,
/// the circle tangent to its tube at a point of latitude `0.3` along the
/// ring, `15ε` outside it, curving away. The exact oracle has no crossing
/// and its least `|d|` is past the band's escalation. The walk reads `F`
/// at the point ([`crate::conic_torus_jet`]); a jet whose coordinates are
/// charged a flat short chain at the circle's size reads every piece
/// beside the graze unclear and refuses `Unsettled::Tangency`. Red while
/// the position's first degrees carry that flat charge
/// (`work/conic/the-torus-jets-centre-held-bound-carries-the-heights-flat-charge.md`).
#[test]
fn a_hundred_metre_circle_fifteen_bands_clear_of_a_torus_is_a_miss() {
    let eps = 1e-12;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let (ring, tube) = (1.0, 0.25);
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let s = crate::curve_face::conic_oracle::torus(
        Point3::origin(),
        axis,
        ring,
        tube,
        geom_core::Tol::witness(),
    );
    let radial = Vec3::new(1.0, 0.0, 0.0);
    let phi: f64 = 0.3;
    let normal = (radial * phi.cos() + axis * phi.sin()).normalize();
    let on = Point3::origin() + radial * ring + normal * tube;
    let tangent = axis.cross(radial);
    let rho = 1e2;
    let e = graze(on, normal, tangent, (rho, 15.0 * eps, 0.1));
    let truth = exact::truth(&e, &s);
    let w = 4.0 * (ring + tube) / rho;
    assert!(
        truth
            .roots
            .iter()
            .all(|&t| !crate::curve_face::conic_oracle::on_arc((-w, w), t))
            && truth.residual_depth >= band.escalate(),
        "the pose: roots {:?}, depth {:e}",
        truth.roots,
        truth.residual_depth
    );
    let got = circle_torus_roots(&e, -w, w, &s, band);
    assert!(
        matches!(got, Ok(Ok(CircleRoots::Miss))),
        "a circle 15ε clear: {got:?}"
    );
}
