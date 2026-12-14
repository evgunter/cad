//! REVIEW-9238 probe (reviewer scratch, not a suite row): the cone arm of
//! `focal_section_envelope` against an exact oracle. Each case is dumped
//! with every double as its bits; `oracle.py` reads them at 50 digits.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    Channel, FocalImage, Pcurve, PcurveCache, REVIEW_PICK, carrier_harmonic, chart_pcurve,
    focal_section_envelope,
};
use geom::{Conic, Curve3, Surface};
use geom_core::predicate::Band;
use geom_core::tolerance::Tol;
use geom_core::{Point3, Vec3};
use std::f64::consts::PI;
use std::io::Write;
use test_utils::fuzz;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn h(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn hv(v: [f64; 3]) -> String {
    format!("{},{},{}", h(v[0]), h(v[1]), h(v[2]))
}

struct Case<'a> {
    id: String,
    tag: String,
    apex: Point3<f64>,
    alpha: f64,
    cone: &'a Surface<f64>,
    curve: &'a Curve3<f64>,
    image: FocalImage<f64>,
    span: (f64, f64),
}

fn envelopes(c: &Case<'_>) -> [f64; 4] {
    let stored = Pcurve::FocalSection(c.image);
    let (t0, t1) = c.span;
    let v_sup = stored.chart_box(t0, t1).v_reach();
    let form = carrier_harmonic(c.curve).unwrap();
    [0u8, 1, 2, 4].map(|pick| {
        REVIEW_PICK.with(|p| p.set(pick));
        let e = focal_section_envelope(&c.image, (c.curve, form), c.cone, v_sup, (t0, t1));
        REVIEW_PICK.with(|p| p.set(0));
        e
    })
}

fn dump(out: &mut impl Write, c: &Case<'_>, verdict: &str) {
    let Curve3::Ellipse(e) = c.curve else {
        panic!("an ellipse")
    };
    let (s, u, v, (a, b), phase) = e.review_raw();
    let (held, (c0, s0)) = match phase {
        None => (0, (0.0, 0.0)),
        Some(p) => (1, p),
    };
    let second = match c.image.second {
        Channel::Along(f) => {
            let ((hh, p, q), ph) = f.review_first();
            let (fh, (fc, fs)) = match ph {
                None => (0, (0.0, 0.0)),
                Some(p) => (1, p),
            };
            format!("A,{},{},{},{fh},{},{}", h(hh), h(p), h(q), h(fc), h(fs))
        }
        Channel::Free { c, a, b, l } => format!("F,{},{},{},{}", h(c), h(a), h(b), h(l)),
        Channel::Angle { .. } => panic!("no angle"),
    };
    let [env, own, mean, envq] = envelopes(c);
    writeln!(
        out,
        "CASE id={} tag={} apex={} alpha={} S={} U={} V={} ab={},{} held={held} ph={},{} u0={} t0={} beta={} sense={} second={second} span={},{} env={} own={} mean={} envq={} verdict={verdict}",
        c.id,
        c.tag,
        hv([c.apex.x, c.apex.y, c.apex.z]),
        h(c.alpha),
        hv([s.x, s.y, s.z]),
        hv([u.x, u.y, u.z]),
        hv([v.x, v.y, v.z]),
        h(a),
        h(b),
        h(c0),
        h(s0),
        h(c.image.u0),
        h(c.image.t0),
        h(c.image.beta),
        h(c.image.sense),
        h(c.span.0),
        h(c.span.1),
        h(env),
        h(own),
        h(mean),
        h(envq),
    )
    .unwrap();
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

fn free_of(ch: Channel<f64>) -> Channel<f64> {
    #[allow(clippy::disallowed_methods)]
    let [c, a, b, l] = ch.coefficients();
    Channel::Free { c, a, b, l }
}

/// The lane's ladder, at every offset, plus variants of the image.
#[test]
#[ignore = "review probe"]
fn zz_review_ladder() {
    let mut out = out_file("ladder");
    let alpha = 0.5_f64;
    for far in [0.0_f64, 1e3, 1e6, 1e9] {
        for delta in [
            1e-1_f64, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9, 1e-10,
        ] {
            let apex = Point3::new(far, 0.7 * far, 1.0 - 0.3 * far);
            let Some((cone, curve, q)) = section(apex, alpha, delta, 0.0, 1.0) else {
                continue;
            };
            let Curve3::Ellipse(e) = &curve else { panic!() };
            let (a, b) = e.semi_axes();
            let t = e.param_in(q, (-3.0, 3.0));
            let half = 0.5 / b.min(a);
            let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else {
                writeln!(out, "NOIMAGE far={far:e} delta={delta:e}").unwrap();
                continue;
            };
            for (k, img) in [image, FocalImage { second: free_of(image.second), ..image }]
                .into_iter()
                .enumerate()
            {
                let c = Case {
                    id: format!("L{far:e}_{delta:e}_{k}"),
                    tag: format!("ladder{k}"),
                    apex,
                    alpha,
                    cone: &cone,
                    curve: &curve,
                    image: img,
                    span: (t - half, t + half),
                };
                let v = verdict(&c);
                dump(&mut out, &c, &v);
            }
        }
    }
}

/// The fuzz: production sections at every size and offset, the image as
/// minted and moved in each of its numbers, both spellings of the slant.
#[test]
#[ignore = "review probe"]
fn zz_review_fuzz() {
    let mut out = out_file("fuzz");
    let mut s = fuzz::start("review_9238::fuzz");
    let n: usize = std::env::var("REVIEW_N").ok().and_then(|x| x.parse().ok()).unwrap_or(400);
    let mut made = 0;
    let mut trial = 0;
    while made < n {
        trial += 1;
        let far = [0.0, 0.0, 1.0, 1e3, 1e6, 1e9][s.below(6)];
        let dir = Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0));
        let alpha = if s.below(3) == 0 { 0.5 } else { s.range(0.05, 1.45) };
        let apex = Point3::new(dir.x * far, dir.y * far, 1.0 + dir.z * far);
        let delta = s.log_uniform(1e-10, 0.9 * (PI / 2.0 - alpha));
        let phi = if s.below(3) == 0 { 0.0 } else { s.range(-PI, PI) };
        let slant = s.log_uniform(0.2, 5.0) * if s.below(4) == 0 { -1.0 } else { 1.0 };
        let Some((cone, curve, q)) = section(apex, alpha, delta, phi, slant) else {
            continue;
        };
        let Curve3::Ellipse(e) = &curve else { panic!() };
        let (a, b) = e.semi_axes();
        let t = e.param_in(q, (-3.0, 3.0));
        let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else {
            writeln!(out, "NOIMAGE trial={trial} far={far:e} delta={delta:e} alpha={alpha}").unwrap();
            continue;
        };
        made += 1;
        let small = b.min(a);
        let span = match s.below(5) {
            0 => (t - 0.5 / small, t + 0.5 / small),
            1 => {
                let r = (s.log_uniform(1e-3, 50.0) / small).min(PI);
                (t - r, t + r * s.range(0.0, 1.0))
            }
            2 => {
                let x = s.range(-3.0, 3.0) * s.unit();
                let w = s.log_uniform(1e-6, 3.0);
                (t + x, t + x + w)
            }
            3 => {
                let x = (s.log_uniform(1e-2, 1e3) / small).min(3.0) * if s.below(2) == 0 { 1.0 } else { -1.0 };
                let w = (s.log_uniform(1e-3, 10.0) / small).min(3.0);
                (t + x, t + x + w)
            }
            _ => {
                let f = s.range(0.05, 1.0);
                (t - PI * f, t + PI * f)
            }
        };
        let mag = s.log_uniform(1e-16, 1e-2);
        let variants: Vec<(&str, FocalImage<f64>)> = {
            let mut v = vec![
                ("minted", image),
                ("free", FocalImage { second: free_of(image.second), ..image }),
            ];
            let jit = |s: &mut fuzz::Rng| mag * s.range(-1.0, 1.0);
            let pick = s.below(7);
            let base_free = FocalImage { second: free_of(image.second), ..image };
            match pick {
                0 => {
                    let d = jit(&mut s);
                    v.push(("beta", FocalImage { beta: image.beta + d * (1.0 - image.beta.abs()), ..image }));
                    v.push(("betaF", FocalImage { beta: image.beta + d * (1.0 - image.beta.abs()), ..base_free }));
                }
                1 => {
                    let d = jit(&mut s);
                    v.push(("u0", FocalImage { u0: image.u0 + d, ..image }));
                }
                2 => {
                    let d = jit(&mut s);
                    v.push(("t0", FocalImage { t0: image.t0 + d, ..image }));
                    v.push(("t0F", FocalImage { t0: image.t0 + d, ..base_free }));
                }
                3 => {
                    let mut ch = image.second;
                    ch.moved_along(&curve, (jit(&mut s), jit(&mut s), jit(&mut s)));
                    v.push(("along", FocalImage { second: ch, ..image }));
                }
                4 => {
                    let Channel::Free { c, a, b, .. } = base_free.second else { panic!() };
                    let second = Channel::Free {
                        c: c + jit(&mut s),
                        a: a + jit(&mut s),
                        b: b + jit(&mut s),
                        l: jit(&mut s),
                    };
                    v.push(("freeL", FocalImage { second, ..image }));
                }
                5 => {
                    let d = jit(&mut s);
                    v.push(("sense", FocalImage { sense: image.sense + d, ..image }));
                }
                _ => {
                    let mut ch = image.second;
                    ch.moved_along(&curve, (jit(&mut s), jit(&mut s), jit(&mut s)));
                    v.push((
                        "all",
                        FocalImage {
                            u0: image.u0 + jit(&mut s),
                            t0: image.t0 + jit(&mut s),
                            beta: image.beta + jit(&mut s) * (1.0 - image.beta.abs()),
                            sense: image.sense,
                            second: ch,
                        },
                    ));
                }
            }
            v
        };
        for (name, img) in variants {
            let c = Case {
                id: format!("F{trial}_{name}"),
                tag: format!("{name}|far={far:e}|delta={delta:.2e}|a={a:.2e}|b={b:.2e}"),
                apex,
                alpha,
                cone: &cone,
                curve: &curve,
                image: img,
                span,
            };
            let v = verdict(&c);
            dump(&mut out, &c, &v);
        }
    }
}

/// Carriers that are no section: any ellipse, any image. The lemma is a
/// bound for every stored image, so the envelope holds the true miss.
#[test]
#[ignore = "review probe"]
fn zz_review_generic() {
    let mut out = out_file("generic");
    let mut s = fuzz::start("review_9238::generic");
    let n: usize = std::env::var("REVIEW_N").ok().and_then(|x| x.parse().ok()).unwrap_or(400);
    for trial in 0..n {
        let alpha = s.range(0.05, 1.45);
        let far = [0.0, 1.0, 1e3][s.below(3)];
        let apex = Point3::new(far * s.range(-1.0, 1.0), far * s.range(-1.0, 1.0), far * s.range(-1.0, 1.0));
        let cone = Surface::Cone {
            frame: geom::Frame::new(apex, Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let unit = |s: &mut fuzz::Rng| loop {
            let v = Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0));
            if v.norm() > 0.2 {
                return v.normalize();
            }
        };
        let axis = unit(&mut s);
        let u_ref = axis.cross(unit(&mut s)).normalize();
        let centre = apex + Vec3::new(s.range(-3.0, 3.0), s.range(-3.0, 3.0), s.range(-3.0, 3.0));
        let (a, b) = (s.log_uniform(0.1, 10.0), s.log_uniform(0.1, 10.0));
        let ell = if s.below(2) == 0 {
            geom::Ellipse::new(
                geom::Frame::new(centre, axis, u_ref),
                geom_core::Size::fixture(a.max(b)),
                geom_core::Size::fixture(a.min(b)),
            )
        } else {
            geom::Ellipse::anchored(
                centre,
                axis,
                u_ref,
                geom_core::Size::fixture(a.max(b)),
                geom_core::Size::fixture(a.min(b)),
            )
        };
        let curve = Curve3::Ellipse(ell);
        let (_, cos_a) = alpha.sin_cos();
        let beta = match s.below(3) {
            0 => s.range(-0.95, 0.95),
            1 => (1.0 - s.log_uniform(1e-9, 1e-1)) * if s.below(2) == 0 { 1.0 } else { -1.0 },
            _ => s.log_uniform(1e-9, 1e-1) * if s.below(2) == 0 { 1.0 } else { -1.0 },
        };
        let second = if s.below(2) == 0 {
            let mut ch = Channel::Along(ell.position().height(apex, Vec3::unit_z()).divided(cos_a));
            if s.below(2) == 0 {
                ch.moved_along(&curve, (s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0)));
            }
            ch
        } else {
            Channel::Free {
                c: s.range(-3.0, 3.0),
                a: s.range(-2.0, 2.0),
                b: s.range(-2.0, 2.0),
                l: if s.below(2) == 0 { 0.0 } else { s.range(-1.0, 1.0) },
            }
        };
        let image = FocalImage {
            u0: s.range(-7.0, 7.0),
            t0: s.range(-4.0, 4.0),
            second,
            beta,
            sense: if s.below(2) == 0 { 1.0 } else { -1.0 },
        };
        let t0 = s.range(-PI, PI);
        let width = if s.below(2) == 0 { s.range(0.0, 2.0 * PI) } else { s.log_uniform(1e-6, 1.0) };
        let c = Case {
            id: format!("G{trial}"),
            tag: "generic".into(),
            apex,
            alpha,
            cone: &cone,
            curve: &curve,
            image,
            span: (t0, t0 + width),
        };
        dump(&mut out, &c, "none");
    }
}

/// Near-parabolic production sections at the lane's fixture's shape and
/// around it, minted images only, short spans about the anchor.
#[test]
#[ignore = "review probe"]
fn zz_review_near_parabola() {
    let mut out = out_file("nearpar");
    let mut s = fuzz::start("review_9238::nearpar");
    let n: usize = std::env::var("REVIEW_N").ok().and_then(|x| x.parse().ok()).unwrap_or(400);
    let mut made = 0;
    let mut trial = 0;
    while made < n && trial < 50 * n {
        trial += 1;
        let alpha = if s.below(2) == 0 { 0.5 } else { s.range(0.1, 1.4) };
        let far = [0.0, 0.0, 0.0, 1.0, 30.0, 1e3][s.below(6)];
        let dir = Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0));
        let apex = Point3::new(dir.x * far, dir.y * far, 1.0 + dir.z * far);
        let delta = s.log_uniform(1e-10, 1e-5);
        let phi = if s.below(2) == 0 { 0.0 } else { s.range(-PI, PI) };
        let slant = s.log_uniform(0.3, 3.0);
        let Some((cone, curve, q)) = section(apex, alpha, delta, phi, slant) else {
            continue;
        };
        let Curve3::Ellipse(e) = &curve else { panic!() };
        let (a, b) = e.semi_axes();
        let t = e.param_in(q, (-3.0, 3.0));
        let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else {
            continue;
        };
        made += 1;
        let small = b.min(a);
        let r = s.log_uniform(0.05, 5.0) / small;
        let span = if s.below(2) == 0 { (t - r, t + r) } else { (t - r * s.unit(), t + r) };
        let c = Case {
            id: format!("N{trial}"),
            tag: format!("minted|far={far:e}|delta={delta:.2e}|a={a:.2e}|b={b:.2e}"),
            apex,
            alpha,
            cone: &cone,
            curve: &curve,
            image,
            span,
        };
        let v = verdict(&c);
        // With REVIEW_ONLY_SUSPECT, keep the certificates whose envelope with the
        // re-posed `q` stands past the band: the candidates for a wrong one.
        if std::env::var("REVIEW_ONLY_SUSPECT").is_ok()
            && !(v.starts_with("cert") && envelopes(&c)[3] > band().zero())
        {
            continue;
        }
        dump(&mut out, &c, &v);
    }
}

fn at_interval(
    image: FocalImage<f64>,
    curve: &Curve3<f64>,
    cone: &Surface<f64>,
    (t0, t1): (f64, f64),
) -> String {
    let iv = <geom_core::Interval as geom_core::Real>::from_f64;
    let embed = geom_core::lift::Embed;
    match PcurveCache::certify(
        Pcurve::FocalSection(image).map_scalar(embed),
        iv(t0),
        iv(t1),
        &curve.map_scalar(embed),
        &cone.map_scalar(embed),
        band(),
    ) {
        Ok(c) => format!("CERTIFIED envelope.hi={:e}", geom_core::Bounds::hi(c.certificate().envelope)),
        Err(e) => format!("{e:?}").chars().take(200).collect(),
    }
}

fn at_f64(image: FocalImage<f64>, curve: &Curve3<f64>, cone: &Surface<f64>, (t0, t1): (f64, f64)) -> String {
    match PcurveCache::certify(Pcurve::FocalSection(image), t0, t1, curve, cone, band()) {
        Ok(c) => format!("CERTIFIED envelope={:e}", c.certificate().envelope),
        Err(e) => format!("{e:?}").chars().take(200).collect(),
    }
}

fn sampled(image: &FocalImage<f64>, curve: &Curve3<f64>, cone: &Surface<f64>, (t0, t1): (f64, f64)) -> f64 {
    super::harmonic_sup_rows::sampled_residual(&Pcurve::FocalSection(*image), (t0, t1), curve, cone, 4096)
}

/// A cone FocalSection whose second channel is an ANGLE `phase + t`: the
/// lemma reads its jets as a first-degree function's and charges no slope
/// (the charge matches `Channel::Free` alone).
#[test]
#[ignore = "review probe"]
fn zz_review_angle_slant_on_a_cone() {
    let apex = Point3::new(0.0, 0.0, 1.0);
    let build = |slant: f64| section(apex, 0.5, 0.4, 0.0, slant).unwrap();
    let amp = |slant: f64| {
        let (cone, curve, _) = build(slant);
        let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else { panic!() };
        #[allow(clippy::disallowed_methods)]
        let [_, a, b, _] = image.second.coefficients();
        a.hypot(b)
    };
    let slant = 1.0 / amp(1.0);
    let (cone, curve, _) = build(slant);
    let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else { panic!() };
    #[allow(clippy::disallowed_methods)]
    let [c, a, b, _] = image.second.coefficients();
    let r = a.hypot(b);
    let m = (-a / r).atan2(b / r);
    println!("slant amplitude {r:e} (rate {}), m = {m}", super::angle_rate::<f64>(1));
    let phase = c - m; // f(m) = c (f'' = 0 there), so phase + m = c
    let angle = FocalImage { second: Channel::Angle { phase, winding: 1 }, ..image };
    for w in [0.05, 0.3, 1.0] {
        let span = (m - w, m + w);
        let stored = Pcurve::FocalSection(angle);
        let v_sup = stored.chart_box(span.0, span.1).v_reach();
        let env = focal_section_envelope(&angle, (&curve, carrier_harmonic(&curve).unwrap()), &cone, v_sup, span);
        let honest = focal_section_envelope(&image, (&curve, carrier_harmonic(&curve).unwrap()), &cone, v_sup, span);
        println!(
            "ANGLE w={w}: lemma envelope {env:e} (minted image's {honest:e}); sampled true miss {:e}; w - sin w = {:e}\n   f64: {}\n   Interval: {}",
            sampled(&angle, &curve, &cone, span),
            w - w.sin(),
            at_f64(angle, &curve, &cone, span),
            at_interval(angle, &curve, &cone, span),
        );
    }
}

/// A cone FocalSection whose slant is a conic's polynomial of DEGREE TWO:
/// the true slant plus `k·(1 − cos(t − m))²`, which vanishes with its
/// first two derivatives at the span's middle.
#[test]
#[ignore = "review probe"]
fn zz_review_degree_two_slant_on_a_cone() {
    let apex = Point3::new(0.0, 0.0, 1.0);
    let (cone, curve, q) = section(apex, 0.5, 0.4, 0.0, 1.0).unwrap();
    let Curve3::Ellipse(e) = &curve else { panic!() };
    let Ok(Pcurve::FocalSection(image)) = chart_pcurve(&curve, &cone, band()) else { panic!() };
    let Channel::Along(f) = image.second else { panic!() };
    let position = e.position();
    let o = Point3::origin();
    #[allow(clippy::disallowed_methods)]
    let hs = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|ax| {
        let h = position.height(o, ax);
        (h.shifted(-h.centre_constant()), h.pair())
    });
    let (i, j) = [(0, 1), (0, 2), (1, 2)]
        .into_iter()
        .max_by(|x, y| {
            let d = |(i, j): (usize, usize)| (hs[i].1.0 * hs[j].1.1 - hs[j].1.0 * hs[i].1.1).abs();
            d(*x).partial_cmp(&d(*y)).unwrap()
        })
        .unwrap();
    let ((hi, (pi, qi)), (hj, (pj, qj))) = (&hs[i], &hs[j]);
    let d = pi * qj - pj * qi;
    let cos = hi.scaled(qj / d).sum(&hj.scaled(-qi / d));
    let sin = hj.scaled(pi / d).sum(&hi.scaled(-pj / d));
    let m = e.param_in(q, (-3.0, 3.0)) + 0.4;
    println!("cos poly at 0.3: {} vs {}; sin: {} vs {}", cos.at(0.3), 0.3_f64.cos(), sin.at(0.3), 0.3_f64.sin());
    for (k, w) in [(1.0, 0.5), (1e-6, 0.5), (1.0, 0.05), (1.2 * band().zero() / 1.3095655e-2, 0.5), (1.3 * band().zero() / 1.3095655e-2, 0.5)] {
        let g = cos.scaled(-m.cos()).sum(&sin.scaled(-m.sin())).shifted(1.0);
        let bump = g.square().scaled(k);
        let second = Channel::Along(f.sum(&bump));
        let img = FocalImage { second, ..image };
        let span = (m - w, m + w);
        let stored = Pcurve::FocalSection(img);
        let v_sup = stored.chart_box(span.0, span.1).v_reach();
        let env = focal_section_envelope(&img, (&curve, carrier_harmonic(&curve).unwrap()), &cone, v_sup, span);
        println!(
            "DEG2 k={k} w={w}: degree {}; lemma envelope {env:e}; sampled true miss {:e}; k(1-cos w)^2 = {:e}\n   f64: {}\n   Interval: {}",
            f.sum(&bump).degree(),
            sampled(&img, &curve, &cone, span),
            k * (1.0 - w.cos()).powi(2),
            at_f64(img, &curve, &cone, span),
            at_interval(img, &curve, &cone, span),
        );
    }
}
