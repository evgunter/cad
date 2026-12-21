//! MEASUREMENT ONLY (`restfront/check4-tangent-measure`, not for merge):
//! the cylinder row of check 4's wedge fork, its ruling edge stored as a
//! `TangentIntersection`. Run with `--no-capture`; it prints rows and
//! asserts nothing.
//!
//! Cylinder `r = 1e-3` about `z`; the plane through its ruling `u = 0`
//! (the point `(r, 0, 0)`) that it leaves at sine `s = 1e-4`, normal
//! `(-c, s, 0)`. The plane is parallel to the cylinder's tangent plane at
//! the ruling `u = -s`, where it lies `r(1 - cos s) ≈ 5e-12` off.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use crate::shared::surf;
use crate::shared::surf::arena2;
use crate::shared::tol::band;
use geom::Curve3;
use geom::Surface;
use geom_brep::{EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec, ReachBounds, SurfacePair};
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Vec3};

const R: f64 = 1e-3;
const S: f64 = 1e-4;

fn plane() -> Surface<f64> {
    let c = (1.0 - S * S).sqrt();
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(R, 0.0, 0.0),
            Vec3::new(-c, S, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
    }
}

fn ruling(u: f64) -> Curve3<f64> {
    Curve3::line(
        Point3::new(R * u.cos(), R * u.sin(), 0.0),
        geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
    )
}

#[test]
fn rf_tangent_cylinder_row() {
    let b = band();
    eprintln!("RF band zero={:e} escalate={:e}", b.zero(), b.escalate());
    let (kc, kp, map) = arena2(surf::cylinder::<f64>(R), plane());
    let (cyl, pl) = (map[kc].clone(), map[kp].clone());
    let surfaces = |k| map.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale);
    for (label, u) in [("stored ruling u=0", 0.0), ("parallel ruling u=-s", -S)] {
        let carrier = ruling(u);
        let mid = carrier.eval(0.5);
        let tau = Vec3::new(0.0, 0.0, 1.0);
        for reach in [1.0, 1e-3, 1e-5, 4.5e-6, 1e-6, 2e-7, 1e-7] {
            let rb = || ReachBounds::exact(fixture_lever(reach));
            let class = geom_brep::classify_dihedral_reported(&cyl, &pl, mid, rb(), b);
            let class = match class {
                Ok((geom_brep::Dihedral::Corner(_), m)) => format!("Corner {m:?}"),
                Ok((geom_brep::Dihedral::Tangent(_), m)) => format!("Tangent {m:?}"),
                Err(e) => format!("in band {e:?}"),
            };
            let fold = geom_brep::folded_lever(&cyl, &pl, mid, fixture_lever(reach));
            let so = geom_brep::tangent_second_order(&cyl, &pl, mid, tau, rb(), b);
            let so_pc = geom_brep::tangent_second_order(&pl, &cyl, mid, tau, rb(), b);
            let cert = |description| {
                let spec = EdgeCurveSpec {
                    description,
                    carrier: carrier.clone(),
                    param_start: 0.0,
                    param_end: 1.0,
                };
                EdgeCurve::certify(
                    spec,
                    carrier.eval(0.0),
                    carrier.eval(1.0),
                    surfaces,
                    rb(),
                    b,
                    geom_brep::NurbsLane::certified(),
                )
                .map(|c| format!("CERTIFIES max_residual={:e}", c.certificate().max_residual))
                .unwrap_or_else(|e| format!("REFUSES {e:?}"))
            };
            let tangent = cert(EdgeDescriptionSpec::TangentIntersection {
                pair: SurfacePair::new(kc, kp),
                witness: mid,
            });
            let inter = cert(EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(kc, kp),
                selector: geom_brep::CurveSelector::Witness(mid),
            });
            let onpair = cert(EdgeDescriptionSpec::OnPair {
                pair: SurfacePair::new(kc, kp),
                declared: None,
            });
            eprintln!("RF [{label}] reach={reach:e}");
            eprintln!("RF   check4 class (cyl,plane): {class}; fold={fold:?}");
            eprintln!(
                "RF   second order (cyl,plane): sin={:e} k_rel={:e} arm={:?} verdict={:?}",
                so.jet.sin_theta, so.jet.kappa_rel, so.arm, so.verdict
            );
            eprintln!(
                "RF   second order (plane,cyl): sin={:e} k_rel={:e} verdict={:?}",
                so_pc.jet.sin_theta, so_pc.jet.kappa_rel, so_pc.verdict
            );
            eprintln!(
                "RF   levered_inv sin/|k_rel| = {:e}; sin*arm = {:e}",
                so.jet.sin_theta / so.jet.kappa_rel.abs(),
                so.jet.sin_theta * fold.length()
            );
            eprintln!("RF   certify TangentIntersection: {tangent}");
            eprintln!("RF   certify Intersection:        {inter}");
            eprintln!("RF   certify OnPair:              {onpair}");
        }
    }
}
