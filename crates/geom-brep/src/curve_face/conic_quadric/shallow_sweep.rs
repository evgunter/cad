//! **No certified root of a shallow ladder crossing is placed past the
//! band.** Circles tilted to a wall, and ellipses against a sphere or a
//! wall, posed to cross the surface at a chosen depth (log-uniform from
//! `1e-11` to `1e-3` m, either side) at a random point, tangent there in
//! a random direction — the poses the ladder arm answers — decided at
//! `ε = 1e-6, 1e-9, 1e-12` on both lanes against the exact oracle
//! ([`crate::curve_face::conic_oracle::exact`]). On every pose at least `Kε`
//! deep, a certified answer holds the settled standard
//! ([`crate::curve_face::conic_oracle::settled`]): the true count, each
//! root standing for its true one, the carrier within the zero band
//! between them, and each root's point within the zero band (where along
//! the arc a root stands is not judged, `crates/geom-core/README.md`
//! DL5.2); a `Miss` has no true root; nothing else is certified. A
//! refusal is always allowed.

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/conic_quadric.rs",
    "crates/geom-brep/src/curve_face/circle_roots.rs",
    "crates/geom-brep/src/half_angle.rs",
    "crates/geom-brep/src/quartic.rs",
    "crates/geom-core/src/bisect.rs",
    "crates/geom-brep/src/curve_face/conic_oracle.rs",
    "crates/geom-brep/src/curve_face/conic_oracle/",
    "crates/topo/src/solid_contain.rs",
    "crates/geom-brep/src/implicit.rs",
    "crates/geom-core/src/predicate.rs",
    "crates/geom-core/src/running.rs",
    "crates/geom-core/src/real.rs",
    "crates/geom-core/src/interval.rs",
];

use core::f64::consts::{PI, TAU};
use geom_core::test_support::RawEnds as _;

use super::*;
use crate::curve_face::conic_oracle::{exact, unit};
use geom_core::{Interval, Point3, Real, Vec3};
use test_utils::fuzz::{self, Rng};

/// A pose: the carrier, its arc and the surface.
struct Pose {
    carrier: geom::Curve3<f64>,
    surface: geom::Surface<f64>,
    t0: f64,
    t1: f64,
}

/// A circle against a wall (`family` 0), an ellipse against a sphere (1)
/// or against a wall (2), through the point `depth` off the surface along
/// its normal and tangent there to it.
fn draw(rng: &mut Rng, family: usize) -> Pose {
    let o = Point3::new(
        rng.range(-3.0, 3.0),
        rng.range(-3.0, 3.0),
        rng.range(-3.0, 3.0),
    );
    let r = rng.log_uniform(0.01, 10.0);
    let (surface, on, normal, tangent) = if family == 1 {
        let n = unit(|lo, hi| rng.range(lo, hi));
        let t = n.cross(unit(|lo, hi| rng.range(lo, hi))).normalize();
        let s = geom::Surface::Sphere {
            frame: geom::Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        (s, o + n * r, n, t)
    } else {
        let axis = unit(|lo, hi| rng.range(lo, hi));
        let (e1, e2) = axis.orthonormal_basis();
        let phi = rng.range(0.0, TAU);
        let radial = e1 * phi.cos() + e2 * phi.sin();
        let along = e2 * phi.cos() - e1 * phi.sin();
        let g = rng.range(0.0, TAU);
        let s = geom::Surface::Cylinder {
            frame: geom::Frame::new(o, axis, e1),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let on = o + radial * r + axis * rng.range(-2.0, 2.0);
        (
            s,
            on,
            radial,
            (along * g.cos() + axis * g.sin()).normalize(),
        )
    };
    let b = rng.range(0.0, TAU);
    let toward = (normal * b.cos() + normal.cross(tangent) * b.sin()).normalize();
    let major = rng.log_uniform(0.01, 10.0);
    let minor = if family == 0 {
        major
    } else {
        major * rng.range(0.2, 0.999)
    };
    let depth = if rng.unit() < 0.5 { -1.0 } else { 1.0 } * rng.log_uniform(1e-11, 1e-3);
    let center = on + normal * depth - toward * major;
    let axis = toward.cross(tangent).normalize();
    let carrier = if family == 0 {
        geom::Curve3::circle(center, axis, geom_core::Size::fixture(major), toward)
    } else {
        geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(center, axis, toward),
            geom_core::Size::fixture(major),
            geom_core::Size::fixture(minor),
        ))
    };
    let (m, h) = (rng.range(-PI, PI), rng.range(0.01, PI));
    Pose {
        carrier,
        surface,
        t0: m - h,
        t1: m + h,
    }
}

fn lift_p(p: Point3<f64>) -> Point3<Interval> {
    Point3::new(
        Interval::from_f64(p.x),
        Interval::from_f64(p.y),
        Interval::from_f64(p.z),
    )
}

fn lift_v(v: Vec3<f64>) -> Vec3<Interval> {
    Vec3::new(
        Interval::from_f64(v.x),
        Interval::from_f64(v.y),
        Interval::from_f64(v.z),
    )
}

/// `pose` at the `Interval` scalar.
#[allow(clippy::panic)]
fn lifted(pose: &Pose) -> (geom::Curve3<Interval>, geom::Surface<Interval>) {
    let at = Interval::from_f64;
    let carrier = match pose.carrier {
        geom::Curve3::Circle(conic_k) => {
            let (center, axis, u_ref) = (
                conic_k.frame().origin(),
                conic_k.frame().axis(),
                conic_k.frame().u_ref(),
            );
            let radius = conic_k.radius();
            geom::Curve3::circle(
                lift_p(center),
                lift_v(axis),
                geom_core::Size::fixture(at(radius)),
                lift_v(u_ref),
            )
        }
        geom::Curve3::Ellipse(ellipse) => {
            let (center, axis, u_ref) = (
                ellipse.frame().origin(),
                ellipse.frame().axis(),
                ellipse.frame().u_ref(),
            );
            let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
            geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(lift_p(center), lift_v(axis), lift_v(u_ref)),
                geom_core::Size::fixture(at(semi_u)),
                geom_core::Size::fixture(at(semi_v)),
            ))
        }
        _ => panic!("the sweep draws circles and ellipses"),
    };
    let surface = match pose.surface {
        geom::Surface::Sphere {
            frame: carrier_frame,
            radius,
        } => {
            let (center, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            geom::Surface::Sphere {
                frame: geom::Frame::new(lift_p(center), lift_v(axis), lift_v(u_ref)),
                radius: geom::Radius::fixture(at(radius.get()), geom_core::Tol::witness()),
            }
        }
        geom::Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            geom::Surface::Cylinder {
                frame: geom::Frame::new(lift_p(origin), lift_v(axis), lift_v(u_ref)),
                radius: geom::Radius::fixture(at(radius.get()), geom_core::Tol::witness()),
            }
        }
        _ => panic!("the sweep draws spheres and walls"),
    };
    (carrier, surface)
}

/// The door's certified roots as `(lo, hi)` pairs (`pair` reads one), or
/// what it answered instead.
fn answer<T: Decide>(
    got: Result<Result<CircleRoots<T>, Unsettled>, ConicQuadricRefusal>,
    pair: fn(T) -> (f64, f64),
) -> Result<Vec<(f64, f64)>, String> {
    match got {
        Ok(Ok(CircleRoots::Certified(found))) => {
            Ok(found.roots().iter().map(|&t| pair(t)).collect())
        }
        Ok(Ok(other)) => Err(format!("{other:?}")),
        Ok(Err(why)) => Err(format!("unsettled: {why:?}")),
        Err(e) => Err(format!("refused: {e:?}")),
    }
}

#[test]
fn no_certified_root_of_a_shallow_ladder_crossing_is_placed_past_the_band() {
    let mut rng = fuzz::start("conic_quadric_shallow_sweep");
    let n = fuzz::scaled(40);
    let mut wrong = Vec::new();
    let mut judged = 0usize;
    for i in 0..3 * n {
        let pose = draw(&mut rng, i % 3);
        let truth = exact::truth(&pose.carrier, &pose.surface);
        let (carrier_i, surface_i) = lifted(&pose);
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            if truth.residual_depth < 10.0 * eps {
                continue;
            }
            // Judged on the arc alone: the roots on it, an arc whose end
            // stands in band set aside.
            let arc = (pose.t0, pose.t1);
            let on_arc = crate::curve_face::conic_oracle::arc_truth(
                |t| crate::implicit_residual(&pose.surface, pose.carrier.eval(t)),
                arc,
                &truth.roots,
                10.0 * eps,
            );
            if on_arc.at_an_end {
                continue;
            }
            let truth_roots = &on_arc.roots;
            let at = Interval::from_f64;
            for (lane, got) in [
                (
                    "f64",
                    answer(
                        conic_quadric_roots(&pose.carrier, pose.t0, pose.t1, &pose.surface, band),
                        |t: f64| (t, t),
                    ),
                ),
                (
                    "Interval",
                    answer(
                        conic_quadric_roots(&carrier_i, at(pose.t0), at(pose.t1), &surface_i, band),
                        |t: Interval| (t.lo(), t.hi()),
                    ),
                ),
                // The production reading, beside the door's test reader.
                (
                    "cross",
                    answer(
                        Ok(crate::curve_face::conic_oracle::cross_reading(
                            &pose.carrier,
                            (pose.t0, pose.t1),
                            &pose.surface,
                            band,
                        )
                        .as_door()),
                        |t: f64| (t, t),
                    ),
                ),
            ] {
                judged += 1;
                let got = got.map(|roots| {
                    roots
                        .into_iter()
                        .filter(|&(lo, hi)| {
                            crate::curve_face::conic_oracle::on_arc(arc, (lo + hi) / 2.0)
                        })
                        .collect::<Vec<_>>()
                });
                let why = match &got {
                    Ok(roots) if roots.len() != truth_roots.len() => Some(format!(
                        "certified {} roots, the truth has {}",
                        roots.len(),
                        truth_roots.len()
                    )),
                    Ok(roots) => {
                        let ends =
                            |end: fn(&(f64, f64)) -> f64| roots.iter().map(end).collect::<Vec<_>>();
                        let judge = |at: &[f64]| {
                            crate::curve_face::conic_oracle::settled(at, &truth, arc, eps)
                        };
                        judge(&ends(|r| r.0))
                            .and_then(|()| judge(&ends(|r| r.1)))
                            .err()
                    }
                    Err(what) if what == "Miss" => (!truth_roots.is_empty())
                        .then(|| format!("Miss on {} true roots", truth_roots.len())),
                    Err(what) if what.starts_with("unsettled") || what.starts_with("refused") => {
                        None
                    }
                    Err(what) => Some(format!("certified {what}")),
                };
                if let Some(why) = why {
                    wrong.push(format!(
                        "{lane} at ε {eps:e}, depth {:.3e}: {why}\n  {:?} {:?} [{}, {}]",
                        truth.depth, pose.carrier, pose.surface, pose.t0, pose.t1
                    ));
                }
            }
        }
    }
    println!("{judged} answers judged outside the band");
    assert!(
        wrong.is_empty(),
        "{} wrong answers outside the band ({}):\n{}",
        wrong.len(),
        fuzz::replay(),
        wrong.join("\n")
    );
}
