//! Reviewer's battery (not committed): bodies read from the file
//! `REVIEW_BODIES`, one verdict per body written to `REVIEW_OUT`.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::unwrap_used, clippy::panic, clippy::expect_used)]

use geom::{Frame, Surface};
use geom_brep::intersect::{
    plane_cone_section, plane_plane_section, plane_sphere_section, plane_torus_section,
};
use geom_brep::{PlaneSite, plane_cylinder_section};
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, Tol, Vec3};
use std::fmt::Write as _;

fn site(q: Point3<f64>, n: Vec3<f64>) -> PlaneSite<f64> {
    PlaneSite::new(q, n)
}

fn verdict<S: core::fmt::Debug>(got: &Result<S, geom_brep::SectionError>) -> (String, String) {
    let full = format!("{got:?}").replace('\n', " ").replace('\t', " ");
    let short = match got {
        Ok(s) => {
            let d = format!("{s:?}");
            d.split(|c: char| c == '(' || c == ' ' || c == '{').next().unwrap().to_owned()
        }
        Err(geom_brep::SectionError::Escalated(d)) => {
            format!("Escalated:{}:{:e}", d.predicate.unwrap_or("?"), d.margin)
        }
        Err(e) => {
            let d = format!("{e:?}");
            format!("Err:{}", d.split(|c: char| c == '(' || c == ' ' || c == '{').next().unwrap())
        }
    };
    (short, full)
}

fn hx(v: &[f64]) -> String {
    v.iter().map(|x| format!("{:016x}", x.to_bits())).collect::<Vec<_>>().join(",")
}

#[test]
fn review_battery() {
    let Some(path) = std::env::var_os("REVIEW_BODIES") else {
        return;
    };
    let out_path = std::env::var_os("REVIEW_OUT").expect("REVIEW_OUT");
    let text = std::fs::read_to_string(path).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        let mut it = line.split_whitespace();
        let (Some(id), Some(kind)) = (it.next(), it.next()) else { continue };
        let x: Vec<f64> = it.map(|h| f64::from_bits(u64::from_str_radix(h, 16).unwrap())).collect();
        let p = |i: usize| Point3::new(x[i], x[i + 1], x[i + 2]);
        let v = |i: usize| Vec3::new(x[i], x[i + 1], x[i + 2]);
        let eps = x[0];
        let band = Band::new(eps, 10.0 * eps).unwrap();
        // x[1..4] = q, x[4..7] = n
        let (q, n) = (p(1), v(4));
        let got = std::panic::catch_unwind(|| match kind {
            "cone" => {
                // apex 7, axis 10, radial 13, alpha 16, at 17, lever 20
                let frame = Frame::new(p(7), v(10), v(13));
                let cone = Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(x[16]) };
                let reach = geom_brep::Reach::fixture(p(17), x[20]);
                let (s, f) = verdict(&plane_cone_section(&site(q, n), &cone, &reach, band));
                let (o, a) = (frame.origin(), frame.axis());
                (s, f, hx(&[o.x, o.y, o.z, a.x, a.y, a.z]))
            }
            "sphere" => {
                // centre 7, axis 10, radial 13, r 16
                let frame = Frame::new(p(7), v(10), v(13));
                let s = Surface::Sphere { frame, radius: geom::Radius::fixture_at(x[16], Tol::witness()) };
                let (s, f) = verdict(&plane_sphere_section(&site(q, n), &s, band));
                let o = frame.origin();
                (s, f, hx(&[o.x, o.y, o.z]))
            }
            "cyl" => {
                // origin 7, axis 10, radial 13, r 16, at 17, lever 20
                let frame = Frame::new(p(7), v(10), v(13));
                let c = Surface::Cylinder { frame, radius: geom::Radius::fixture_at(x[16], Tol::witness()) };
                let reach = geom_brep::Reach::fixture(p(17), x[20]);
                let (s, f) = verdict(&plane_cylinder_section(&site(q, n), &c, &reach, band));
                let (o, a) = (frame.origin(), frame.axis());
                (s, f, hx(&[o.x, o.y, o.z, a.x, a.y, a.z]))
            }
            "torus" => {
                // centre 7, axis 10, radial 13, R 16, r 17, lever 18
                let frame = Frame::new(p(7), v(10), v(13));
                let t = Surface::Torus { frame, ring: geom::RingTorus::fixture_at(x[16], x[17], Tol::witness()) };
                let (s, f) = verdict(&plane_torus_section(&site(q, n), &t, fixture_lever(x[18]), band));
                let (o, a) = (frame.origin(), frame.axis());
                (s, f, hx(&[o.x, o.y, o.z, a.x, a.y, a.z]))
            }
            "pp" => {
                // u1 7, q2 10, n2 13, u2 16, at 19, lever 22
                let fa = Frame::new(q, n, v(7));
                let fb = Frame::new(p(10), v(13), v(16));
                let (s, f) = verdict(&plane_plane_section(
                    &Surface::Plane { frame: fa },
                    &Surface::Plane { frame: fb },
                    fixture_lever(x[22]),
                    p(19),
                    band,
                ));
                let (o1, a1, o2, a2) = (fa.origin(), fa.axis(), fb.origin(), fb.axis());
                (s, f, hx(&[o1.x, o1.y, o1.z, a1.x, a1.y, a1.z, o2.x, o2.y, o2.z, a2.x, a2.y, a2.z]))
            }
            other => panic!("kind {other}"),
        });
        match got {
            Ok((s, f, stored)) => {
                let _ = writeln!(out, "{id}\t{kind}\t{s}\t{stored}\t{f}");
            }
            Err(_) => {
                let _ = writeln!(out, "{id}\t{kind}\tPANIC\t\t");
            }
        }
    }
    std::fs::write(out_path, out).unwrap();
}
