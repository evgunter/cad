//! Review probes for PR 10159: how a spline face's share of what a move
//! changes scales with ε.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsSurface, Surface};
use geom_brep::boundary_move::face_excess;
use geom_core::interval::Interval;
use geom_core::scalar_map::Included;
use geom_core::{KnotVector, Point3, Real};

/// The octant of a sphere of radius `r` about the origin, its pole row
/// one point.
fn octant(r: f64) -> NurbsSurface<f64> {
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("knots");
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let arc = [(1.0, 0.0, 1.0), (1.0, 1.0, s), (0.0, 1.0, 1.0)];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in arc {
        for (rho, z, m) in arc {
            control.push(Point3::new(r * rho * x, r * rho * y, r * z));
            weights.push(w * m);
        }
    }
    NurbsSurface::new(kv.clone(), kv, control, weights).expect("an octant")
}

/// `ε·A` and what the face adds past it.
fn change(chart: &Surface<Interval>, area: f64, eps: f64) -> f64 {
    eps * area + face_excess(chart, &[], Interval::from_f64(area), eps).expect("bounded")
}

/// **A move of a fraction of ε changes the volume by no more than that
/// fraction of what a move of ε does, within the 32/31 that the ε an
/// undetermined claim is offered allows** (`topo::props::undetermined`).
#[test]
fn a_spline_faces_change_is_at_most_linear_in_eps() {
    let mut worst = (0.0f64, 0.0, 0.0, 0.0);
    let mut over = Vec::new();
    for r in [1.0f64, 0.05] {
        let chart = Surface::Nurbs(std::sync::Arc::new(octant(r).included::<Interval>()));
        let area = core::f64::consts::PI * r * r / 2.0;
        for eps in [1e-9f64] {
            let full = change(&chart, area, eps);
            println!("r {r}, eps {eps:e}: change/(eps·A) {:.5}", full / (eps * area));
            for k in [1, 4, 9, 16, 23, 31, 33, 45, 60, 63] {
                let f = f64::from(k) / 64.0;
                // The ε offered a claim clear of its bound by `f` of the change.
                let finer = eps * f * 31.0 / 32.0;
                let at = change(&chart, area, finer);
                let ratio = at / (f * full);
                println!("  f {f:.4}: change at the eps offered / clearance {ratio:.5}");
                if ratio > worst.0 {
                    worst = (ratio, r, eps, f);
                }
                if ratio > 1.0 {
                    over.push(format!(
                        "r {r}, eps {eps:e}, clear {f:.4} of the change: at the eps offered the change is {ratio:.5} of the clearance"
                    ));
                }
            }
        }
    }
    println!("worst {worst:?}");
    assert!(over.is_empty(), "{} over:\n{}", over.len(), over.join("\n"));
}

/// A quarter of a cylinder wall of radius `r` and height `h`.
fn quarter(r: f64, h: f64) -> NurbsSurface<f64> {
    let kv = |knots: Vec<f64>, degree| KnotVector::clamped(knots, degree).expect("knots");
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (x, y, w) in [(1.0, 0.0, 1.0), (1.0, 1.0, s), (0.0, 1.0, 1.0)] {
        for z in [0.0, h] {
            control.push(Point3::new(r * x, r * y, z));
            weights.push(w);
        }
    }
    let (u, v) = (vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0]);
    NurbsSurface::new(kv(u, 2), kv(v, 1), control, weights).expect("a wall")
}

/// **A spline wall or cap tighter than ε still holds the shell over it**:
/// the points within 1 of the face on its bulging side whose nearest
/// point is inside it, a closed form.
#[test]
fn a_spline_face_tighter_than_eps_holds_the_shell_over_it() {
    use core::f64::consts::{FRAC_PI_2, PI};
    let mut short = Vec::new();
    for r in [0.05f64, 0.3, 1.0, 2.0, 9.0] {
        let h = 40.0;
        let chart = Surface::Nurbs(std::sync::Arc::new(quarter(r, h).included::<Interval>()));
        let area = FRAC_PI_2 * r * h;
        let shell = FRAC_PI_2 * h * ((r + 1.0).powi(2) - r * r) / 2.0;
        let bound = change(&chart, area, 1.0);
        println!("wall r {r}: shell {shell}, bound {bound}, ε·A {area}");
        if bound < shell {
            short.push(format!("wall r {r}: {bound} is short of {shell}"));
        }
        let chart = Surface::Nurbs(std::sync::Arc::new(octant(r).included::<Interval>()));
        let area = PI * r * r / 2.0;
        let shell = PI / 2.0 * (r * r + r + 1.0 / 3.0);
        let bound = change(&chart, area, 1.0);
        println!("cap r {r}: shell {shell}, bound {bound}, ε·A {area}");
        if bound < shell {
            short.push(format!("cap r {r}: {bound} is short of {shell}"));
        }
    }
    assert!(short.is_empty(), "{}", short.join("\n"));
}
