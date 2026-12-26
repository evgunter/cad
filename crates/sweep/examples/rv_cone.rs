#![allow(missing_docs, unused, clippy::all, clippy::pedantic)]
use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::curve_face::carrier_distance::{Leaves, WallRead, departure};
use geom_brep::curve_pair::{Span, SpanEnd};
use geom_core::spline::KnotVector;
use geom_core::{Band, Mat3, Point3, Tol, UnitVec3, Vec3};
use std::sync::Arc;
struct R(u64);
impl R {
    fn n(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self, a: f64) -> f64 {
        (2.0 * self.n() - 1.0) * a
    }
    fn lg(&mut self, lo: f64, hi: f64) -> f64 {
        let v = (lo.ln() + (hi.ln() - lo.ln()) * self.n()).exp();
        if self.n() < 0.5 { v } else { -v }
    }
}
fn main() {
    let n: usize = std::env::var("N").map_or(100000, |s| s.parse().unwrap());
    let seed: u64 = std::env::var("SEED").map_or(1, |s| s.parse().unwrap());
    let show: usize = std::env::var("SHOW").map_or(12, |s| s.parse().unwrap());
    let far = std::env::var("FAR").is_ok();
    let cyl = std::env::var("CYL").is_ok();
    let only: Option<usize> = std::env::var("IT").ok().map(|s| s.parse().unwrap());
    let band = Band::linear(Tol::witness()).unwrap();
    let (z, k) = (band.zero(), band.k());
    println!("eps {z:e}");
    let mut r = R(0x9E3779B97F4A7C15 ^ (seed * 7919));
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = 0;
    for it in 0..n {
        let half: f64 = [0.1, 0.4636, 0.785, 1.3][(r.n() * 4.0) as usize];
        let (sa, ca) = half.sin_cos();
        let slant: f64 = [2.0, 1.0, 0.05, 1e-3][(r.n() * 4.0) as usize];
        let (tn, down) = (r.n() * 6.28, r.n() < 0.5);
        let nz = if down { -1.0 } else { 1.0 };
        let rul = Vec3::new(sa * tn.cos(), sa * tn.sin(), ca * nz);
        let out = Vec3::new(ca * tn.cos(), ca * tn.sin(), -sa * nz);
        let across = Vec3::new(-tn.sin(), tn.cos(), 0.0);
        let off = if r.n() < 0.3 { 0.0 } else { r.s(0.9 * z) };
        let (rul, out) = if cyl {
            (Vec3::unit_z() * nz, Vec3::new(tn.cos(), tn.sin(), 0.0))
        } else {
            (rul, out)
        };
        let p = if cyl {
            Point3::origin() + out * (slant * half.tan() + off)
        } else {
            Point3::origin() + rul * slant + out * off
        };
        let az = [0.0, 3.14159265358979, 0.3, 1.5707963, 2.5, r.n() * 6.28][(r.n() * 6.0) as usize];
        let tilt = [0.0, 0.0, r.lg(1e-7, 1.0), r.lg(1e-7, 1.0)][(r.n() * 4.0) as usize];
        let e = (rul * az.cos() + across * az.sin() + out * tilt).normalize();
        let len = slant.min(1.0) * [0.3, 1.0, 3.0][(r.n() * 3.0) as usize];
        let kind = ["line", "circle", "quadratic", "cubic"][(r.n() * 4.0) as usize];
        let nn = (out - e * out.dot(e)).normalize();
        let bn = e.cross(nn);
        let turn = if r.n() < 0.7 {
            [0.0, 3.14159265358979][(r.n() * 2.0) as usize]
        } else {
            r.n() * 6.28
        };
        let mdir = nn * turn.cos() + bn * turn.sin();
        let mat = Mat3::rotation_about(Vec3::new(0.3, -0.5, 0.8).normalize(), 1.1);
        let tr = Vec3::new(13.0, -70.0, 55.0);
        let mv = |q: Point3<f64>| {
            if far {
                Point3::origin() + mat * (q - Point3::origin()) + tr
            } else {
                q
            }
        };
        let mvv = |q: Vec3<f64>| if far { mat * q } else { q };
        let kn = |d: usize| {
            KnotVector::clamped([vec![0.0; d + 1], vec![1.0; d + 1]].concat(), d).unwrap()
        };
        let (curve, par): (Curve3<f64>, (f64, f64)) = match kind {
            "line" => (Curve3::line(mv(p), UnitVec3::squared(mvv(e))), (0.0, len)),
            "circle" => {
                let rad = slant * [0.2, 1.0, 5.0][(r.n() * 3.0) as usize];
                let c = p + mdir * rad;
                (
                    Curve3::circle(
                        mv(c),
                        mvv(((-mdir).cross(e)).normalize()),
                        geom_core::Size::fixture(rad),
                        mvv(-mdir),
                    ),
                    (0.0, (len / rad).min(5.0)),
                )
            }
            _ => {
                let b = mdir * r.s(len);
                let q = [p, p + e * (len * 0.5), p + e * len + b];
                if kind == "quadratic" {
                    (
                        Curve3::Nurbs(Arc::new(
                            NurbsCurve3::new(kn(2), q.map(mv).to_vec(), vec![1.0; 3]).unwrap(),
                        )),
                        (0.0, 1.0),
                    )
                } else {
                    let c = out * r.s(len);
                    (
                        Curve3::Nurbs(Arc::new(
                            NurbsCurve3::new(
                                kn(3),
                                [
                                    p,
                                    p + e * (len / 3.0),
                                    p + e * (len * 2.0 / 3.0) + b,
                                    p + e * len + b * 2.0 + c,
                                ]
                                .map(mv)
                                .to_vec(),
                                vec![1.0; 4],
                            )
                            .unwrap(),
                        )),
                        (0.0, 1.0),
                    )
                }
            }
        };
        let s = Surface::Cone {
            frame: geom::Frame::new(
                mv(Point3::origin()),
                mvv(Vec3::unit_z()),
                mvv(Vec3::unit_x()),
            ),
            slope: geom::ConeSlope::fixture_half_angle(half),
        };
        let s = if cyl {
            Surface::Cylinder {
                frame: geom::Frame::new(
                    mv(Point3::origin()),
                    mvv(Vec3::unit_z()),
                    mvv(Vec3::unit_x()),
                ),
                radius: geom::Radius::fixture(slant * half.tan(), Tol::witness()),
            }
        } else {
            s
        };
        if only.is_some_and(|o| o != it) {
            continue;
        }
        let got = departure(
            WallRead::Kind,
            &Span::new(&curve, par),
            SpanEnd::Start,
            &s,
            band,
        );
        let back = |q: Point3<f64>| {
            if far {
                let d = q - Point3::origin() - tr;
                Point3::new(
                    mvv(Vec3::unit_x()).dot(d),
                    mvv(Vec3::unit_y()).dot(d),
                    mvv(Vec3::unit_z()).dot(d),
                )
            } else {
                q
            }
        };
        let dist = |t: f64| {
            let q = back(curve.eval(t));
            if cyl {
                q.x.hypot(q.y) - slant * half.tan()
            } else {
                q.x.hypot(q.y) * ca - q.z.abs() * sa
            }
        };
        let (mut first, mut most, mut tx) = (0.0f64, 0.0f64, 1.0);
        for i in 0..=2000 {
            let f = (i as f64 / 2000.0).powi(3);
            let d = dist(par.0 + (par.1 - par.0) * f);
            most = most.max(d.abs());
            if first == 0.0 && d.abs() > 1.05 * k * z + if far { 1e-13 } else { 0.0 } {
                first = d;
                tx = f;
            }
        }
        let want = if first == 0.0 {
            None
        } else if first > 0.0 {
            Some(Leaves::Above)
        } else {
            Some(Leaves::Below)
        };
        let (g, ok) = match &got {
            Err(e) => (
                format!("{e:?}")
                    .split(|c: char| !c.is_alphanumeric())
                    .next()
                    .unwrap()
                    .to_string(),
                true,
            ),
            Ok(Leaves::On) => ("On".into(), most <= 1.05 * z + 1e-13),
            Ok(l) => (
                format!("{l:?}"),
                want == Some(*l) || want.is_none() && most > 0.9 * k * z,
            ),
        };
        let fo = if (e.dot(out)).abs() * len > k * z {
            "steep"
        } else {
            "tie"
        };
        *tally
            .entry(format!(
                "{kind:9} {fo} {} want {}",
                if ok { g.clone() } else { format!("WRONG {g}") },
                match want {
                    None if most <= z => "on",
                    None => "band",
                    _ => "side",
                }
            ))
            .or_default() += 1;
        if !ok {
            bad += 1;
            if bad <= show {
                println!(
                    "BAD it {it} {kind} got {g} want {want:?} at {tx:.2e} most {most:.2e} half {half} slant {slant} down {down} off {off:.2e} az {az:.3} tilt {tilt:.2e} len {len} "
                );
            }
        }
    }
    for (k, n) in tally {
        println!("{n:7} {k}");
    }
    println!("bad {bad} of {n}");
}
