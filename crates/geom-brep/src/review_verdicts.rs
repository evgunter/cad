//! Reviewer probe for PR 9167 (not part of the PR): the torus doors'
//! verdicts on large conics, judged against the exact oracle. Compiles on
//! the base and on the head; its printed lines are diffed.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods, dead_code)]

use core::f64::consts::{PI, TAU};

use crate::curve_face::circle_roots::{CircleRoots, DoorRefusal};
use crate::curve_face::conic_oracle::{self, exact};
use crate::roots::Unsettled;
use geom_core::{Band, Bounds, Interval, Point3, Real, Vec3};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let n = v.norm();
            if n > 0.2 && n < 1.0 {
                return v.normalize();
            }
        }
    }
    fn square_to(&mut self, t: Vec3<f64>) -> Vec3<f64> {
        loop {
            let w = self.unit();
            let w = w - t * w.dot(t);
            if w.norm() > 0.3 {
                return w.normalize();
            }
        }
    }
}

fn seed() -> u64 {
    std::env::var("PROBE_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x9167_0002_cafe_f00d)
}

type Got<T> = Result<Result<CircleRoots<T>, Unsettled>, DoorRefusal>;

/// The verdict's name and its roots (midpoints).
fn read<T: Copy>(got: Got<T>, mid: impl Fn(T) -> f64) -> (String, Option<Vec<f64>>) {
    match got {
        Ok(Ok(CircleRoots::Certified(found))) => {
            let roots: Vec<f64> = found.roots()[..found.count()]
                .iter()
                .map(|&t| mid(t))
                .collect();
            (format!("Certified({})", roots.len()), Some(roots))
        }
        Ok(Ok(CircleRoots::Miss)) => ("Miss".into(), Some(Vec::new())),
        Ok(Ok(_)) => ("On".into(), None),
        Ok(Err(u)) => {
            let s = format!("{u:?}");
            (
                format!(
                    "Unsettled::{}",
                    s.split([' ', '{', '(']).next().unwrap_or("")
                ),
                None,
            )
        }
        Err(DoorRefusal::Escalated(d)) => {
            let s = format!("{d:?}");
            let row = s.split('"').nth(1).unwrap_or("?").to_string();
            (format!("Escalated[{row}]"), None)
        }
        Err(other) => {
            let s = format!("{other:?}");
            (format!("Refused:{}", &s[..s.len().min(60)]), None)
        }
    }
}

/// OK / WRONG / ASIDE / - (a refusal).
fn judge(
    e: &geom::Curve3<f64>,
    s: &geom::Surface<f64>,
    arc: (f64, f64),
    eps: f64,
    roots: &Option<Vec<f64>>,
    truth: &exact::Truth,
) -> &'static str {
    let Some(found) = roots else { return "-" };
    let on_arc = conic_oracle::arc_truth(
        |t| crate::implicit_residual(s, e.eval(t)),
        arc,
        &truth.roots,
        10.0 * eps,
    );
    if on_arc.at_an_end {
        return "ASIDE";
    }
    let placed: Vec<f64> = found
        .iter()
        .copied()
        .filter(|&t| conic_oracle::on_arc(arc, t))
        .collect();
    if placed.len() != on_arc.roots.len() {
        return "WRONG(count)";
    }
    if found.is_empty() && on_arc.least < 10.0 * eps {
        return "WRONG(miss-in-band)";
    }
    for &t in &placed {
        let off = conic_oracle::distance(s, e.eval(t)).abs();
        let arc_off = truth
            .roots
            .iter()
            .map(|&r| {
                ((t - r + PI).rem_euclid(TAU) - PI).abs() * geom::carrier_speed::speed_at_any(e, r)
            })
            .fold(f64::INFINITY, f64::min);
        if off > eps || arc_off > eps {
            return "WRONG(root)";
        }
    }
    "OK"
}

fn both(
    door: &str,
    key: &str,
    e: &geom::Curve3<f64>,
    s: &geom::Surface<f64>,
    arc: (f64, f64),
    eps: f64,
) {
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let truth = exact::truth(e, s);
    let fi = Interval::from_f64;
    let (ei, si) = (
        e.map_scalar(geom_core::lift::Stated(fi)),
        s.map_scalar(geom_core::lift::Stated(&fi)),
    );
    let (f, i) = if door == "ellipse" {
        (
            read(
                crate::curve_face::ellipse_torus::ellipse_torus_roots(e, arc.0, arc.1, s, band),
                |t| t,
            ),
            read(
                crate::curve_face::ellipse_torus::ellipse_torus_roots(
                    &ei,
                    fi(arc.0),
                    fi(arc.1),
                    &si,
                    band,
                ),
                |t: Interval| 0.5 * (t.lo() + t.hi()),
            ),
        )
    } else {
        (
            read(
                crate::curve_face::circle_torus::circle_torus_roots(e, arc.0, arc.1, s, band),
                |t| t,
            ),
            read(
                crate::curve_face::circle_torus::circle_torus_roots(
                    &ei,
                    fi(arc.0),
                    fi(arc.1),
                    &si,
                    band,
                ),
                |t: Interval| 0.5 * (t.lo() + t.hi()),
            ),
        )
    };
    println!(
        "V {door} f64 {key} truth={} => {} {}",
        truth
            .roots
            .iter()
            .filter(|&&t| conic_oracle::on_arc(arc, t))
            .count(),
        f.0,
        judge(e, s, arc, eps, &f.1, &truth)
    );
    println!(
        "V {door} ivl {key} truth={} => {} {}",
        truth
            .roots
            .iter()
            .filter(|&&t| conic_oracle::on_arc(arc, t))
            .count(),
        i.0,
        judge(e, s, arc, eps, &i.1, &truth)
    );
}

/// The lane's measurement (b), re-drawn: an ellipse `b = 0.3a` held at
/// its centre or on its arc at the vertex, against a torus `R = 1`,
/// `r = 0.2` crossing it beside the vertex.
#[test]
fn review_9167_ellipse_torus_verdicts() {
    let mut rng = Rng(seed());
    let (ring, tube) = (1.0, 0.2);
    for a in [1e2, 1e3, 1e4, 1e5, 1e6, 1.7e6] {
        let b = 0.3 * a;
        for i in 0..12 {
            let anchor = Point3::new(
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
                rng.range(-3.0, 3.0),
            );
            let n = rng.unit();
            let toward = rng.square_to(n);
            let size = geom_core::Size::fixture;
            let arc_held =
                geom::Curve3::ellipse_anchored(anchor, n, toward, (size(a), size(b))).unwrap();
            let u = match &arc_held {
                geom::Curve3::Ellipse(e) => geom::Conic::u_ref(e),
                _ => unreachable!(),
            };
            let centre_held = geom::Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(anchor - u * a, n, u),
                size(a),
                size(b),
            ));
            let theta = rng.range(-1.0, 1.0) * (ring + tube) / b;
            let p = arc_held.eval(theta);
            let tangent = arc_held.deriv(theta).normalize();
            let off = rng.square_to(tangent);
            let gap = -tube * rng.range(0.2, 0.8);
            let core = p + off * (tube + gap);
            let along = rng.square_to(off);
            let axis = rng.square_to(along);
            let to_hub = axis.cross(along).normalize();
            let s = conic_oracle::torus(
                core + to_hub * ring,
                axis,
                ring,
                tube,
                geom_core::Tol::witness(),
            );
            let w = 4.0 * (ring + tube) / b;
            for eps in [1e-9, 1e-12] {
                both(
                    "ellipse",
                    &format!("arc a={a:e} eps={eps:e} #{i}"),
                    &arc_held,
                    &s,
                    (-w, w),
                    eps,
                );
                both(
                    "ellipse",
                    &format!("centre a={a:e} eps={eps:e} #{i}"),
                    &centre_held,
                    &s,
                    (-w, w),
                    eps,
                );
            }
        }
    }
}

/// A far-centred circle against a torus at the band's edge: a circle of
/// radius `rho` passing `depth` off the tube (outside for a positive
/// depth, a shallow crossing for a negative one), `depth` a few `ε`
/// either side of the band's `Kε = 10ε`.
#[test]
fn review_9167_circle_torus_band_edge() {
    let mut rng = Rng(seed() ^ 0x5555);
    let (ring, tube) = (1.0, 0.25);
    for rho in [1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7] {
        for (j, k) in [
            -1e5, -1e3, -100.0, -30.0, -15.0, -11.0, -9.0, -5.0, -1.0, 1.0, 5.0, 9.0, 11.0, 15.0,
            30.0, 100.0, 1e3, 1e5,
        ]
        .into_iter()
        .enumerate()
        {
            for i in 0..3 {
                let out = if i == 2 { 1e3 } else { 0.0 };
                let hub = Point3::new(
                    out * rng.range(-1.0, 1.0),
                    out * rng.range(-1.0, 1.0),
                    out * rng.range(-1.0, 1.0),
                );
                let axis = rng.unit();
                let s = conic_oracle::torus(hub, axis, ring, tube, geom_core::Tol::witness());
                // A point of the torus and its outward normal.
                let radial = rng.square_to(axis);
                let phi = rng.range(-1.2, 1.2);
                let normal = (radial * phi.cos() + axis * phi.sin()).normalize();
                let on = hub + radial * ring + normal * tube;
                let tangent = rng.square_to(normal);
                for eps in [1e-9, 1e-12] {
                    let depth = k * eps;
                    let e = conic_oracle::graze(
                        on,
                        normal,
                        tangent,
                        (rho, depth, rng.range(-0.3, 0.3)),
                    );
                    let w = (4.0 * (ring + tube) / rho).min(PI);
                    both(
                        "circle",
                        &format!("rho={rho:e} k={k} eps={eps:e} #{j}.{i}"),
                        &e,
                        &s,
                        (-w, w),
                        eps,
                    );
                }
            }
        }
    }
}
