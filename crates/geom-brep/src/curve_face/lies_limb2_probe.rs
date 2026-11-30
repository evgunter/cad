//! **Evidence, not a gate: the pose's `Lies` rungs against C2's limb 2**
//! (`work/splice/the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice.md`).
//! Each row prints, it asserts nothing, so every test here is ignored.
//! Run one with
//! `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p geom-brep --lib lies_limb2_probe --run-ignored only --no-capture`
//! (and again at the default ε).
//!
//! - `rings`: the designers' probe (rings 5 and 1.1, tube 0.06, and a
//!   2 / 0.7 control): a meridian against torus, sphere and cylinder, a
//!   Villarceau circle against its torus and its bitangent plane, a
//!   coaxial latitude, and a meridian lifted `1e-7` and `100ε`; the pose,
//!   and limb 2 (the face locus, as the tangent witness reads it) at
//!   `f64` and at `Interval`, timed.
//! - `rungs`: every closed-form rung that answers `Lies`, on a lying pose
//!   at nine placements and scales, beside limb 2 on the carrier locus
//!   (its composite alone: the line-against-plane end reading, which only
//!   refines a stall, is private to `edge_nurbs`).
//! - `cost`: the pose against limb 2's miss on carriers that cross or
//!   clear a torus.

#![allow(clippy::unwrap_used, clippy::print_stdout)]
use crate::curve_pair::Span;
use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Vec3};

fn fr(o: Point3<f64>, a: Vec3<f64>, u: Vec3<f64>) -> geom::Frame<f64> {
    geom::Frame::new(o, a, u)
}
fn torus(big: f64, small: f64) -> Surface<f64> {
    Surface::Torus {
        frame: fr(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        major_radius: big,
        minor_radius: small,
    }
}
fn cases(big: f64, small: f64) -> Vec<(String, Curve3<f64>, Surface<f64>)> {
    let mut v = Vec::new();
    let meridian = |lift: f64| {
        Curve3::circle(
            Point3::new(big, 0.0, 0.0),
            Vec3::unit_y(),
            small + lift,
            Vec3::unit_x(),
        )
    };
    let ball = Surface::Sphere {
        frame: fr(Point3::new(big, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
        radius: small,
    };
    let cyl = Surface::Cylinder {
        frame: fr(Point3::new(big, 0.0, 0.0), Vec3::unit_y(), Vec3::unit_x()),
        radius: small,
    };
    let tilt = (small / big).asin();
    let m = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
    let u = Vec3::new(tilt.cos(), 0.0, tilt.sin());
    let bit = Surface::Plane {
        frame: fr(Point3::origin(), m, u),
    };
    let vill = Curve3::circle(Point3::new(0.0, small, 0.0), m, big, u);
    let coax = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::unit_z(),
        big + small,
        Vec3::unit_x(),
    );
    let tag = format!("R{big} r{small}");
    v.push((
        format!("{tag} meridian/torus"),
        meridian(0.0),
        torus(big, small),
    ));
    v.push((format!("{tag} meridian/sphere"), meridian(0.0), ball));
    v.push((format!("{tag} meridian/cylinder"), meridian(0.0), cyl));
    v.push((
        format!("{tag} villarceau/torus"),
        vill.clone(),
        torus(big, small),
    ));
    v.push((format!("{tag} villarceau/plane"), vill, bit));
    v.push((format!("{tag} coaxial/torus"), coax, torus(big, small)));
    v.push((
        format!("{tag} meridian+1e-7/torus"),
        meridian(1e-7),
        torus(big, small),
    ));
    v.push((
        format!("{tag} meridian+100eps/torus"),
        meridian(100.0 * geom_core::Tol::witness().get().eps),
        torus(big, small),
    ));
    v
}

#[test]
#[ignore = "evidence: prints, asserts nothing"]
fn rings() {
    let eps = geom_core::Tol::witness().get().eps;
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    for (big, small) in [(5.0, 0.06), (1.1, 0.06), (2.0, 0.7)] {
        for (label, c, s) in cases(big, small) {
            let params = (0.0, core::f64::consts::TAU);
            let p = super::pose(&Span::new(&c, params), &s, band);
            let pose = match &p {
                Ok(p) => {
                    format!("{:?}", core::mem::discriminant(p))
                        .replace("Discriminant", "")
                        .to_string()
                        + match p {
                            super::Pose::Lies => " Lies",
                            super::Pose::Apart => " Apart",
                            _ => " other",
                        }
                }
                Err(u) => format!("{:?}", u.why).chars().take(60).collect(),
            };
            let t0 = std::time::Instant::now();
            let l2 = crate::edge_nurbs::tangent_witness_limb(&c, params, &s, band);
            let dt = t0.elapsed().as_micros();
            let ci = c.map_scalar(<geom_core::Interval as geom_core::Real>::from_f64);
            let si = s.map_scalar(<geom_core::Interval as geom_core::Real>::from_f64);
            let pi = (
                <geom_core::Interval as geom_core::Real>::from_f64(0.0),
                <geom_core::Interval as geom_core::Real>::from_f64(core::f64::consts::TAU),
            );
            let t1 = std::time::Instant::now();
            let li = crate::edge_nurbs::tangent_witness_limb(&ci, pi, &si, band);
            let dti = t1.elapsed().as_micros();
            let lis = match &li {
                Ok(()) => "Ok".to_string(),
                Err(e) => format!("{e:?}").chars().take(70).collect(),
            };
            let l2s = match &l2 {
                Ok(()) => "Ok".to_string(),
                Err(e) => format!("{e:?}").chars().take(110).collect(),
            };
            println!(
                "PROBE eps={eps:e} {label:32} pose={pose:40} limb2={l2s} {dt}us  interval={lis} {dti}us"
            );
        }
    }
}

#[test]
#[ignore = "evidence: prints, asserts nothing"]
fn cost() {
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    let eps = geom_core::Tol::witness().get().eps;
    let t = torus(2.0, 0.7);
    let mut v: Vec<(String, Curve3<f64>, Surface<f64>)> = Vec::new();
    for (k, tilt) in [0.3f64, 0.7, 1.1].iter().enumerate() {
        let a = Vec3::new(tilt.sin(), 0.0, tilt.cos());
        v.push((
            format!("crossing circle {k}"),
            Curve3::circle(Point3::new(1.5, 0.2, 0.1), a, 0.9, Vec3::unit_y()),
            t.clone(),
        ));
    }
    v.push((
        "crossing ellipse".into(),
        Curve3::Ellipse(geom::Ellipse::new(
            fr(
                Point3::new(1.9, 0.1, 0.0),
                Vec3::new(0.2, 0.3, 0.9).normalize(),
                Vec3::unit_x(),
            ),
            1.3,
            0.4,
        )),
        t.clone(),
    ));
    v.push((
        "far circle".into(),
        Curve3::circle(
            Point3::new(1.0, 1.0, 1.0),
            Vec3::unit_x(),
            0.3,
            Vec3::unit_y(),
        ),
        t.clone(),
    ));
    for (label, c, s) in v {
        let params = (0.0, core::f64::consts::TAU);
        let t0 = std::time::Instant::now();
        let p = super::pose(&Span::new(&c, params), &s, band);
        let dp = t0.elapsed().as_micros();
        let t1 = std::time::Instant::now();
        let l2 = crate::edge_nurbs::tangent_witness_limb(&c, params, &s, band);
        let dl = t1.elapsed().as_micros();
        let ps: String = match &p {
            Ok(super::Pose::Isolated(_)) => "Isolated".into(),
            Ok(super::Pose::Apart) => "Apart".into(),
            Ok(_) => "other".into(),
            Err(u) => format!("{:?}", u.why).chars().take(40).collect(),
        };
        let ls: String = match &l2 {
            Ok(()) => "Ok".into(),
            Err(e) => format!("{e:?}").chars().take(40).collect(),
        };
        println!("COST eps={eps:e} {label:20} pose={ps:12} {dp}us limb2={ls} {dl}us");
    }
}

/// Limb 2's verdict on the carrier locus, its variant's name alone.
macro_rules! limb2_word {
    ($c:expr, $p:expr, $s:expr, $band:expr) => {
        match crate::edge_nurbs::limb2(
            $c,
            $p,
            $s,
            crate::pcurve_cache::limb2_offset_sup(
                $c,
                $p,
                $s,
                crate::pcurve_cache::Limb2Locus::Carrier,
                $band,
            ),
            None,
            $band,
        ) {
            Ok(()) => String::from("Ok"),
            Err(e) => format!("{e:?}")
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string(),
        }
    };
}

/// A labelled carrier, surface and span.
type Row = (&'static str, Curve3<f64>, Surface<f64>, (f64, f64));

/// Every closed-form Lies rung's lying pose, at `o` and scale `k`.
fn lying(o: Vec3<f64>, k: f64, thin: f64) -> Vec<Row> {
    let at = |x: f64, y: f64, z: f64| Point3::new(x, y, z) + o;
    let tau = (0.0, core::f64::consts::TAU);
    let tilt = Vec3::new(0.3, -0.4, 0.866).normalize();
    let side = Vec3::unit_x().cross(tilt).normalize();
    let plane = Surface::Plane {
        frame: fr(at(0.1, 0.2, 0.3), tilt, side),
    };
    let (big, small) = (k, k * thin);
    let tr = Surface::Torus {
        frame: fr(at(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        major_radius: big,
        minor_radius: small,
    };
    let vt = (small / big).asin();
    let m = Vec3::new(-vt.sin(), 0.0, vt.cos());
    let u = Vec3::new(vt.cos(), 0.0, vt.sin());
    let half = 0.35f64;
    let cone = Surface::Cone {
        frame: fr(at(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: half,
    };
    let gn = Vec3::new(half.sin(), 0.0, half.cos());
    let cyl = Surface::Cylinder {
        frame: fr(at(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: k * thin,
    };
    let sph = Surface::Sphere {
        frame: fr(at(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: k,
    };
    // an oblique section of the cylinder: an ellipse
    let n = Vec3::new(0.0, 0.5f64.sin(), 0.5f64.cos());
    let ell = geom::Ellipse::new(
        fr(at(0.0, 0.0, 0.0), n, Vec3::unit_y().cross(n).normalize()),
        k * thin,
        k * thin / 0.5f64.cos(),
    );
    vec![
        (
            "plane x line",
            Curve3::line(at(0.1, 0.2, 0.3), geom_core::UnitVec3::squared(side)),
            plane.clone(),
            (-k, k),
        ),
        (
            "plane x circle",
            Curve3::circle(at(0.1, 0.2, 0.3) + side * k, tilt, k, side),
            plane.clone(),
            tau,
        ),
        (
            "cyl x ruling",
            Curve3::line(
                at(k * thin, 0.0, 0.0),
                geom_core::UnitVec3::squared(Vec3::unit_z()),
            ),
            cyl.clone(),
            (-k, k),
        ),
        (
            "cyl x rim",
            Curve3::circle(
                at(0.0, 0.0, 0.4 * k),
                Vec3::unit_z(),
                k * thin,
                Vec3::unit_x(),
            ),
            cyl.clone(),
            tau,
        ),
        ("cyl x oblique ellipse", Curve3::Ellipse(ell), cyl, tau),
        (
            "cone x generator",
            Curve3::line(
                at(0.0, 0.0, 0.0) + gn * (0.2 * k),
                geom_core::UnitVec3::squared(gn),
            ),
            cone.clone(),
            (0.0, k),
        ),
        (
            "cone x rim",
            Curve3::circle(
                at(0.0, 0.0, k),
                Vec3::unit_z(),
                k * half.tan(),
                Vec3::unit_x(),
            ),
            cone,
            tau,
        ),
        (
            "sphere x small circle",
            Curve3::circle(
                at(0.0, 0.0, 0.6 * k),
                Vec3::unit_z(),
                0.8 * k,
                Vec3::unit_x(),
            ),
            sph.clone(),
            tau,
        ),
        (
            "sphere x tilted great",
            Curve3::circle(at(0.0, 0.0, 0.0), tilt, k, side),
            sph,
            tau,
        ),
        (
            "torus x coaxial",
            Curve3::circle(at(0.0, 0.0, small), Vec3::unit_z(), big, Vec3::unit_x()),
            tr.clone(),
            tau,
        ),
        (
            "torus x meridian",
            Curve3::circle(at(big, 0.0, 0.0), Vec3::unit_y(), small, Vec3::unit_x()),
            tr.clone(),
            tau,
        ),
        (
            "torus x villarceau",
            Curve3::circle(at(0.0, small, 0.0), m, big, u),
            tr,
            tau,
        ),
    ]
}

#[test]
#[ignore = "evidence: prints, asserts nothing"]
fn rungs() {
    let band = Band::linear(geom_core::Tol::witness()).unwrap();
    let eps = geom_core::Tol::witness().get().eps;
    let iv = <geom_core::Interval as geom_core::Real>::from_f64;
    for (tag, o, k, thin) in [
        ("unit", Vec3::new(0.0, 0.0, 0.0), 1.0, 0.3),
        ("far", Vec3::new(600.0, -400.0, 300.0), 1.0, 0.3),
        ("thin", Vec3::new(0.0, 0.0, 0.0), 5.0, 0.012),
        ("big", Vec3::new(0.0, 0.0, 0.0), 200.0, 0.3),
        ("small", Vec3::new(0.0, 0.0, 0.0), 0.003, 0.3),
        ("edge", Vec3::new(900.0, -900.0, 900.0), 90.0, 0.3),
        ("edgeb", Vec3::new(500.0, -500.0, 500.0), 450.0, 0.3),
        ("edget", Vec3::new(700.0, 700.0, -700.0), 200.0, 0.005),
        ("tiny", Vec3::new(3.0, 2.0, 1.0), 2e-5, 0.3),
    ] {
        for (label, c, s, p) in lying(o, k, thin) {
            let pose = match super::pose(&Span::new(&c, p), &s, band) {
                Ok(super::Pose::Lies) => "Lies".to_string(),
                Ok(super::Pose::Apart) => "Apart".to_string(),
                Ok(_) => "other".to_string(),
                Err(u) => format!("{:?}", u.why).chars().take(28).collect(),
            };
            let ci = c.map_scalar(iv);
            let si = s.map_scalar(iv);
            let posei = match super::pose(&Span::new(&ci, (iv(p.0), iv(p.1))), &si, band) {
                Ok(super::Pose::Lies) => "Lies".to_string(),
                Ok(_) => "other".to_string(),
                Err(u) => format!("{:?}", u.why).chars().take(28).collect(),
            };
            println!(
                "RUNG eps={eps:e} {tag:5} {label:22} pose={pose:28} limb2={:12} | I pose={posei:28} limb2={}",
                limb2_word!(&c, p, &s, band),
                limb2_word!(&ci, (iv(p.0), iv(p.1)), &si, band)
            );
        }
    }
}
