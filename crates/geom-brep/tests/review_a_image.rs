//! Reviewer probe: the image of a spline on an elliptic wall against a dense oracle.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs
)]
#[path = "review_a_common.rs"]
mod common;
use common::*;
use geom::{Frame, SectionAxes, Surface};
use geom_brep::{FittedLane, Pcurve, PcurveCache, chart_pcurve_over};
use geom_core::{Band, Point3, Tol, Vec3};
use std::f64::consts::{PI, TAU};

#[test]
fn image_against_dense() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let band = Band::linear(tol).unwrap();
    let mut g = Rng(std::env::var("RA_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1));
    let cases: usize = std::env::var("RA_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(400);
    let mut tally: std::collections::BTreeMap<String, [usize; 4]> = Default::default();
    let mut worst_loose = 0.0_f64;
    let mut wrong = 0;
    for case in 0..cases {
        let ratio = [1.0, 2.0, 5.0, 20.0][case % 4];
        let kind = ["wind", "nearclose", "flat", "sharp", "back"][(case / 4) % 5];
        let size = 10f64.powf(g.r(-1.5, 1.0));
        let long_u = g.next() < 0.5;
        let (a, b) = if long_u {
            (size, size / ratio)
        } else {
            (size / ratio, size)
        };
        let axis = g.unit();
        let across = axis.cross(g.unit()).normalize();
        let o = Point3::origin() + g.unit() * (size * g.r(0.0, 3.0));
        let on = Surface::EllipticCylinder {
            frame: Frame::new(o, axis, across),
            section: SectionAxes::fixture(a, b, tol),
        };
        let v_ref = axis.cross(across);
        let flat = if long_u { PI / 2.0 } else { 0.0 };
        let sharp = if long_u { 0.0 } else { PI / 2.0 };
        let sgn = if g.next() < 0.5 { 1.0 } else { -1.0 };
        let rise = size * g.r(-1.5, 1.5);
        let gap = 10f64.powf(g.r(-6.0, -1.0));
        let u0 = g.r(-PI, PI);
        let turns = if g.next() < 0.9 { 1.0 } else { 2.0 };
        let wob = g.r(-0.3, 0.3);
        let u = |s: f64| -> J {
            let t = J::var(s);
            match kind {
                "wind" => t
                    .k(sgn * turns * TAU)
                    .add(J::c(u0))
                    .add(t.k(TAU).sin().k(wob)),
                "nearclose" => t.k(sgn * (TAU - gap)).add(J::c(u0)),
                "flat" => t
                    .k(sgn * 0.8)
                    .add(J::c(flat - sgn * 0.4))
                    .add(t.k(TAU).sin().k(wob)),
                "sharp" => t.k(sgn * 1.0).add(J::c(sharp - sgn * 0.5)),
                _ => t
                    .k(TAU)
                    .cos()
                    .k(-0.5)
                    .add(J::c(0.5))
                    .k(sgn * (TAU - gap))
                    .add(J::c(u0)),
            }
        };
        let amp = [0.0, 0.05, 0.3, 0.9, 1.5, 5.0, 100.0][(g.next() * 7.0) as usize] * eps;
        let dir = g.unit();
        let om = g.r(0.0, 9.0);
        let f = |s: f64| -> V3J {
            let t = J::var(s);
            let uu = u(s);
            let (x, y, z) = (uu.cos().k(a), uu.sin().k(b), t.k(rise));
            let n = t.k(om).cos().k(amp);
            let c = |i: fn(Vec3<f64>) -> f64, o: f64| {
                x.k(i(across))
                    .add(y.k(i(v_ref)))
                    .add(z.k(i(axis)))
                    .add(n.k(i(dir)))
                    .add(J::c(o))
            };
            [c(|v| v.x, o.x), c(|v| v.y, o.y), c(|v| v.z, o.z)]
        };
        let n = if eps < 1e-10 {
            96.0
        } else if eps < 1e-7 {
            30.0
        } else {
            12.0
        } * match kind {
            "wind" => turns,
            "back" => 3.2,
            _ => 1.0,
        };
        let curve = spline(n as usize, &f);
        let key = format!("{kind:9} {ratio:4}");
        let slot = tally.entry(key.clone()).or_default();
        let truth = |t: f64| {
            // own reading: ray foot
            let w = curve.eval(t) - o;
            let (x, y) = (w.dot(across), w.dot(v_ref));
            let q = ((x / a).powi(2) + (y / b).powi(2)).sqrt();
            (
                (y / b).atan2(x / a),
                w.dot(axis),
                (x.hypot(y)) * (1.0 - 1.0 / q).abs(),
            )
        };
        let m = 6000;
        let ray = (0..=m)
            .map(|i| truth(i as f64 / m as f64).2)
            .fold(0.0, f64::max);
        let image = match chart_pcurve_over(&curve, 0.0, 1.0, &on, band) {
            Ok(i) => i,
            Err(e) => {
                slot[1] += 1;
                if ray < 0.5 * eps {
                    println!("MINT REFUSES case {case} {key} size {size:e} ray {ray:e}: {e:?}");
                    slot[3] += 1;
                }
                continue;
            }
        };
        let Pcurve::Projected(p) = image else {
            panic!("{image:?}")
        };
        match PcurveCache::certify_projected(
            *p,
            0.0,
            1.0,
            &curve,
            &on,
            band,
            Some(FittedLane::<f64>::certified()),
        ) {
            Err(e) => {
                slot[1] += 1;
                if ray < 0.8 * eps {
                    println!(
                        "over-refusal case {case} {key} size {size:e} ray {ray:e} amp {amp:e}: {e:?} | {}",
                        e.render(geom_brep::recourse::Reading::Build)
                    );
                    slot[3] += 1;
                }
            }
            Ok(row) => {
                slot[0] += 1;
                let env = row.certificate().envelope;
                let (mut far, mut prev, mut mine) = (0.0_f64, None, 0.0);
                let mut ulp = 0.0_f64;
                for i in 0..=m {
                    let t = i as f64 / m as f64;
                    let at = row.pcurve().eval(t);
                    let s = o + across * (a * at.x.cos()) + v_ref * (b * at.x.sin()) + axis * at.y;
                    far = far.max(s.distance(curve.eval(t)));
                    let (uu, _, _) = truth(t);
                    match prev {
                        None => mine = uu,
                        Some(pr) => {
                            let d: f64 = uu - pr;
                            mine += d - TAU * (d / TAU).round();
                        }
                    }
                    prev = Some(uu);
                    ulp = ulp.max(((at.x - mine) / TAU - ((at.x - mine) / TAU).round()).abs());
                    if i == 0 {
                        ulp = 0.0;
                    }
                    let _ = &mut ulp;
                }
                let turned = row.pcurve().eval(1.0).x - row.pcurve().eval(0.0).x;
                let own = u(1.0).0 - u(0.0).0;
                let slack = 4e-15 * (size * 10.0);
                if far > env + slack || (turned - own).abs() > 1e-4 || ulp > 1e-6 {
                    wrong += 1;
                    println!(
                        "WRONG case {case} {key} size {size:e}: far {far:e} env {env:e} turned {turned} own {own} ulp {ulp:e}"
                    );
                }
                if far > 1e-13 {
                    worst_loose = worst_loose.max(env / far);
                }
                if ray > eps * 1.001 {
                    slot[2] += 1;
                    println!("accepted past eps: case {case} {key} ray {ray:e} env {env:e}");
                }
            }
        }
    }
    println!(
        "eps {eps:e}; [accepted, refused, accepted-past-eps, over-refused]; worst env/far {worst_loose}"
    );
    for (k, v) in tally {
        println!("  {k} {v:?}");
    }
    assert_eq!(wrong, 0);
}
