//! The second review's probes of PR 9793: a closed carrier's end joined
//! across the gap, a ring at a joined other end, two roots judged by the
//! settled standard, and (`zz_gap_end_outside_every_window`) every
//! refusal whose gap end no window covers and no meeting holds or rings.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::unwrap_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::disallowed_methods,
    clippy::disallowed_types
)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::conic_oracle::exact::truth;
use super::cross;
use crate::curve_pair::Span;

fn plane_z() -> Surface<f64> {
    Surface::Plane {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// unit circle about the origin, height = sin_s * sin(theta) over z = 0
fn tilted(sin_s: f64) -> Curve3<f64> {
    let cos = (1.0 - sin_s * sin_s).sqrt();
    let axis = Vec3::new(0.0, -sin_s, cos);
    Curve3::Circle(geom::Circle::new(
        Frame::new(Point3::origin(), axis, Vec3::unit_x()),
        geom_core::Size::fixture(1.0),
    ))
}

fn show(label: &str, c: &Curve3<f64>, s: &Surface<f64>, span: (f64, f64), band: Band) {
    let exact = if matches!(s, Surface::Plane { .. }) {
        None
    } else {
        Some(truth(c, s))
    };
    let sin_s = c.eval(core::f64::consts::FRAC_PI_2).z;
    let dist = |t: f64| match &exact {
        Some(e) => e.distance_at(t),
        None => sin_s * t.sin(),
    };
    let roots: Vec<f64> = match &exact {
        Some(e) => e.roots.clone(),
        None => vec![0.0, core::f64::consts::PI],
    };
    let eps = band.zero();
    let offs = (dist(span.0) / eps, dist(span.1) / eps);
    match cross(&Span::new(c, span), s, band) {
        Ok(found) => {
            let ms: Vec<_> = found
                .meetings
                .iter()
                .map(|m| (m.on_span, m.place.value()))
                .collect();
            let whole = super::conic_oracle::settled_outside(
                &found.meetings,
                &[],
                (&roots, &dist),
                c,
                span,
                band,
            );
            eprintln!(
                "{label}: span {span:?} ends {offs:?} eps off: ANSWER {ms:?}\n    settled: {whole:?}"
            );
        }
        Err(r) => eprintln!(
            "{label}: span {span:?} ends {offs:?} eps off: REFUSED found {:?} windows {:?}",
            r.found
                .iter()
                .map(|m| (m.on_span, m.place.value()))
                .collect::<Vec<_>>(),
            r.windows
                .iter()
                .map(|w| (
                    w.window,
                    format!("{:?}", w.why).chars().take(160).collect::<String>()
                ))
                .collect::<Vec<_>>()
        ),
    }
}

#[test]
fn zz_closed_gap_joined() {
    let tau = core::f64::consts::TAU;
    for eps in [1e-9_f64, 1e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let s = 1e-5;
        let c = tilted(s);
        for delta in [0.2 * eps / s, 0.9 * eps / s] {
            show(
                "root at start by chord, stop on across the gap",
                &c,
                &plane_z(),
                (0.0, tau - delta),
                band,
            );
            show(
                "root in the gap's middle",
                &c,
                &plane_z(),
                (delta / 2.0, tau - delta / 2.0),
                band,
            );
            show(
                "root 3eps of chord past the start in the gap",
                &c,
                &plane_z(),
                (3.0 * eps, tau - delta),
                band,
            );
            show(
                "root 0.5eps of chord inside the start",
                &c,
                &plane_z(),
                (-0.5 * eps, tau - delta),
                band,
            );
            show(
                "root 30eps of chord inside the start",
                &c,
                &plane_z(),
                (-30.0 * eps, tau - delta),
                band,
            );
            show(
                "root 30eps of chord past the start in the gap",
                &c,
                &plane_z(),
                (30.0 * eps, tau - delta),
                band,
            );
        }
    }
}

#[test]
fn zz_ring_at_joined_other_end() {
    let eps = 1e-9_f64;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let s = 2.5 / 9.9;
    let c = tilted(s);
    show(
        "circle: start 3eps, stop 0.5eps, root past stop",
        &c,
        &plane_z(),
        (-3.0 * eps / s, -0.5 * eps / s),
        band,
    );
    show(
        "circle: start 3eps, stop 0.9eps, root past stop",
        &c,
        &plane_z(),
        (-3.0 * eps / s, -0.9 * eps / s),
        band,
    );
    let sph = Surface::Sphere {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(2.0, Tol::witness()),
    };
    let l = Curve3::line(
        Point3::new(2.0, 0.0, 0.0),
        UnitVec3::squared(Vec3::new(-s, (1.0 - s * s).sqrt(), 0.0)),
    );
    show(
        "line into sphere: start 3eps out, stop 0.5eps out, root past stop",
        &l,
        &sph,
        (-3.0 * eps / s, -0.5 * eps / s),
        band,
    );
}

fn bulging(surface: &Surface<f64>, slope: f64) -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(
        Frame::new(
            Point3::new(1.0 + slope * slope, 0.0, 0.0),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        geom_core::Size::fixture(1.0),
    ))
}

/// Two crossings, each end set about its own crossing; the whole settled standard.
#[test]
fn zz_two_roots_settled() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let surfs: Vec<(&str, Surface<f64>)> = vec![
        (
            "sphere",
            Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            },
        ),
        (
            "cylinder",
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            },
        ),
        (
            "torus",
            super::conic_oracle::torus(Point3::origin(), Vec3::unit_z(), 1.5, 0.5, Tol::witness()),
        ),
    ];
    let only = std::env::var("ZZ_ONLY").ok();
    let offs = [
        0.0, 0.3, 0.9, 1.5, 2.0, 3.0, 5.0, 8.0, 9.5, 12.0, 30.0, 1000.0, 1e5,
    ];
    let mut tally: std::collections::BTreeMap<String, (usize, String)> = Default::default();
    let (mut total, mut answered) = (0usize, 0usize);
    for eps in [1e-12_f64, 1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for (name, surf) in &surfs {
            for slope in [0.3_f64, 0.27, 2e-2, 2e-3, 1.414e-4] {
                let c = bulging(surf, slope);
                let exact = truth(&c, surf);
                let r = exact
                    .roots
                    .iter()
                    .map(|&r| geom_core::period::Period::angle().near(r, 0.0))
                    .filter(|&r| r > 0.0)
                    .fold(f64::INFINITY, f64::min);
                if !r.is_finite() {
                    continue;
                }
                // local slope at the root, by the exact distance
                let h = 1e-7_f64.min(r / 4.0);
                let sl = ((exact.distance_at(r + h) - exact.distance_at(r - h)) / (2.0 * h)).abs();
                for &a in &offs {
                    for &sa in &[-1.0, 1.0] {
                        for &b in &offs {
                            for &sb in &[-1.0, 1.0] {
                                for &(ra, rb) in
                                    &[(-r, r), (r, std::f64::consts::TAU - r), (-r, -r), (r, r)]
                                {
                                    let (ta, tb) = (ra + sa * a * eps / sl, rb + sb * b * eps / sl);
                                    if !(ta < tb) || tb - ta > 6.2 {
                                        continue;
                                    }
                                    let label = format!(
                                        "eps {eps:e} {name} slope {slope:e} roots ({ra:.3e},{rb:.3e}) a {sa}*{a} b {sb}*{b} span ({ta:e},{tb:e})"
                                    );
                                    if let Some(o) = &only {
                                        if !label.contains(o.as_str()) {
                                            continue;
                                        }
                                    }
                                    total += 1;
                                    let Ok(found) = cross(&Span::new(&c, (ta, tb)), surf, band)
                                    else {
                                        continue;
                                    };
                                    answered += 1;
                                    if matches!(found.pose, super::Pose::Lies(_)) {
                                        continue;
                                    }
                                    if let Err(why) = super::conic_oracle::settled_meetings(
                                        &found.meetings,
                                        &exact,
                                        &c,
                                        (ta, tb),
                                        band,
                                    ) {
                                        let kind: String = why
                                            .chars()
                                            .filter(|ch| !ch.is_ascii_digit())
                                            .take(70)
                                            .collect();
                                        let touch = found.meetings.iter().any(|m| {
                                            matches!(
                                                m.kind,
                                                super::cross::MeetingKind::Touch { .. }
                                            )
                                        });
                                        let e = tally
                                            .entry(format!("{eps:e} {name} touch={touch} | {kind}"))
                                            .or_insert((0, String::new()));
                                        e.0 += 1;
                                        if e.1.is_empty() {
                                            e.1 = format!(
                                                "{label}: {why}; ends ({:.3},{:.3})eps; {:?}",
                                                exact.distance_at(ta) / eps,
                                                exact.distance_at(tb) / eps,
                                                found
                                                    .meetings
                                                    .iter()
                                                    .map(|m| (m.on_span, m.place.value()))
                                                    .collect::<Vec<_>>()
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("two-roots total {total}, answered {answered}");
    for (k, (n, first)) in &tally {
        eprintln!("FAIL {n:6} {k}\n       first: {first}");
    }
}

/// Refusals whose windows do not cover an end in the gap.
#[test]
fn zz_gap_end_outside_every_window() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let surfs: Vec<(&str, Surface<f64>)> = vec![
        (
            "sphere",
            Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            },
        ),
        (
            "cylinder",
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            },
        ),
        (
            "torus",
            super::conic_oracle::torus(Point3::origin(), Vec3::unit_z(), 1.5, 0.5, Tol::witness()),
        ),
    ];
    let offs = [
        0.0, 0.3, 0.5, 0.9, 1.5, 2.0, 3.0, 5.0, 8.0, 9.5, 12.0, 30.0, 100.0, 1000.0, 1e5,
    ];
    let only = std::env::var("ZZ_ONLY").ok();
    let mut tally: std::collections::BTreeMap<String, (usize, usize, String)> = Default::default();
    let (mut arcs, mut refused, mut uncovered) = (0usize, 0usize, 0usize);
    for eps in [1e-12_f64, 1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for (name, surf) in &surfs {
            for slope in [0.3_f64, 2e-2, 2e-3, 1.414e-4, 2e-5] {
                let c = bulging(surf, slope);
                let exact = truth(&c, surf);
                let r = exact
                    .roots
                    .iter()
                    .map(|&r| geom_core::period::Period::angle().near(r, 0.0))
                    .filter(|&r| r > 0.0)
                    .fold(f64::INFINITY, f64::min);
                if !r.is_finite() {
                    continue;
                }
                let h = 1e-7_f64.min(r / 4.0);
                let sl = ((exact.distance_at(r + h) - exact.distance_at(r - h)) / (2.0 * h)).abs();
                for &a in &offs {
                    for &sa in &[-1.0, 1.0] {
                        for &b in &offs {
                            for &sb in &[-1.0, 1.0] {
                                for &(ra, rb) in
                                    &[(-r, r), (r, std::f64::consts::TAU - r), (-r, -r), (r, r)]
                                {
                                    let (ta, tb) = (ra + sa * a * eps / sl, rb + sb * b * eps / sl);
                                    if !(ta < tb) || tb - ta > 6.2 {
                                        continue;
                                    }
                                    let label = format!(
                                        "eps {eps:e} {name} slope {slope:e} roots ({ra:.3e},{rb:.3e}) a {sa}*{a} b {sb}*{b} span ({ta:e},{tb:e})"
                                    );
                                    if let Some(o) = &only {
                                        if !label.contains(o.as_str()) {
                                            continue;
                                        }
                                    }
                                    arcs += 1;
                                    let Err(refusal) = cross(&Span::new(&c, (ta, tb)), surf, band)
                                    else {
                                        continue;
                                    };
                                    refused += 1;
                                    let key = format!("{eps:e} {name} slope {slope:e}");
                                    let e = tally.entry(key).or_insert((0, 0, String::new()));
                                    e.0 += 1;
                                    for (t, end) in [
                                        (ta, crate::curve_pair::SpanEnd::Start),
                                        (tb, crate::curve_pair::SpanEnd::Stop),
                                    ] {
                                        let off = exact.distance_at(t).abs();
                                        if off <= 1.02 * eps || off >= 0.98 * 10.0 * eps {
                                            continue;
                                        }
                                        let p = c.eval(t);
                                        let covered = refusal
                                            .windows
                                            .iter()
                                            .any(|w| w.window.0 <= t && t <= w.window.1);
                                        let held = refusal.found.iter().any(|m| {
                                            m.on_span.end() == Some(end)
                                                || (m.place.point() - p).norm() <= 10.2 * eps
                                        });
                                        if !covered && !held {
                                            e.1 += 1;
                                            uncovered += 1;
                                            if e.2.is_empty() {
                                                e.2 = format!(
                                                    "{label}: {end:?} {:.2}eps off; found {:?}; windows {:?}",
                                                    off / eps,
                                                    refusal
                                                        .found
                                                        .iter()
                                                        .map(|m| (m.on_span, m.place.value()))
                                                        .collect::<Vec<_>>(),
                                                    refusal
                                                        .windows
                                                        .iter()
                                                        .map(|w| (
                                                            w.window,
                                                            format!("{:?}", w.why)
                                                                .chars()
                                                                .take(110)
                                                                .collect::<String>()
                                                        ))
                                                        .collect::<Vec<_>>()
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for (k, (n, bad, first)) in &tally {
        if *bad > 0 {
            eprintln!("UNCOVERED {bad:6} of {n} refusals | {k}\n       first: {first}");
        }
    }
    eprintln!("UNCOVERED-PROBE arcs {arcs} refused {refused} uncovered {uncovered}");
}

#[test]
fn zz_one_case() {
    let eps = 1e-9_f64;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let surf = Surface::Sphere {
        frame,
        radius: geom::Radius::fixture(2.0, Tol::witness()),
    };
    let slope: f64 = std::env::var("ZZ_SLOPE")
        .ok()
        .map_or(0.3, |s| s.parse().unwrap());
    let c = bulging(&surf, slope);
    let exact = truth(&c, &surf);
    let r = exact
        .roots
        .iter()
        .map(|&r| geom_core::period::Period::angle().near(r, 0.0))
        .filter(|&r| r > 0.0)
        .fold(f64::INFINITY, f64::min);
    let h = 1e-7_f64.min(r / 4.0);
    let sl = ((exact.distance_at(r + h) - exact.distance_at(r - h)) / (2.0 * h)).abs();
    let a: f64 = std::env::var("ZZ_A").unwrap().parse().unwrap();
    let b: f64 = std::env::var("ZZ_B").unwrap().parse().unwrap();
    let span = (-r + a * eps / sl, r + b * eps / sl);
    eprintln!(
        "roots ±{r}, slope {sl}, span {span:?}, ends {:.3} {:.3} eps off",
        exact.distance_at(span.0) / eps,
        exact.distance_at(span.1) / eps
    );
    match cross(&Span::new(&c, span), &surf, band) {
        Ok(found) => eprintln!(
            "ANSWER {:?}",
            found
                .meetings
                .iter()
                .map(|m| (m.on_span, m.place.value()))
                .collect::<Vec<_>>()
        ),
        Err(r) => {
            eprintln!(
                "REFUSED found {:?}",
                r.found
                    .iter()
                    .map(|m| (m.on_span, m.place.value()))
                    .collect::<Vec<_>>()
            );
            for w in &r.windows {
                eprintln!(
                    "  window {:?} (len {:e}): {}",
                    w.window,
                    w.window.1 - w.window.0,
                    format!("{:?}", w.why).chars().take(330).collect::<String>()
                );
            }
        }
    }
}
