//! Review of PR 11968, claim 6: a cone's long sections beside the body.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use geom::{Cone, ConeSlope, Frame, Surface};
use geom_brep::{PlaneConeSection, Reach, implicit_residual, plane_cone_section};
use geom_core::{Band, Point3, Tol, Vec3};
fn main() {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut u = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    let (mut n, mut worst, mut longest) = (0, (0.0f64, String::new()), 0.0f64);
    let mut other = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..4000 {
        let t = |x: f64, y: f64, z: f64| Vec3::new(x / 3.0, y / 3.0, z / 3.0);
        let (axis, x) = if i % 2 == 0 {
            (t(2.0, 2.0, 1.0), t(1.0, -2.0, 2.0))
        } else {
            (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0))
        };
        let y = axis.cross(x);
        let half = 0.02 + 1.3 * u();
        let apex = Point3::new(-0.5, 4.0, 1.25);
        let cone = Surface::Cone(Cone::at_apex(
            Frame::new(apex, axis, x),
            ConeSlope::fixture_half_angle(half),
        ));
        // The plane short of a ruling's direction by `d`, through a point of the wall.
        let d = 10f64.powf(-5.0 + 4.5 * u());
        let az = 6.3 * u();
        let out = x * az.cos() + y * az.sin();
        let along = axis * (half + d).cos() + out * (half + d).sin();
        let normal = along.cross(y * az.cos() - x * az.sin()).normalize()
            * if u() < 0.5 { 1.0 } else { -1.0 };
        let q = apex
            + (axis * half.cos() + (x * (az + 0.4).cos() + y * (az + 0.4).sin()) * half.sin())
                * (0.3 + 2.0 * u());
        let plane = Surface::Plane {
            frame: Frame::new(q, normal, along),
        };
        let band = Band::linear(Tol::witness()).unwrap();
        match plane_cone_section(&plane, &cone, &Reach::fixture(q, 2.0), band) {
            Ok(PlaneConeSection::TiltedEllipse(c)) => {
                let (a, b) = c.conic().unwrap().semi_axes();
                n += 1;
                longest = longest.max(a);
                // The parameter nearest `q`, by a search, then its arc within a metre.
                let far = |t: f64| (c.eval(t) - q).norm();
                let mut at = (0..4000)
                    .map(|i| f64::from(i) * 0.0015707963)
                    .min_by(|s, t| far(*s).total_cmp(&far(*t)))
                    .unwrap();
                let mut h = 0.0016;
                while h > 1e-14 {
                    at = [at - h, at, at + h]
                        .into_iter()
                        .min_by(|s, t| far(*s).total_cmp(&far(*t)))
                        .unwrap();
                    h *= 0.6;
                }
                for k in -10..=10 {
                    let p = c.eval(at + f64::from(k) * 0.1 / a.max(b));
                    if (p - q).norm() > 2.0 {
                        continue;
                    }
                    let off = implicit_residual(&plane, p)
                        .abs()
                        .max(implicit_residual(&cone, p).abs());
                    if off > worst.0 {
                        worst = (
                            off,
                            format!("half {half} short by {d:e}, major {a:e}, minor {b:e}"),
                        );
                    }
                }
            }
            o => {
                *other
                    .entry(format!("{o:?}").chars().take(24).collect())
                    .or_default() += 1
            }
        }
    }
    println!(
        "{n} ellipses, longest semi-axis {longest:e} m; worst off either surface within 1 m of the body {:e}: {}",
        worst.0, worst.1
    );
    println!("others {other:?}");
}
