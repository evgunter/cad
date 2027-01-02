#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic)]
use super::conic_oracle::{exact, settled_outside, unit};
use super::cross::MeetingKind;
use super::{Pose, cross};
use crate::curve_pair::Span;
use core::f64::consts::TAU;
use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Size};
use test_utils::fuzz;
#[test]
fn zz_near() {
    let mut rng = fuzz::start("zz_near");
    for eps in [1e-6, 1e-9, 1.37e-12] {
        for kind in ["wall", "sphere"] {
            for round in [true, false] {
                let mut asked = 0;
                let (mut judged, mut bad) = (0, 0);
                let mut tally = std::collections::BTreeMap::new();
                let mut time = (0.0f64, 0.0f64);
                let mut timed = 0;
                let mut said = 0;
                let mut shown = 0;
                for _ in 0..4000 {
                    let (r, rho) = (rng.log_uniform(0.05, 5.0), rng.log_uniform(0.05, 5.0));
                    let axis = unit(|lo, hi| rng.range(lo, hi));
                    let across = axis.orthonormal_basis().0;
                    let o = Point3::origin() + unit(|lo, hi| rng.range(lo, hi));
                    let ha = rng.range(0.15, 1.42);
                    let frame = geom::Frame::new(o, axis, across);
                    let scale = match kind {
                        "cone" => ha.cos(),
                        "sphere" => ha.sin(),
                        _ => 1.0,
                    };
                    let edge_dip = [0.9, 0.99, 1.01, 1.1, 2.0, 9.0, 9.9, 10.1, 11.0][rng.below(9)];
                    let deep = if rng.below(2) == 0 {
                        edge_dip * eps / scale
                    } else {
                        rng.log_uniform(0.01 * eps, 0.3 * r.min(1.0))
                    } * if rng.below(4) == 0 { -1.0 } else { 1.0 };
                    let (surface, up) = match kind {
                        "cone" => (
                            Surface::Cone(geom::Cone::at_apex(
                                frame,
                                geom::ConeSlope::fixture_half_angle(ha),
                            )),
                            r / ha.tan(),
                        ),
                        "wall" => (
                            Surface::Cylinder {
                                frame,
                                radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                            },
                            rng.range(-3.0, 3.0),
                        ),
                        _ => {
                            let big = r / ha.sin();
                            (
                                Surface::Sphere {
                                    frame,
                                    radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
                                },
                                big * ha.cos(),
                            )
                        }
                    };
                    let inner = rng.below(2) == 0;
                    let centre = o
                        + axis * up
                        + across
                            * if inner {
                                (r + deep - rho).abs()
                            } else {
                                r + rho - deep
                            };
                    let lean = match rng.below(3) {
                        0 => 0.0,
                        1 => (4.0 * r * eps * rng.range(0.0, 1.0)).sqrt() / rho,
                        _ => rng.log_uniform(1e-9, 0.3),
                    };
                    let normal =
                        (axis + unit(|lo, hi| rng.range(lo, hi)) * lean.min(0.5)).normalize();
                    let u = (across - normal * across.dot(normal)).normalize();
                    let f = geom::Frame::new(centre, normal, u);
                    let carrier = if round {
                        Curve3::Circle(geom::Circle::new(f, Size::fixture(rho)))
                    } else {
                        let b = rho * (1.0 - rng.log_uniform(1e-9, 0.9));
                        Curve3::Ellipse(geom::Ellipse::new(f, Size::fixture(rho), Size::fixture(b)))
                    };
                    let truth = exact::truth(&carrier, &surface);
                    let mut arcs = vec![];
                    for &root in &truth.roots {
                        let step = 1e-7 / rho;
                        let slope = ((truth.distance_at(root + step)
                            - truth.distance_at(root - step))
                            / (2.0 * step))
                            .abs()
                            .max(1e-9 * rho);
                        for side in [0.0, 1.0, -1.0] {
                            let aimed = root + side * rng.log_uniform(1e-2, 1e4) * eps / slope;
                            let len = rng.range(0.02, 5.0);
                            arcs.push((aimed, aimed + len));
                            arcs.push((aimed - len, aimed));
                        }
                    }
                    if truth.roots.is_empty() {
                        let a = rng.range(0.0, TAU);
                        arcs.push((a, a + TAU));
                        arcs.push((a, a + rng.range(1.0, 6.0)));
                    }
                    for arc in arcs {
                        asked += 1;
                        let b = Band::new(eps, 10.0 * eps).unwrap();
                        let span = Span::new(&carrier, arc);
                        let conic = carrier.conic().unwrap();
                        let lane = match super::pose::quadric_harmonics(&span, &conic, &surface)
                            .unwrap()
                        {
                            super::pose::QuadricHarmonics::First(_) => true,
                            super::pose::QuadricHarmonics::Lane { h, .. } => matches!(
                                super::pose::lane_first_as(
                                    super::pose::EdgeFacePose::SecondHarmonic,
                                    &h,
                                    b
                                ),
                                Ok(Some(_))
                            ),
                        };
                        let t0 = std::time::Instant::now();
                        let as_is = cross(&span, &surface, b);
                        let t1 = std::time::Instant::now();
                        let walked =
                            super::pose::ladder_lane::forcing(|| cross(&span, &surface, b));
                        let t2 = std::time::Instant::now();
                        if lane {
                            time.0 += (t1 - t0).as_secs_f64();
                            time.1 += (t2 - t1).as_secs_f64();
                            timed += 1;
                        }
                        let class = |r: &Result<super::cross::Crossings<f64>, _>| match r {
                            Ok(c) if matches!(c.pose, Pose::Lies(_)) => "lies",
                            Ok(c)
                                if c.meetings
                                    .iter()
                                    .any(|m| matches!(m.kind, MeetingKind::Touch { .. })) =>
                            {
                                "touch"
                            }
                            Ok(c) if c.meetings.is_empty() => "none",
                            Ok(_) => "cross",
                            Err(_) => "refused",
                        };
                        let edge = Band::new(1.002 * eps, 10.0 * eps).unwrap();
                        if let Err(w) = &walked
                            && lane
                            && kind != "cone"
                            && matches!(class(&as_is), "cross" | "none" | "touch")
                            && shown < 6
                        {
                            shown += 1;
                            println!(
                                "ZZ LOST {eps:e} {kind} {round} {}: arc {arc:?} roots {:?} least {:e} as is {:?}",
                                class(&as_is),
                                truth.roots,
                                truth
                                    .roots
                                    .iter()
                                    .map(|&t| truth.distance_at(t + 0.01) / eps)
                                    .fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a }),
                                as_is
                                    .as_ref()
                                    .map(|c| c
                                        .meetings
                                        .iter()
                                        .map(|m| (m.on_span, m.place.value()))
                                        .collect::<Vec<_>>())
                                    .ok()
                            );
                            for u in &w.windows {
                                println!("ZZ LOST    {:?} {:?}", u.window, u.why);
                            }
                        }
                        let (ca, mut cb) = (class(&as_is), class(&walked).to_string());
                        if let Ok(w) = &as_is
                            && ca != "lies"
                        {
                            judged += 1;
                            if let Err(why) = settled_outside(
                                &w.meetings,
                                &[],
                                (&truth.roots, |t| truth.distance_at(t)),
                                &carrier,
                                arc,
                                edge,
                            ) {
                                bad += 1;
                                println!(
                                    "ZZ READER WRONG {eps:e} {kind} {round}: {why} {:?}",
                                    w.meetings
                                );
                            }
                        }
                        if let Ok(w) = &walked
                            && cb != "lies"
                        {
                            if let Err(why) = settled_outside(
                                &w.meetings,
                                &[],
                                (&truth.roots, |t| truth.distance_at(t)),
                                &carrier,
                                arc,
                                edge,
                            ) {
                                cb += " WRONG";
                                if said < 2 {
                                    said += 1;
                                    println!("ZZ WRONG {eps:e} {kind} {round}: {why}");
                                }
                            }
                        }
                        *tally
                            .entry(format!(
                                "{} {ca} -> {cb}",
                                if lane { "lane" } else { "walk" }
                            ))
                            .or_insert(0u32) += 1;
                    }
                }
                println!(
                    "ZZ {eps:e} {kind} round {round}: asked {asked}, reader judged {judged} wrong {bad}; on the lane {timed}: as it is {:.1} us, walk {:.1} us each",
                    time.0 / timed as f64 * 1e6,
                    time.1 / timed as f64 * 1e6
                );
                for (k, v) in &tally {
                    println!("ZZ    {k}: {v}");
                }
            }
        }
    }
}
#[test]
fn zy_hard() {
    let mut rng = fuzz::start("zy_hard");
    for eps in [1e-6, 1e-9, 1.37e-12] {
        for family in ["constant", "two touches"] {
            let mut tally = std::collections::BTreeMap::new();
            let (mut bad, mut judged, mut shown) = (0, 0, 0);
            let mut lost = 0;
            for _ in 0..4000 {
                let r = rng.log_uniform(0.05, 5.0);
                let axis = unit(|lo, hi| rng.range(lo, hi));
                let across = axis.orthonormal_basis().0;
                let along = axis.cross(across).normalize();
                let o = Point3::origin() + unit(|lo, hi| rng.range(lo, hi));
                let radius = geom::Radius::fixture(r, geom_core::Tol::witness());
                let surface = Surface::Cylinder {
                    frame: geom::Frame::new(o, axis, across),
                    radius,
                };
                let pick = |rng: &mut _, s: f64| -> f64 {
                    let rng: &mut fuzz::Rng = rng;
                    let size = [
                        0.0, 0.3, 0.5, 0.9, 1.0, 1.1, 2.0, 5.0, 9.0, 9.9, 10.1, 11.0, 15.0,
                    ][rng.below(13)];
                    s * size * if rng.below(2) == 0 { -1.0 } else { 1.0 }
                };
                let d = pick(&mut rng, eps).abs();
                let c = pick(&mut rng, eps);
                let centre = o + axis * rng.range(-2.0, 2.0) + across * d;
                let f = geom::Frame::new(centre, axis, along);
                let (carrier, name) = if family == "constant" {
                    let rho = r + c;
                    (
                        Curve3::Circle(geom::Circle::new(f, Size::fixture(rho))),
                        format!("swing {:>4}", (d / eps * 10.0).round() / 10.0),
                    )
                } else {
                    let a = r * rng.range(1.05, 6.0);
                    (
                        Curve3::Ellipse(geom::Ellipse::new(
                            f,
                            Size::fixture(a),
                            Size::fixture(r + c),
                        )),
                        format!("depths {:>4} apart", (2.0 * d / eps * 10.0).round() / 10.0),
                    )
                };
                let truth = exact::truth(&carrier, &surface);
                let low = core::f64::consts::FRAC_PI_2;
                let run = (2.0 * eps / r).sqrt();
                let arcs = [
                    (-0.1, TAU - 0.1),
                    (low - 0.5, low + rng.range(0.6, 2.0)),
                    (low, low + rng.range(0.1, 2.5)),
                    (low - rng.range(0.1, 2.5), low + run * rng.range(-4.0, 4.0)),
                    (low + run * rng.range(-4.0, 4.0), low + 4.0),
                ];
                for arc in arcs {
                    let b = Band::new(eps, 10.0 * eps).unwrap();
                    let span = Span::new(&carrier, arc);
                    let edge = Band::new(1.002 * eps, 10.0 * eps).unwrap();
                    let (as_is, walked) = (
                        cross(&span, &surface, b),
                        super::pose::ladder_lane::forcing(|| cross(&span, &surface, b)),
                    );
                    let mut class = |r: &Result<
                        super::cross::Crossings<f64>,
                        super::cross::CrossRefusal<f64>,
                    >| match r {
                        Ok(c) if matches!(c.pose, Pose::Lies(_)) => "lies".to_string(),
                        Ok(c) => {
                            judged += 1;
                            let t = c
                                .meetings
                                .iter()
                                .filter(|m| matches!(m.kind, MeetingKind::Touch { .. }))
                                .count();
                            let x = c.meetings.len() - t;
                            let mut s = format!("{t}t {x}x");
                            if let Err(why) = settled_outside(
                                &c.meetings,
                                &[],
                                (&truth.roots, |t| truth.distance_at(t)),
                                &carrier,
                                arc,
                                edge,
                            ) {
                                bad += 1;
                                s += " WRONG";
                                if shown < 4 {
                                    shown += 1;
                                    println!(
                                        "ZY WRONG {eps:e} {family} {name} c {:e}: {why} {:?}",
                                        c0(&truth, arc),
                                        c.meetings
                                    );
                                }
                            }
                            s
                        }
                        Err(_) => "refused".to_string(),
                    };
                    let (ca, cb) = (class(&as_is), class(&walked));
                    if ca.starts_with("1t") && cb == "refused" && lost < 8 {
                        lost += 1;
                        println!("ZY LOST {eps:e} {name} c {:.2} arc {arc:?} {ca}", c / eps);
                        for u in &walked.as_ref().err().unwrap().windows {
                            println!("ZY LOST    {:?} {:?}", u.window, u.why);
                        }
                    }
                    *tally.entry(format!("{name}: {ca} -> {cb}")).or_insert(0u32) += 1;
                }
            }
            println!("ZY {eps:e} {family}: judged {judged} wrong {bad}");
            for (k, v) in &tally {
                println!("ZY    {k}: {v}");
            }
        }
    }
}
fn c0(t: &exact::Truth, arc: (f64, f64)) -> f64 {
    t.distance_at(arc.0)
}
