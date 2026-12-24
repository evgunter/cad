//! The first review's probe of PR 9793: ends in the band's gap on every door with a distance.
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

use super::cross;
use crate::curve_pair::{Span, SpanEnd};

struct Surf {
    name: &'static str,
    s: Surface<f64>,
    dist: fn(Point3<f64>) -> f64,
    p0: Point3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
}

fn frame() -> Frame<f64> {
    Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

fn surfs() -> Vec<Surf> {
    let mut v = Vec::new();
    // plane
    v.push(Surf {
        name: "plane",
        s: Surface::Plane { frame: frame() },
        dist: |p| p.z,
        p0: Point3::new(0.3, -0.2, 0.0),
        n: Vec3::new(0.0, 0.0, 1.0),
        u: Vec3::new(0.6, 0.8, 0.0),
    });
    // sphere R 2
    {
        let n = Vec3::new(0.36, 0.48, 0.8);
        let u = Vec3::new(0.8, -0.6, 0.0);
        v.push(Surf {
            name: "sphere",
            s: Surface::Sphere {
                frame: frame(),
                radius: geom::Radius::fixture(2.0, Tol::witness()),
            },
            dist: |p| (p.x * p.x + p.y * p.y + p.z * p.z).sqrt() - 2.0,
            p0: Point3::origin() + n * 2.0,
            n,
            u,
        });
    }
    // cylinder R 1
    {
        let n = Vec3::new(0.6, 0.8, 0.0);
        let c = Vec3::new(-0.8, 0.6, 0.0);
        let u = (c * 0.6 + Vec3::unit_z() * 0.8).normalize();
        let uax = Vec3::unit_z();
        v.push(Surf {
            name: "cylinder",
            s: Surface::Cylinder {
                frame: frame(),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            },
            dist: |p| p.x.hypot(p.y) - 1.0,
            p0: Point3::new(0.6, 0.8, 0.37),
            n,
            u,
        });
        v.push(Surf {
            name: "cylinder-axial",
            s: Surface::Cylinder {
                frame: frame(),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            },
            dist: |p| p.x.hypot(p.y) - 1.0,
            p0: Point3::new(0.6, 0.8, 0.37),
            n,
            u: uax,
        });
        v.push(Surf {
            name: "cylinder-round",
            s: Surface::Cylinder {
                frame: frame(),
                radius: geom::Radius::fixture(1.0, Tol::witness()),
            },
            dist: |p| p.x.hypot(p.y) - 1.0,
            p0: Point3::new(0.6, 0.8, 0.37),
            n,
            u: c,
        });
    }
    // torus R 1.5 r 0.5
    {
        let (phi, psi) = (0.7_f64, 0.9_f64);
        let rad = Vec3::new(phi.cos(), phi.sin(), 0.0);
        let n = rad * psi.cos() + Vec3::unit_z() * psi.sin();
        let c = Vec3::new(-phi.sin(), phi.cos(), 0.0);
        let m = rad * (-psi.sin()) + Vec3::unit_z() * psi.cos();
        let u = (c * 0.6 + m * 0.8).normalize();
        let p0 = Point3::origin() + rad * 1.5 + n * 0.5;
        v.push(Surf {
            name: "torus",
            s: super::conic_oracle::torus(
                Point3::origin(),
                Vec3::unit_z(),
                1.5,
                0.5,
                Tol::witness(),
            ),
            dist: |p| (p.x.hypot(p.y) - 1.5).hypot(p.z) - 0.5,
            p0,
            n,
            u,
        });
        // inner side of the torus (negative curvature)
        let psi = 2.6_f64;
        let n = rad * psi.cos() + Vec3::unit_z() * psi.sin();
        let m = rad * (-psi.sin()) + Vec3::unit_z() * psi.cos();
        let u = (c * 0.8 + m * 0.6).normalize();
        let p0 = Point3::origin() + rad * 1.5 + n * 0.5;
        v.push(Surf {
            name: "torus-inner",
            s: super::conic_oracle::torus(
                Point3::origin(),
                Vec3::unit_z(),
                1.5,
                0.5,
                Tol::witness(),
            ),
            dist: |p| (p.x.hypot(p.y) - 1.5).hypot(p.z) - 0.5,
            p0,
            n,
            u,
        });
    }
    v
}

/// carriers through p0 with tangent d at parameter 0; returns (name, curve, metres per parameter)
fn carriers(
    p0: Point3<f64>,
    d: Vec3<f64>,
    x_in: Vec3<f64>,
    x_side: Vec3<f64>,
) -> Vec<(String, Curve3<f64>, f64)> {
    let mut v = vec![(
        "line".to_string(),
        Curve3::line(p0, UnitVec3::squared(d)),
        1.0,
    )];
    for (xn, x) in [("in", x_in), ("out", x_in * -1.0), ("side", x_side)] {
        for rho in [1.0_f64, 0.05] {
            // point(θ) = c + ρ(cosθ x + sinθ y), at θ=0: c + ρ x = p0, tangent y = d
            let c = p0 - x * rho;
            let axis = x.cross(d).normalize();
            let circle = geom::Circle::new(Frame::new(c, axis, x), geom_core::Size::fixture(rho));
            v.push((format!("circle-{xn}-{rho}"), Curve3::Circle(circle), rho));
        }
    }
    v
}

#[test]
fn zz_gap_ends_probe() {
    let only = std::env::var("ZZ_ONLY").ok();
    let mut total = 0usize;
    let mut answered = 0usize;
    let mut viol: std::collections::BTreeMap<String, (usize, String)> = Default::default();
    let mut tally: std::collections::BTreeMap<String, [usize; 2]> = Default::default();
    for eps in [1e-12_f64, 1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let kk = 10.0 * eps;
        for surf in surfs() {
            let v = surf.n.cross(surf.u).normalize();
            for slope in [1.0_f64, 0.3, 1e-1, 1e-2, 1e-3, 1e-4, 1e-6] {
                let cos = (1.0 - slope * slope).max(0.0).sqrt();
                let (d, x_in) = if slope >= 1.0 {
                    (surf.n, surf.u)
                } else {
                    (
                        (surf.u * cos + surf.n * slope).normalize(),
                        (surf.u * (-slope) + surf.n * cos).normalize(),
                    )
                };
                for (cname, c, mpp) in carriers(surf.p0, d, x_in, v) {
                    let exact = (cname != "line" && surf.name != "plane")
                        .then(|| super::conic_oracle::exact::truth(&c, &surf.s));
                    let offs = [
                        0.0, 0.3, 0.9, 1.5, 2.0, 3.0, 5.0, 8.0, 9.5, 12.0, 30.0, 1000.0,
                    ];
                    for &a in &offs {
                        for &sa in &[-1.0, 1.0] {
                            for &b in &offs {
                                for &sb in &[-1.0, 1.0] {
                                    let ta = sa * a * eps / slope / mpp;
                                    let tb = sb * b * eps / slope / mpp;
                                    if !(ta < tb) || tb - ta > 0.5 {
                                        // also try a far stop
                                        continue;
                                    }
                                    let label = format!(
                                        "eps {eps:e} {} slope {slope:e} {cname} a {}{a} b {}{b} span ({ta:e},{tb:e})",
                                        surf.name,
                                        if sa < 0.0 { '-' } else { '+' },
                                        if sb < 0.0 { '-' } else { '+' }
                                    );
                                    if let Some(o) = &only {
                                        if !label.contains(o.as_str()) {
                                            continue;
                                        }
                                    }
                                    total += 1;
                                    let span = Span::new(&c, (ta, tb));
                                    let got = cross(&span, &surf.s, band);
                                    let key = format!("{eps:e} {}", surf.name);
                                    let Ok(found) = got else {
                                        tally.entry(key).or_default()[1] += 1;
                                        if only.is_some() {
                                            eprintln!("{label}: REFUSED {:?}", got.err());
                                        }
                                        continue;
                                    };
                                    tally.entry(key).or_default()[0] += 1;
                                    answered += 1;
                                    if only.is_some() {
                                        eprintln!("{label}: {:?}", found);
                                    }
                                    let mut bad = |what: &str, detail: String| {
                                        let e = viol
                                            .entry(format!(
                                                "{what} | {eps:e} {} {}",
                                                surf.name,
                                                if cname == "line" { "line" } else { "circle" }
                                            ))
                                            .or_insert((0, String::new()));
                                        e.0 += 1;
                                        if e.1.is_empty() {
                                            e.1 = format!("{label}: {detail}");
                                        }
                                    };
                                    let lies = matches!(found.pose, super::Pose::Lies(_));
                                    for (end, t) in [(SpanEnd::Start, ta), (SpanEnd::Stop, tb)] {
                                        let p = c.eval(t);
                                        let off = (surf.dist)(p).abs();
                                        let held_here = found
                                            .meetings
                                            .iter()
                                            .any(|m| m.on_span.end() == Some(end));
                                        let near = found
                                            .meetings
                                            .iter()
                                            .any(|m| (m.place.point() - p).norm() <= 1.02 * kk);
                                        if lies {
                                            continue;
                                        }
                                        let within = |x: f64, y: f64| {
                                            (0..=200).all(|i| {
                                                let s = x + (y - x) * (i as f64) / 200.0;
                                                (surf.dist)(c.eval(s)).abs() <= 1.02 * eps
                                            })
                                        };
                                        let run_on = found
                                            .meetings
                                            .iter()
                                            .any(|m| within(m.place.value(), t));
                                        if off > 1.02 * eps
                                            && off < 0.98 * kk
                                            && !held_here
                                            && !near
                                        {
                                            bad(
                                                "GAP END UNHELD",
                                                format!(
                                                    "{end:?} off {:.3}eps; meetings {:?}",
                                                    off / eps,
                                                    found
                                                        .meetings
                                                        .iter()
                                                        .map(|m| (m.on_span, m.place.value()))
                                                        .collect::<Vec<_>>()
                                                ),
                                            );
                                        }
                                        if off <= 0.98 * eps && !held_here && !near && !run_on {
                                            bad(
                                                "ON END UNHELD",
                                                format!(
                                                    "{end:?} off {:.3}eps; meetings {:?}",
                                                    off / eps,
                                                    found
                                                        .meetings
                                                        .iter()
                                                        .map(|m| (m.on_span, m.place.value()))
                                                        .collect::<Vec<_>>()
                                                ),
                                            );
                                        }
                                        if held_here && off > 1.02 * kk {
                                            bad(
                                                "END MEETING AT END DECIDED OFF",
                                                format!("{end:?} off {:.3}eps", off / eps),
                                            );
                                        }
                                        if held_here && off > 1.05 * eps && off <= 1.02 * kk {
                                            bad(
                                                "(info) end meeting at a gap end",
                                                format!(
                                                    "{end:?} off {:.3}eps {:?}",
                                                    off / eps,
                                                    found
                                                        .meetings
                                                        .iter()
                                                        .map(|m| (m.on_span, m.place.value()))
                                                        .collect::<Vec<_>>()
                                                ),
                                            );
                                        }
                                    }
                                    for m in &found.meetings {
                                        if m.on_span.end().is_none() {
                                            let off = (surf.dist)(m.place.point()).abs();
                                            if off > 1.05 * eps {
                                                bad(
                                                    "INSIDE MEETING OFF SURFACE",
                                                    format!(
                                                        "off {:.3}eps at {}",
                                                        off / eps,
                                                        m.place.value()
                                                    ),
                                                );
                                            }
                                        }
                                    }
                                    if let (false, Some(exact)) = (lies, &exact) {
                                        if let Err(why) = super::conic_oracle::settled_meetings(
                                            &found.meetings,
                                            exact,
                                            &c,
                                            (ta, tb),
                                            band,
                                        ) {
                                            let kind = if why.contains("is not met") {
                                                "root not met"
                                            } else if why.contains("stands for no true root") {
                                                "inside for no root"
                                            } else if why.contains("joined to both ends") {
                                                "ON-END RULE"
                                            } else if why.contains("band's gap") {
                                                "GAP-END RULE"
                                            } else {
                                                "other"
                                            };
                                            let whole = (0..=64).all(|i| {
                                                let s = ta + (tb - ta) * f64::from(i) / 64.0;
                                                exact.distance_at(s).abs() <= eps
                                            });
                                            bad(
                                                &format!(
                                                    "(oracle) settled_meetings Err [{kind}; span within eps throughout: {whole}; kinds {:?}]",
                                                    found
                                                        .meetings
                                                        .iter()
                                                        .map(|m| core::mem::discriminant(&m.kind))
                                                        .collect::<Vec<_>>()
                                                ),
                                                format!(
                                                    "{why}; meetings {:?}",
                                                    found
                                                        .meetings
                                                        .iter()
                                                        .map(|m| (m.on_span, m.place.value()))
                                                        .collect::<Vec<_>>()
                                                ),
                                            );
                                        }
                                    }
                                    if !lies {
                                        if let Err(why) = super::conic_oracle::gap_ends_held(
                                            &found.meetings,
                                            &[],
                                            |t| (surf.dist)(c.eval(t)),
                                            &c,
                                            (ta, tb),
                                            band,
                                        ) {
                                            bad(
                                                "(oracle) gap_ends_held Err",
                                                format!(
                                                    "{why}; meetings {:?}",
                                                    found
                                                        .meetings
                                                        .iter()
                                                        .map(|m| (m.on_span, m.place.value()))
                                                        .collect::<Vec<_>>()
                                                ),
                                            );
                                        }
                                    }
                                    // the root at 0
                                    if ta < 0.0 && 0.0 < tb && !lies {
                                        let p = c.eval(0.0);
                                        let within = |x: f64, y: f64| {
                                            (0..=200).all(|i| {
                                                let s = x + (y - x) * (i as f64) / 200.0;
                                                (surf.dist)(c.eval(s)).abs() <= 1.02 * eps
                                            })
                                        };
                                        let near = found.meetings.iter().any(|m| {
                                            (m.place.point() - p).norm() <= 1.02 * kk
                                                || within(m.place.value(), 0.0)
                                                || m.on_span.end().is_some_and(|e| {
                                                    within(
                                                        if e == SpanEnd::Start { ta } else { tb },
                                                        0.0,
                                                    )
                                                })
                                        });
                                        if !near {
                                            bad(
                                                "ROOT LOST",
                                                format!(
                                                    "meetings {:?}",
                                                    found
                                                        .meetings
                                                        .iter()
                                                        .map(|m| (m.on_span, m.place.value()))
                                                        .collect::<Vec<_>>()
                                                ),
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
    eprintln!("total {total}, answered {answered}");
    for (k, v) in &tally {
        eprintln!("  {k}: answered {} refused {}", v[0], v[1]);
    }
    for (k, (n, first)) in &viol {
        eprintln!("VIOL {n:6} {k}\n       first: {first}");
    }
}

#[test]
fn zz_graze_probe() {
    let only = std::env::var("ZZ_ONLY").ok();
    let mut total = 0usize;
    let mut answered = 0usize;
    let mut viol: std::collections::BTreeMap<String, (usize, String)> = Default::default();
    for eps in [1e-12_f64, 1e-9, 1e-6] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let kk = 10.0 * eps;
        for surf in surfs() {
            let v = surf.n.cross(surf.u).normalize();
            for slope in [0.0_f64, 1e-7, 1e-5, 1e-3] {
                let cos = (1.0 - slope * slope).sqrt();
                let d = (surf.u * cos + surf.n * slope).normalize();
                let x_in = (surf.u * (-slope) + surf.n * cos).normalize();
                for h in [-12.0_f64, -5.0, -3.0, -0.5, 0.0, 0.5, 3.0, 5.0, 12.0] {
                    let p0 = surf.p0 + surf.n * (h * eps);
                    for (cname, c, mpp) in carriers(p0, d, x_in, v) {
                        let grid = [
                            -1e-1, -1e-2, -1e-3, -1e-4, -1e-5, -1e-6, -1e-7, -1e-8, 0.0, 1e-8,
                            1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 1e-1,
                        ];
                        for (i, &a) in grid.iter().enumerate() {
                            for &b in &grid[i + 1..] {
                                let (ta, tb) = (a / mpp, b / mpp);
                                if tb - ta > 3.0 {
                                    continue;
                                }
                                let label = format!(
                                    "eps {eps:e} {} slope {slope:e} h {h} {cname} span ({ta:e},{tb:e})",
                                    surf.name
                                );
                                if let Some(o) = &only {
                                    if !label.contains(o.as_str()) {
                                        continue;
                                    }
                                }
                                total += 1;
                                let span = Span::new(&c, (ta, tb));
                                let got = cross(&span, &surf.s, band);
                                let Ok(found) = got else {
                                    if only.is_some() {
                                        eprintln!("{label}: REFUSED {:?}", got.err());
                                    }
                                    continue;
                                };
                                answered += 1;
                                if only.is_some() {
                                    eprintln!("{label}: {:?}", found);
                                }
                                if matches!(found.pose, super::Pose::Lies(_)) {
                                    continue;
                                }
                                let mut bad = |what: &str, detail: String| {
                                    let e = viol
                                        .entry(format!(
                                            "{what} | {eps:e} {} {}",
                                            surf.name,
                                            if cname == "line" { "line" } else { "circle" }
                                        ))
                                        .or_insert((0, String::new()));
                                    e.0 += 1;
                                    if e.1.is_empty() {
                                        e.1 = format!("{label}: {detail}");
                                    }
                                };
                                let ms = || {
                                    found
                                        .meetings
                                        .iter()
                                        .map(|m| (m.on_span, m.place.value()))
                                        .collect::<Vec<_>>()
                                };
                                let within = |x: f64, y: f64| {
                                    (0..=200).all(|i| {
                                        let s = x + (y - x) * (i as f64) / 200.0;
                                        (surf.dist)(c.eval(s)).abs() <= 1.02 * eps
                                    })
                                };
                                for (end, t) in [(SpanEnd::Start, ta), (SpanEnd::Stop, tb)] {
                                    let p = c.eval(t);
                                    let off = (surf.dist)(p).abs();
                                    let held_here =
                                        found.meetings.iter().any(|m| m.on_span.end() == Some(end));
                                    let near = found
                                        .meetings
                                        .iter()
                                        .any(|m| (m.place.point() - p).norm() <= 1.02 * kk);
                                    let run_on =
                                        found.meetings.iter().any(|m| within(m.place.value(), t));
                                    if off > 1.02 * eps && off < 0.98 * kk && !held_here && !near {
                                        bad(
                                            "GAP END UNHELD",
                                            format!(
                                                "{end:?} off {:.3}eps; meetings {:?}",
                                                off / eps,
                                                ms()
                                            ),
                                        );
                                    }
                                    if off <= 0.98 * eps && !held_here && !near && !run_on {
                                        bad(
                                            "ON END UNHELD",
                                            format!(
                                                "{end:?} off {:.3}eps; meetings {:?}",
                                                off / eps,
                                                ms()
                                            ),
                                        );
                                    }
                                    if held_here && off > 1.02 * kk {
                                        bad(
                                            "END MEETING AT END DECIDED OFF",
                                            format!("{end:?} off {:.3}eps", off / eps),
                                        );
                                    }
                                }
                                for m in &found.meetings {
                                    if m.on_span.end().is_none() {
                                        let off = (surf.dist)(m.place.point()).abs();
                                        if off > 1.05 * eps {
                                            bad(
                                                "INSIDE MEETING OFF SURFACE",
                                                format!(
                                                    "off {:.3}eps at {}",
                                                    off / eps,
                                                    m.place.value()
                                                ),
                                            );
                                        }
                                    }
                                }
                                // a point of the span on the surface, or in the gap, with no meeting whose stretch reaches it
                                let mut min = f64::INFINITY;
                                let mut at = 0.0;
                                for i in 0..=2000 {
                                    let s = ta + (tb - ta) * (i as f64) / 2000.0;
                                    let o = (surf.dist)(c.eval(s)).abs();
                                    if o < min {
                                        min = o;
                                        at = s;
                                    }
                                }
                                if found.meetings.is_empty() && min <= 0.98 * eps {
                                    bad(
                                        "SILENT: A POINT ON THE SURFACE, NO MEETING",
                                        format!("min {:.3}eps at {at:e}", min / eps),
                                    );
                                } else if found.meetings.is_empty() && min <= 0.98 * kk {
                                    bad(
                                        "SILENT: A POINT IN THE GAP, NO MEETING",
                                        format!("min {:.3}eps at {at:e}", min / eps),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("graze total {total}, answered {answered}");
    for (k, (n, first)) in &viol {
        eprintln!("VIOL {n:6} {k}\n       first: {first}");
    }
}

/// The oracle's gap-end rule against an answer the kernel gives by its joined-run hold.
#[test]
fn zz_oracle_on_ends_joined_to_both() {
    let eps = 1e-9_f64;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    for slope in [1e-2_f64, 1e-3] {
        let cos = (1.0 - slope * slope).sqrt();
        let c = Curve3::line(
            Point3::new(0.3, -0.2, 0.0),
            UnitVec3::squared(Vec3::new(cos, 0.0, slope)),
        );
        let plane = Surface::Plane { frame: frame() };
        for half in [0.3_f64, 0.9] {
            let span = (-half * eps / slope, half * eps / slope);
            let got = cross(&Span::new(&c, span), &plane, band);
            let dist = |t: f64| c.eval(t).z;
            match got {
                Ok(found) => {
                    let judged = super::conic_oracle::gap_ends_held(
                        &found.meetings,
                        &[],
                        dist,
                        &c,
                        span,
                        band,
                    );
                    eprintln!(
                        "slope {slope:e} half {half}: ends {:.2}eps off; meetings {:?}; gap_ends_held: {judged:?}",
                        dist(span.1) / eps,
                        found
                            .meetings
                            .iter()
                            .map(|m| (m.on_span, m.place.value()))
                            .collect::<Vec<_>>()
                    );
                }
                Err(r) => eprintln!("slope {slope:e} half {half}: refused {:?}", r.windows),
            }
        }
    }
}

#[test]
fn zz_oracle_joined_both_sphere() {
    let eps = 1e-12_f64;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let surf = surfs().into_iter().find(|s| s.name == "sphere").unwrap();
    let slope: f64 = std::env::var("ZZ_SLOPE").unwrap().parse().unwrap();
    let cos = (1.0 - slope * slope).sqrt();
    let d = (surf.u * cos + surf.n * slope).normalize();
    let x_in = (surf.u * (-slope) + surf.n * cos).normalize();
    let v = surf.n.cross(surf.u).normalize();
    for (name, c, mpp) in carriers(surf.p0, d, x_in, v) {
        if name == "line" {
            continue;
        }
        for (a, b) in [
            (0.0, 0.3),
            (0.0, 0.9),
            (-0.9, 0.0),
            (-0.3, 0.3),
            (-0.9, 0.9),
            (-0.05, 0.9),
            (-3.0, 0.3),
        ] {
            let span = (a * eps / slope / mpp, b * eps / slope / mpp);
            let exact = super::conic_oracle::exact::truth(&c, &surf.s);
            let offs = (
                exact.distance_at(span.0) / eps,
                exact.distance_at(span.1) / eps,
            );
            match cross(&Span::new(&c, span), &surf.s, band) {
                Ok(found) => {
                    let ms: Vec<_> = found
                        .meetings
                        .iter()
                        .map(|m| (m.on_span, m.place.value()))
                        .collect();
                    let whole = super::conic_oracle::settled_meetings(
                        &found.meetings,
                        &exact,
                        &c,
                        span,
                        band,
                    );
                    let ends = super::conic_oracle::gap_ends_held(
                        &found.meetings,
                        &[],
                        |t| exact.distance_at(t),
                        &c,
                        span,
                        band,
                    );
                    let main_part = super::conic_oracle::settled_outside(
                        &found.meetings,
                        &[],
                        (&exact.roots, |t| exact.distance_at(t)),
                        &c,
                        span,
                        band,
                    );
                    eprintln!(
                        "{name} span {span:?} ends {offs:?} eps off, pose {:?}: {ms:?}\n    roots {:?}\n    settled_outside(main's): {main_part:?}\n    gap_ends_held: {ends:?}\n    settled_meetings: {whole:?}",
                        core::mem::discriminant(&found.pose),
                        exact.roots
                    );
                }
                Err(r) => eprintln!(
                    "{name} span {span:?} ends {offs:?}: refused {:?}",
                    r.windows
                        .iter()
                        .map(|w| (w.window, w.why.diag().and_then(|d| d.predicate)))
                        .collect::<Vec<_>>()
                ),
            }
        }
    }
}
