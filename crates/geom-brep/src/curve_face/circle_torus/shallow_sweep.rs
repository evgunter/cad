//! **No certified root of a shallow crossing is placed past the band.**
//! Circles posed to cross a torus at a chosen depth (log-uniform from
//! `1e-11` to `1e-3` m, either side) at a point anywhere on the tube —
//! against the unit torus, a placed torus at the ten-metre scale, and a
//! near-parallel carrier whose tilt can land in the band's gap — decided
//! at `ε = 1e-6, 1e-9, 1e-12` on both lanes, against the exact oracle
//! ([`crate::curve_face::conic_oracle::exact`]). On every pose at least
//! `Kε` deep, a certified answer has the true count, and each certified
//! root lies within `Kε` of arc of a true one and each true one within
//! `Kε` of a certified one; a `Miss` has no true root; nothing else is
//! certified. A refusal is always allowed.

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
    "crates/geom-core/src/interval.rs",
];

use core::f64::consts::{PI, TAU};

use super::*;
use crate::curve_face::conic_oracle::exact;
use geom_core::{Bounds, Interval, Real};
use test_utils::fuzz::{self, Rng};

/// A circle, its arc and a torus, as stored.
#[derive(Clone, Copy, Debug)]
struct Pose {
    center: [f64; 3],
    axis: [f64; 3],
    radius: f64,
    u_ref: [f64; 3],
    t0: f64,
    t1: f64,
    t_center: [f64; 3],
    t_axis: [f64; 3],
    big: f64,
    small: f64,
}

fn v3<T: Real>(a: [f64; 3]) -> Vec3<T> {
    Vec3::new(T::from_f64(a[0]), T::from_f64(a[1]), T::from_f64(a[2]))
}

fn p3<T: Real>(a: [f64; 3]) -> Point3<T> {
    Point3::new(T::from_f64(a[0]), T::from_f64(a[1]), T::from_f64(a[2]))
}

impl Pose {
    /// The pose's frames are its stated `f64` bits (the oracle's roots
    /// are computed off them), lifted to `T`.
    fn carrier<T: Real>(&self) -> geom::Curve3<T> {
        let frame = geom::Frame::admitted(p3(self.center), v3(self.axis), v3(self.u_ref))
            .unwrap_or_else(|| panic!("a pose's circle frame is rigid within rounding"));
        geom::Curve3::Circle(geom::Circle::new(
            frame,
            geom_core::Size::fixture(self.radius),
        ))
        .map_scalar(geom_core::lift::Stated(T::from_f64))
    }

    fn torus<T: Real>(&self) -> geom::Surface<T> {
        let axis = Vec3::from_array(self.t_axis);
        let frame = geom::Frame::admitted(p3(self.t_center), axis, axis.orthonormal_basis().0)
            .unwrap_or_else(|| panic!("a pose's torus frame is rigid within rounding"));
        geom::Surface::Torus {
            frame: frame.map_scalar(T::from_f64),
            ring: geom::RingTorus::fixture_at(self.big, self.small, geom_core::Tol::witness()),
        }
    }

    /// The door's certified roots as `(lo, hi)` parameter pairs (`pair`
    /// reads one), or what it answered instead.
    fn door<T: crate::ScalarLanes>(
        &self,
        band: Band,
        pair: fn(T) -> (f64, f64),
    ) -> Result<Vec<(f64, f64)>, String> {
        let at = |x: f64| T::from_f64(x);
        match circle_torus_roots(
            &self.carrier(),
            at(self.t0),
            at(self.t1),
            &self.torus(),
            band,
        ) {
            Ok(Ok(CircleRoots::Certified(found))) => {
                Ok(found.roots().iter().map(|&t| pair(t)).collect())
            }
            Ok(Ok(other)) => Err(format!("{other:?}")),
            Ok(Err(why)) => Err(format!("unsettled: {why:?}")),
            Err(e) => Err(format!("refused: {e:?}")),
        }
    }
}

impl Pose {
    /// The production reading, `cross` ([`crate::curve_face::conic_oracle::cross_reading`]),
    /// in [`Pose::door`]'s shape: its roots on the arc, a `Miss` for none, a
    /// refusal (a window, a touch) refused.
    fn cross_lane(&self, band: Band) -> Result<Vec<(f64, f64)>, String> {
        use crate::curve_face::conic_oracle::{CrossReading, cross_reading};
        match cross_reading(
            &self.carrier(),
            (self.t0, self.t1),
            &self.torus(),
            band,
            geom_core::Tol::witness(),
        ) {
            CrossReading::Roots(roots) if roots.is_empty() => Err("Miss".to_string()),
            CrossReading::Roots(roots) => Ok(roots.iter().map(|&t| (t, t)).collect()),
            CrossReading::Lies => Err("On".to_string()),
            CrossReading::Refused => Err("refused: cross".to_string()),
        }
    }
}

fn arc(rng: &mut Rng) -> (f64, f64) {
    let (m, h) = (rng.range(-PI, PI), rng.range(0.01, PI));
    (m - h, m + h)
}

/// A circle of radius `rho` through the point `depth` off the torus
/// `(c, a, big, small)` along its normal, tangent there to the tube in a
/// random direction and turned about that tangent at random.
fn graze(rng: &mut Rng, (c, a, big, small): ([f64; 3], Vec3<f64>, f64, f64), rho: f64) -> Pose {
    let (e1, e2) = a.orthonormal_basis();
    let (phi, psi) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
    let radial = e1 * phi.cos() + e2 * phi.sin();
    let on = Point3::from_array(c) + radial * (big + small * psi.cos()) + a * (small * psi.sin());
    let normal = radial * psi.cos() + a * psi.sin();
    let along_phi = e2 * phi.cos() - e1 * phi.sin();
    let along_psi = a * psi.cos() - radial * psi.sin();
    let g = rng.range(0.0, TAU);
    let tangent = (along_phi * g.cos() + along_psi * g.sin()).normalize();
    let b = rng.range(0.0, TAU);
    let toward = (normal * b.cos() + normal.cross(tangent) * b.sin()).normalize();
    let depth = if rng.unit() < 0.5 { -1.0 } else { 1.0 } * rng.log_uniform(1e-11, 1e-3);
    let center = on + normal * depth - toward * rho;
    let axis = toward.cross(tangent).normalize();
    let (t0, t1) = arc(rng);
    Pose {
        center: center.to_array(),
        axis: axis.to_array(),
        radius: rho,
        u_ref: toward.to_array(),
        t0,
        t1,
        t_center: c,
        t_axis: a.to_array(),
        big,
        small,
    }
}

/// A carrier whose axis is within `1e-15..1e-3` of the unit torus's,
/// its radius set to cross a contour circle by `1e-11..1e-3` m.
fn near_parallel(rng: &mut Rng) -> Pose {
    let small = 0.25;
    let h0 = if rng.unit() < 0.5 {
        rng.range(-small, small)
    } else {
        (small - rng.log_uniform(1e-11, 1e-3)) * if rng.unit() < 0.5 { -1.0 } else { 1.0 }
    };
    let off = rng.range(0.0, 2.0);
    let side = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    let contour = 1.0 + side * (small * small - h0 * h0).max(0.0).sqrt();
    let dd = if rng.unit() < 0.5 { -1.0 } else { 1.0 } * rng.log_uniform(1e-11, 1e-3);
    let rho = (contour + dd + if rng.unit() < 0.5 { -off } else { off })
        .abs()
        .max(1e-3);
    let z = Vec3::new(0.0, 0.0, 1.0);
    let tilt = rng.log_uniform(1e-15, 1e-3);
    let towards = z
        .cross(crate::curve_face::conic_oracle::unit(|lo, hi| {
            rng.range(lo, hi)
        }))
        .normalize();
    let axis = (z + towards * tilt).normalize();
    let u_ref = axis
        .cross(crate::curve_face::conic_oracle::unit(|lo, hi| {
            rng.range(lo, hi)
        }))
        .normalize();
    let ang = rng.range(0.0, TAU);
    let (t0, t1) = arc(rng);
    Pose {
        center: [off * ang.cos(), off * ang.sin(), h0],
        axis: axis.to_array(),
        radius: rho,
        u_ref: u_ref.to_array(),
        t0,
        t1,
        t_center: [0.0; 3],
        t_axis: z.to_array(),
        big: 1.0,
        small,
    }
}

fn draw(rng: &mut Rng, family: usize) -> Pose {
    match family {
        0 => {
            let rho = rng.log_uniform(0.05, 5.0);
            graze(rng, ([0.0; 3], Vec3::new(0.0, 0.0, 1.0), 1.0, 0.25), rho)
        }
        1 => {
            let c = [
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
                rng.range(-10.0, 10.0),
            ];
            let a = crate::curve_face::conic_oracle::unit(|lo, hi| rng.range(lo, hi));
            let big = rng.range(0.3, 3.0);
            let small = big * rng.range(0.05, 0.6);
            let rho = rng.log_uniform(0.1, 10.0);
            graze(rng, (c, a, big, small), rho)
        }
        _ => near_parallel(rng),
    }
}

/// The arc length from `(lo, hi)` to `root` round the turn, on a circle of
/// radius `rho`: zero when the root is inside.
fn arc_off((lo, hi): (f64, f64), root: f64, rho: f64) -> f64 {
    let (mid, half) = ((lo + hi) / 2.0, (hi - lo) / 2.0);
    let turn = (mid - root).rem_euclid(TAU);
    (turn.min(TAU - turn) - half).max(0.0) * rho
}

/// What is wrong with `got` against the true roots on the arc at
/// `reach` metres, if anything: the roots `got` places on the arc are
/// judged, those it reads off it are not.
fn judge(
    got: &Result<Vec<(f64, f64)>, String>,
    truth: &[f64],
    arc: (f64, f64),
    rho: f64,
    reach: f64,
) -> Option<String> {
    let on_arc =
        |&(lo, hi): &(f64, f64)| crate::curve_face::conic_oracle::on_arc(arc, (lo + hi) / 2.0);
    let got = &got
        .as_ref()
        .map(|roots| roots.iter().copied().filter(on_arc).collect::<Vec<_>>())
        .map_err(Clone::clone);
    match got {
        Ok(roots) if roots.len() != truth.len() => Some(format!(
            "certified {} roots, the truth has {}",
            roots.len(),
            truth.len()
        )),
        Ok(roots) => {
            let worst = roots
                .iter()
                .map(|&r| {
                    truth
                        .iter()
                        .map(|&t| arc_off(r, t, rho))
                        .fold(f64::INFINITY, f64::min)
                })
                .chain(truth.iter().map(|&t| {
                    roots
                        .iter()
                        .map(|&r| arc_off(r, t, rho))
                        .fold(f64::INFINITY, f64::min)
                }))
                .fold(0.0, f64::max);
            (worst > reach).then(|| {
                format!(
                    "a root {worst:.3e} m from the truth ({roots:?} vs {:?})",
                    truth
                )
            })
        }
        Err(what) if what.starts_with("Miss") && !truth.is_empty() => {
            Some(format!("Miss on {} true roots", truth.len()))
        }
        Err(what)
            if what.starts_with("Miss")
                || what.starts_with("refused")
                || what.starts_with("unsettled") =>
        {
            None
        }
        Err(what) => Some(format!("certified {what}")),
    }
}

#[test]
fn no_certified_root_of_a_shallow_crossing_is_placed_past_the_band() {
    let mut rng = fuzz::start("circle_torus_shallow_sweep");
    let n = fuzz::scaled(40);
    let mut wrong = Vec::new();
    let (mut judged, mut refused) = (0usize, 0usize);
    for i in 0..3 * n {
        let pose = draw(&mut rng, i % 3);
        let truth = exact::truth(&pose.carrier(), &pose.torus());
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            if truth.residual_depth < 10.0 * eps {
                continue;
            }
            for (lane, got) in [
                ("f64", pose.door(band, |t: f64| (t, t))),
                ("Interval", pose.door(band, |t: Interval| (t.lo(), t.hi()))),
                ("cross", pose.cross_lane(band)),
            ] {
                judged += 1;
                refused += usize::from(matches!(&got, Err(w) if !w.starts_with("Miss")));
                let arc = (pose.t0, pose.t1);
                let on_arc = crate::curve_face::conic_oracle::arc_truth(
                    |t| crate::implicit_residual(&pose.torus(), pose.carrier().eval(t)),
                    arc,
                    &truth.roots,
                    10.0 * eps,
                );
                if on_arc.at_an_end {
                    continue;
                }
                if let Some(why) = judge(&got, &on_arc.roots, arc, pose.radius, 10.0 * eps) {
                    wrong.push(format!(
                        "{lane} at ε {eps:e}, depth {:.3e}: {why}\n  {pose:?}",
                        truth.depth
                    ));
                }
            }
        }
    }
    println!("{judged} answers judged outside the band, {refused} refused");
    assert!(
        wrong.is_empty(),
        "{} wrong answers outside the band ({}):\n{}",
        wrong.len(),
        fuzz::replay(),
        wrong.join("\n")
    );
}

/// **The exact oracle is the mpmath oracle where both read**: on the
/// pinned shallow poses ([`super::tests::SHALLOW_POSES`], mpmath at 70
/// digits) it finds the same crossings to `1e-13` m of arc, and each
/// pose at least `Kε` deep at `ε = 1e-12` — so the sweep's verdicts rest
/// on an oracle that resolves the band it judges.
#[test]
fn the_exact_oracle_agrees_with_mpmath_on_the_pinned_poses() {
    for (label, v, want) in super::tests::SHALLOW_POSES {
        let pose = Pose {
            center: [v[2], v[3], v[4]],
            axis: [v[5], v[6], v[7]],
            radius: v[8],
            u_ref: [v[9], v[10], v[11]],
            t0: v[0],
            t1: v[1],
            t_center: [v[12], v[13], v[14]],
            t_axis: [v[15], v[16], v[17]],
            big: v[18],
            small: v[19],
        };
        let truth = exact::truth(&pose.carrier(), &pose.torus());
        let mut want = want.to_vec();
        want.sort_by(f64::total_cmp);
        assert_eq!(
            truth.roots.len(),
            want.len(),
            "{label}: {:?} vs {want:?}",
            truth.roots
        );
        for (got, want) in truth.roots.iter().zip(&want) {
            let off = arc_off((*got, *got), *want, pose.radius);
            assert!(
                off < 1e-13,
                "{label}: the exact oracle's {got} is {off:.3e} m from mpmath's {want}"
            );
        }
        assert!(
            (1e-11..1e-6).contains(&truth.depth),
            "{label}: a shallow pose outside the band at 1e-12, depth {:.3e}",
            truth.depth
        );
    }
}
