//! REVIEW-9238 r2 probe (reviewer scratch): certificates of minted cone-section images
//! against an exact oracle; channel kinds at Interval.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::{Channel, FocalImage, Pcurve, PcurveCache, chart_pcurve};
use geom::{Conic, Curve3, Surface};
use geom_core::predicate::Band;
use geom_core::tolerance::Tol;
use geom_core::{Point3, Vec3};
use std::f64::consts::PI;
use std::io::Write;
use test_utils::fuzz;

fn band() -> Band { Band::linear(Tol::witness()).unwrap() }
fn h(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn hv(v: [f64; 3]) -> String { format!("{},{},{}", h(v[0]), h(v[1]), h(v[2])) }

struct Case<'a> { id: String, tag: String, apex: Point3<f64>, alpha: f64, cone: &'a Surface<f64>, curve: &'a Curve3<f64>, image: FocalImage<f64>, span: (f64, f64) }

fn dump(out: &mut impl Write, c: &Case<'_>, verdict: &str) {
    let Curve3::Ellipse(e) = c.curve else { panic!() };
    let (s, u, v, (a, b), phase) = e.review_raw();
    let (held, (c0, s0)) = match phase { None => (0, (0.0, 0.0)), Some(p) => (1, p) };
    let Channel::Along(f) = c.image.second else { panic!("minted Along") };
    let ((hh, p, q), ph) = f.review_first();
    let (fh, (fc, fs)) = match ph { None => (0, (0.0, 0.0)), Some(p) => (1, p) };
    let second = format!("A,{},{},{},{fh},{},{}", h(hh), h(p), h(q), h(fc), h(fs));
    let env = verdict.strip_prefix("cert:").map(|x| x.to_string()).unwrap_or_else(|| h(0.0));
    writeln!(out, "CASE id={} tag={} apex={} alpha={} S={} U={} V={} ab={},{} held={held} ph={},{} u0={} t0={} beta={} sense={} second={second} span={},{} env={env} own={env} mean={env} envq={env} verdict={verdict}",
        c.id, c.tag, hv([c.apex.x, c.apex.y, c.apex.z]), h(c.alpha), hv([s.x, s.y, s.z]), hv([u.x, u.y, u.z]), hv([v.x, v.y, v.z]), h(a), h(b), h(c0), h(s0),
        h(c.image.u0), h(c.image.t0), h(c.image.beta), h(c.image.sense), h(c.span.0), h(c.span.1)).unwrap();
}

fn verdict(c: &Case<'_>) -> String {
    let (t0, t1) = c.span;
    match PcurveCache::certify(Pcurve::FocalSection(c.image), t0, t1, c.curve, c.cone, band()) {
        Ok(cert) => format!("cert:{}", h(cert.certificate().envelope)),
        Err(r) => {
            let s = format!("{r:?}");
            let head: String = s
                .chars()
                .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
                .collect();
            let check = s
                .find("check: ")
                .map(|i| {
                    s[i + 7..]
                        .chars()
                        .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
                        .collect::<String>()
                })
                .unwrap_or_default();
            format!("{head}/{check}")
        }
    }
}

/// A section of the cone (axis z, seam x, apex given) by the plane
/// tilted `delta` off the opposite generator at azimuth `phi`, through
/// the generator's point at slant `slant`.
fn section(
    apex: Point3<f64>,
    alpha: f64,
    delta: f64,
    phi: f64,
    slant: f64,
) -> Option<(Surface<f64>, Curve3<f64>, Point3<f64>)> {
    let cone = Surface::Cone {
        frame: geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let rho = Vec3::new(phi.cos(), phi.sin(), 0.0);
    let tan = Vec3::new(-phi.sin(), phi.cos(), 0.0);
    let q = apex + (rho * alpha.sin() + Vec3::unit_z() * alpha.cos()) * slant;
    let n = rho * (alpha + delta).cos() + Vec3::unit_z() * (alpha + delta).sin();
    let plane = Surface::Plane {
        frame: geom::Frame::new(q, n, tan),
    };
    let reach = crate::Reach::fixture(q, 4.0);
    match crate::intersect::plane_cone_section(&plane, &cone, &reach, band()) {
        Ok(crate::intersect::PlaneConeSection::TiltedEllipse(e)) => Some((cone, e, q)),
        _ => None,
    }
}

fn out_file(name: &str) -> std::fs::File {
    let dir = std::env::var("REVIEW_OUT").unwrap_or_else(|_| "/tmp".into());
    let eps = band().zero();
    std::fs::File::create(format!("{dir}/{name}_{eps:e}.txt")).unwrap()
}


fn hunt(name: &str, far_set: &[f64], dlo: f64, dhi: f64) {
    let mut out = out_file(name);
    let mut s = fuzz::start(name);
    let n: usize = std::env::var("REVIEW_N").ok().and_then(|x| x.parse().ok()).unwrap_or(400);
    let (mut made, mut trial, mut certs) = (0, 0, 0);
    while made < n && trial < 50 * n {
        trial += 1;
        let alpha = if s.below(2) == 0 { 0.5 } else { s.range(0.1, 1.4) };
        let far = far_set[s.below(far_set.len())];
        let dir = Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0));
        let apex = Point3::new(dir.x * far, dir.y * far, 1.0 + dir.z * far);
        let delta = s.log_uniform(dlo, dhi);
        // phi within the principal window's near side, so the unplaced image is the placed one.
        let phi = if s.below(2) == 0 { 0.0 } else { s.range(-0.9, PI - 0.1) };
        let slant = s.log_uniform(0.3, 3.0);
        let Some((cone, curve, q)) = section(apex, alpha, delta, phi, slant) else { continue };
        let Curve3::Ellipse(e) = &curve else { panic!() };
        let (a, b) = e.semi_axes();
        let t = e.param_in(q, (-3.0, 3.0));
        let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else { continue };
        made += 1;
        let small = b.min(a);
        let r = s.log_uniform(0.05, 5.0) / small;
        let span = if s.below(2) == 0 { (t - r, t + r) } else { (t - r * s.unit(), t + r) };
        let c = Case { id: format!("N{trial}"), tag: format!("minted|far={far:e}|delta={delta:.2e}|a={a:.2e}|b={b:.2e}"), apex, alpha, cone: &cone, curve: &curve, image, span };
        let v = verdict(&c);
        if !v.starts_with("cert") { continue; }
        certs += 1;
        // keep the certificates whose own envelope stands past a third of the band: the rest are far under.
        let env = f64::from_bits(u64::from_str_radix(&v[5..], 16).unwrap());
        if std::env::var("REVIEW_ALL").is_err() && env < 0.2 * band().zero() { continue; }
        dump(&mut out, &c, &v);
    }
    writeln!(out, "TOTAL made={made} certs={certs}").unwrap();
}

#[test]
#[ignore = "review probe"]
fn zz_r2_near_parabola() { hunt("r2near", &[0.0, 0.0, 0.0, 1.0, 30.0, 1e3], 1e-10, 1e-5); }

#[test]
#[ignore = "review probe"]
fn zz_r2_far_centre() { hunt("r2far", &[1e3, 1e4, 1e5, 1e6], 1e-10, 1e-1); }

#[test]
#[ignore = "review probe"]
fn zz_r2_wide() { hunt("r2wide", &[0.0, 1.0, 30.0, 1e3], 1e-10, 0.9); }

/// An Angle image and a Free slant on a cone, at f64 and at Interval.
#[test]
#[ignore = "review probe"]
fn zz_r2_kinds() {
    let apex = Point3::new(0.0, 0.0, 1.0);
    let (cone, curve, q) = section(apex, 0.5, 0.4, 0.0, 1.0).unwrap();
    let Curve3::Ellipse(e) = &curve else { panic!() };
    let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else { panic!() };
    let t = e.param_in(q, (-3.0, 3.0));
    let span = (t - 0.3, t + 0.3);
    #[allow(clippy::disallowed_methods)]
    let [c, a, b, l] = image.second.coefficients();
    let Channel::Along(f) = image.second else { panic!() };
    let kinds = [
        ("minted", image.second),
        ("free", Channel::Free { c, a, b, l }),
        ("angle", Channel::Angle { phase: c, winding: 1 }),
        ("angle0", Channel::Angle { phase: c, winding: 0 }),
        ("deg2", Channel::Along(f.sum(&f.square().scaled(1e-12)))),
    ];
    let iv = <geom_core::Interval as geom_core::Real>::from_f64;
    let embed = geom_core::lift::Embed;
    for (name, second) in kinds {
        let img = FocalImage { second, ..image };
        let f64v = match PcurveCache::certify(Pcurve::FocalSection(img), span.0, span.1, &curve, &cone, band()) {
            Ok(c) => format!("CERTIFIED {:e}", c.certificate().envelope),
            Err(e) => format!("{e:?}").chars().take(230).collect(),
        };
        let ivv = match PcurveCache::certify(Pcurve::FocalSection(img).map_scalar(embed), iv(span.0), iv(span.1), &curve.map_scalar(embed), &cone.map_scalar(embed), band()) {
            Ok(c) => format!("CERTIFIED {:e}", geom_core::Bounds::hi(c.certificate().envelope)),
            Err(e) => format!("{e:?}").chars().take(230).collect(),
        };
        println!("KIND {name}\n   f64: {f64v}\n   Interval: {ivv}");
    }
}
