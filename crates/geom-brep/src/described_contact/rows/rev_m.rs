#![allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
use super::*;
use crate::blend_fit::kinds::{Body, any_case, any_square_to, anywhere};
use std::f64::consts::PI;
use test_utils::fuzz::{self, Rng};

fn any_unit(rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if v.norm() > 0.1 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}
fn any_point(rng: &mut Rng, by: f64) -> Point3<f64> {
    Point3::origin() + any_unit(rng) * (by * rng.unit())
}

/// P1. `arms_along` against samples, on every carrier kind.
#[test]
fn rev_m_arms_along() {
    let mut rng = fuzz::start("rev-m-arms");
    let mut loose = [(0u32, 0.0f64, 1.0f64); 4];
    for _ in 0..fuzz::scaled(4000) {
        let far = rng.log_uniform(1e-2, 1e3);
        let at = Point3::origin() + any_unit(&mut rng) * far;
        let axis = any_unit(&mut rng);
        let apex = at + any_unit(&mut rng) * rng.range(0.0, 3.0);
        let slope = ConeSlope::fixture(rng.log_uniform(0.02, 20.0));
        let tol = Tol::witness();
        let frame = |o| Frame::new(o, axis, any_square_to(axis));
        let cone = Surface::Cone(if rng.below(2) == 0 {
            Cone::at_apex(frame(apex), slope)
        } else {
            Cone::at_circle(
                frame(apex),
                Radius::fixture(rng.range(0.1, 3.0), tol),
                slope,
            )
        });
        let kind = rng.below(4);
        let (carrier, mut span) = match kind {
            0 => (
                Curve3::line(at, geom::stated_direction(any_unit(&mut rng))),
                (rng.range(-2.0, 0.0), rng.range(0.1, 2.0)),
            ),
            1 => {
                let n = any_unit(&mut rng);
                let placed = Frame::new(at, n, any_square_to(n));
                let size = geom_core::Size::fixture;
                let c = if rng.below(2) == 0 {
                    Curve3::Circle(geom::Circle::new(placed, size(rng.range(0.1, 2.0))))
                } else {
                    let semi = (size(rng.range(0.1, 2.0)), size(rng.range(0.1, 2.0)));
                    Curve3::Ellipse(geom::Ellipse::new(placed, semi.0, semi.1))
                };
                let a = rng.range(-6.0, 6.0);
                (c, (a, a + rng.range(0.1, 2.0 * PI)))
            }
            _ => {
                let p = 1 + rng.below(5);
                let mut knots = vec![0.0; p + 1];
                for _ in 0..rng.below(6) {
                    let last = *knots.last().unwrap();
                    let k = last + rng.log_uniform(1e-3, 1.0);
                    for _ in 0..=rng.below(p) {
                        knots.push(k);
                    }
                }
                let end = knots.last().unwrap() + rng.log_uniform(1e-2, 1.0);
                knots.extend(vec![end; p + 1]);
                let n = knots.len() - p - 1;
                let control = (0..n)
                    .map(|_| at + any_unit(&mut rng) * rng.range(0.0, 2.0))
                    .collect();
                let weights = (0..n).map(|_| rng.log_uniform(0.2, 5.0)).collect();
                let c = geom::NurbsCurve3::new(
                    KnotVector::clamped(knots, p).unwrap(),
                    control,
                    weights,
                )
                .unwrap();
                let (a, b) = (rng.range(0.0, end), rng.range(0.0, end));
                (
                    Curve3::Nurbs(Arc::new(c)),
                    if kind == 2 {
                        (0.0, end)
                    } else {
                        (a.min(b), a.max(b))
                    },
                )
            }
        };
        if rng.below(2) == 0 {
            span = (span.1, span.0);
        }
        let (lo, hi) = crate::curvature_arm::arms_along(&cone, &carrier, span).unwrap();
        let (lo, hi) = (lo.length(), hi.length());
        let Surface::Cone(k) = &cone else {
            unreachable!()
        };
        let (o, a) = (k.held_point(), k.axis());
        let (mut least, mut most) = (f64::INFINITY, 0.0f64);
        for i in 0..=2000 {
            let q = carrier.eval(span.0 + (span.1 - span.0) * f64::from(i) / 2000.0) - o;
            let d = q.cross(a).norm();
            least = least.min(d);
            most = most.max(d);
        }
        let slack = 1e-7 * most.min(1.0) + 1e-14 * far * 10.0;
        assert!(
            lo <= least + slack && hi >= most - slack,
            "{kind} {span:?} {lo} {least} {hi} {most} {}",
            fuzz::replay()
        );
        let e = &mut loose[kind];
        e.0 += 1;
        e.1 += lo / least;
        e.2 = e.2.min(lo / least);
    }
    for (k, (n, s, m)) in loose.iter().enumerate() {
        println!(
            "kind {k}: {n}, mean lo/least {:.4}, worst {m:.4}",
            s / f64::from(*n)
        );
    }
}

/// How fast `body` bends toward side `s` at its point `p` along `m`, off
/// the body's own distance.
fn bends(body: Body, p: Point3<f64>, n: Vec3<f64>, s: f64, m: Vec3<f64>, size: f64) -> f64 {
    let h = 1e-3 * size;
    let _ = n;
    -s * (body.distance(p + m * h) + body.distance(p - m * h)) / (h * h)
}

/// P2. Any band that fits: a verdict that parts parts by the definition,
/// each sense pair reads what it is, and how often a parting is undecided.
#[test]
fn rev_m_bands() {
    let mut rng = fuzz::start("rev-m-bands");
    let run = Tol::witness().eps();
    let mut tally = std::collections::BTreeMap::<String, u32>::new();
    let mut add = |k: String| *tally.entry(k).or_default() += 1;
    let mut worst_ratio = f64::INFINITY;
    for round in 0..fuzz::scaled(60) {
        let wild = round % 2 == 0;
        let case = any_case(&mut rng, wild);
        let Ok((fit, _)) = case.fitted(run) else {
            add(format!("wild {wild}: refused by the fit"));
            continue;
        };
        add(format!("wild {wild}: fits"));
        let surface = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
            description: SurfaceDescription::Blend(Arc::new(case.described().0)),
            window: ApproxWindow::of(&fit),
            fit,
        })));
        let oracle = Oracle::of(case);
        for foot in FEET {
            let k = foot.index();
            let kind = match case.bodies[k] {
                Body::Cone(..) => "cone",
                Body::Ring(..) => "ring",
                _ => "old",
            };
            let edge = Edge::of(surface.clone(), case.bodies[k].surface(), foot);
            let (a, b) = (rng.unit(), rng.unit());
            let piece = (a.min(b), a.max(b).max(a.min(b) + 0.01).min(1.0));
            for span in [(0.0, 1.0), piece] {
                if let Err(e) = edge.certify(&edge.row, span) {
                    add(format!("{kind} {:?} NOT CERTIFIED", case.form));
                    println!("{case:?} {foot:?} {span:?}: {e}");
                    continue;
                }
                if case.form == BlendForm::Chamfer {
                    let v = edge.wedge([FaceSense::ALONG, FaceSense::ALONG], span);
                    let word = format!("{v:?}").chars().take(18).collect::<String>();
                    add(format!("{kind} chamfer {word}"));
                    continue;
                }
                let s = if case.sides[k] == NormalSide::Along {
                    1.0
                } else {
                    -1.0
                };
                let mut truth = f64::INFINITY;
                for i in 0..400 {
                    let t = f64::from(i) / 400.0;
                    let c = oracle.spine(t);
                    let (p, n) = case.bodies[k].foot(c);
                    let m = Oracle::tangent(&case, c).cross(n).normalize();
                    truth = truth
                        .min(1.0 / case.length - bends(case.bodies[k], p, n, s, m, case.length));
                }
                let (at, up) = case.bodies[k].foot(edge.row.eval(span.0));
                let _ = at;
                let along = edge.normal(span.0).dot(up) > 0.0;
                for across in [true, false] {
                    for turned in [true, false] {
                        let band_sense = (along == across) == turned;
                        let v = edge.wedge(
                            [
                                FaceSense::of_same_sense(band_sense),
                                FaceSense::of_same_sense(across),
                            ],
                            span,
                        );
                        let whole = if span == (0.0, 1.0) { "whole" } else { "piece" };
                        match (turned, &v) {
                            (true, WedgeVerdict::Seam { bend, .. }) => {
                                add(format!("{kind} seam {bend:?} {whole}"));
                                if *bend == Bend::Determinate {
                                    assert!(truth > 0.0, "{case:?} {foot:?}: {truth}");
                                } else {
                                    worst_ratio = worst_ratio.min(truth * case.length);
                                    println!(
                                        "undetermined {kind} {foot:?} truth*r {:.3e} {case:?}",
                                        truth * case.length
                                    );
                                }
                            }
                            (false, WedgeVerdict::End { end, .. }) => {
                                add(format!("{kind} end {whole}"));
                                // Material of the support on the ball's side: a cusp.
                                let material = if across { -1.0 } else { 1.0 };
                                assert_eq!(
                                    *end == crate::WedgeEnd::Cusp,
                                    material == s,
                                    "{case:?} {across}"
                                );
                                assert!(truth > 0.0);
                            }
                            (false, WedgeVerdict::InBand(e)) => {
                                add(format!("{kind} end undecided {:?} {whole}", e.rung()))
                            }
                            _ => panic!("{case:?} {foot:?} {across} {turned}: {v:?}"),
                        }
                    }
                }
            }
        }
    }
    for (k, n) in tally {
        println!("{n:5} {k}");
    }
    println!("least truth*r left undetermined {worst_ratio:e}");
    let _ = anywhere;
}

/// A ball of radius 1 along a ruling, inside a cone, of `run` metres: as
/// `in_a_cone`, for a run of any length.
fn ruled(from: f64, to: f64, run: f64) -> Edge {
    let sin = (to - from) / run;
    let slope = ConeSlope::fixture(sin.abs() / (1.0 - sin * sin).sqrt());
    let cos = (1.0 - sin * sin).sqrt();
    let widens = sin.signum();
    let axis = Vec3::new(0.0, widens * cos, sin.abs());
    let square = Vec3::new(0.0, -widens * sin.abs(), cos);
    let held = Point3::new(1.0, 0.0, 0.0) + square * from;
    let cone = Surface::Cone(Cone::at_circle(
        Frame::new(held, axis, Vec3::unit_x()),
        Radius::fixture(from, Tol::witness()),
        slope,
    ));
    let wall = Surface::Plane {
        frame: Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
    };
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let fit = NurbsSurface::new(
        KnotVector::bezier(1, (0.0, 1.0)).unwrap(),
        KnotVector::bezier(2, (0.0, 1.0)).unwrap(),
        [0.0, run]
            .into_iter()
            .flat_map(|y| [(1.0, 0.0), (0.0, 0.0), (0.0, 1.0)].map(|(x, z)| Point3::new(x, y, z)))
            .collect(),
        [1.0, w, 1.0].repeat(2),
    )
    .unwrap();
    let support = |surface, side| geom::BlendSupport { surface, side };
    let described = geom::BlendDescription {
        form: BlendForm::Ball,
        supports: [
            support(cone.clone(), NormalSide::Against),
            support(wall, NormalSide::Along),
        ],
        length: 1.0,
        witness: Point3::new(1.0, 1.0, 1.0),
    };
    let band = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
        description: SurfaceDescription::Blend(Arc::new(described)),
        window: ApproxWindow::of(&fit),
        fit,
    })));
    Edge::of(band, cone, BlendFoot::First)
}

/// P3. The cap: an edge that stands `eps` farther off the axis than a
/// contact with no room at its end. Within the tolerance the two are one
/// edge, so a parting is not to be read.
#[test]
fn rev_m_the_cap() {
    let eps = Tol::witness().eps();
    for (sin, run) in [
        (0.9f64, 20.0),
        (0.99, 20.0),
        (0.999, 20.0),
        (0.99, 100.0),
        (0.99999, 20.0),
    ] {
        let cos = (1.0 - sin * sin).sqrt();
        for off in [0.0, 1.0, 2.0, 100.0] {
            // The true contact's radius of curvature at the end is the ball's.
            let to = cos + off * eps;
            let edge = ruled(to + sin * run, to, run);
            let sense = FaceSense::of_same_sense(edge.normal(0.0).z < 0.0);
            let far = ReachBounds::exact(geom_core::test_support::fixture_lever(10.0));
            let read = |senses| edge_wedge_over(&edge.walk(senses, (0.0, 1.0)), far, band());
            let v = read([sense, FaceSense::ALONG]);
            let e = read([
                FaceSense::of_same_sense(!sense.same_sense()),
                FaceSense::ALONG,
            ]);
            println!(
                "sin {sin} run {run} off {off} eps: {} | {}",
                matches!(
                    v,
                    WedgeVerdict::Seam {
                        bend: Bend::Determinate,
                        ..
                    }
                ),
                matches!(e, WedgeVerdict::End { .. })
            );
        }
    }
}

/// P4. How far off an edge is before it is refused, by the way it is off.
#[test]
fn rev_m_a_little_wrong() {
    let eps = Tol::witness().eps();
    let steps = [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 12.0, 30.0];
    for (name, case) in parts() {
        let surface = fitted(&case);
        for foot in FEET {
            let k = foot.index();
            if !matches!(case.bodies[k], Body::Cone(..) | Body::Ring(..)) {
                continue;
            }
            let edge = Edge::of(surface.clone(), case.bodies[k].surface(), foot);
            let Curve3::Nurbs(row) = &edge.row else {
                panic!()
            };
            let mut said = String::new();
            // A bump: the control points about one place alone, by way.
            let n = row.control().len();
            let at = row.eval(0.5);
            let (_, up) = case.bodies[k].foot(at);
            let along = row.deriv(0.5).normalize();
            for (way, v) in [
                ("normal", up),
                ("tangent", along),
                ("across", up.cross(along)),
            ] {
                let first = steps.iter().find(|by| {
                    let control = row
                        .control()
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            if i.abs_diff(n / 2) <= 3 {
                                *p + v * (**by * eps)
                            } else {
                                *p
                            }
                        })
                        .collect();
                    let c = geom::NurbsCurve3::new(
                        row.knot_values().clone(),
                        control,
                        row.held_weights().to_vec(),
                    )
                    .unwrap();
                    edge.certify(&Curve3::Nurbs(Arc::new(c)), (0.0, 1.0))
                        .is_err()
                });
                said += &format!(" {way} {first:?}");
            }
            // The right curve at a wrong parameter: the span slid.
            let speed = row.deriv(0.5).norm();
            let first = steps.iter().find(|by| {
                let slid = |u: f64| (u + **by * eps / speed * (PI * u).sin()).clamp(0.0, 1.0);
                // The same points, each knot moved.
                let kv = row
                    .knot_values()
                    .values()
                    .iter()
                    .map(|u| slid(*u))
                    .collect::<Vec<_>>();
                let p = row.knot_values().degree();
                let c = geom::NurbsCurve3::new(
                    KnotVector::clamped(kv, p).unwrap(),
                    row.control().to_vec(),
                    row.held_weights().to_vec(),
                )
                .unwrap();
                edge.certify(&Curve3::Nurbs(Arc::new(c)), (0.0, 1.0))
                    .is_err()
            });
            said += &format!(" slid {first:?}");
            // A support moved, its record another: measured.
            let moved = match case.bodies[k] {
                Body::Cone(o, a, h, held) => Body::Cone(o + a * (30.0 * eps), a, h, held),
                Body::Ring(o, a, r, t) => Body::Ring(o, a, r + 30.0 * eps, t),
                b => b,
            };
            let wrong =
                Edge::of(surface.clone(), moved.surface(), foot).certify(&edge.row, (0.0, 1.0));
            said += &format!(" moved support ok={}", wrong.is_ok());
            println!("{name} {:?} {foot:?}:{said}", case.form);
        }
    }
}

/// P5. A ring whose ball is wider than its hole is, on its outer side.
#[test]
fn rev_m_a_ring_with_a_small_hole() {
    let eps = Tol::witness().eps();
    let z = Vec3::unit_z();
    for (major, minor, ball) in [
        (1.0, 0.95, 0.2),
        (1.0, 0.9, 0.2),
        (1.0, 0.7, 0.4),
        (1.0, 0.5, 0.4),
        (1.0, 0.999, 0.01),
    ] {
        // A plate through the ring's lower half; the round outside.
        let case = Case {
            form: BlendForm::Ball,
            bodies: [
                Body::Plane(Point3::new(0.0, 0.0, 0.0), z),
                Body::Ring(Point3::new(0.0, 0.0, 0.1), z, major, minor),
            ],
            sides: [NormalSide::Along; 2],
            length: ball,
            near: Point3::new(major + minor + ball, 0.0, ball),
        };
        match case.fitted(eps) {
            Err(e) => println!("{major} {minor} {ball}: no fit {e:?}"),
            Ok((fit, _)) => {
                let surface = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
                    description: SurfaceDescription::Blend(Arc::new(case.described().0)),
                    window: ApproxWindow::of(&fit),
                    fit,
                })));
                let edge = Edge::of(surface, case.bodies[1].surface(), BlendFoot::Second);
                println!("cert {:?}", edge.certify(&edge.row, (0.0, 1.0)).is_ok());
                let up = case.bodies[1].foot(edge.row.eval(0.0)).1;
                let sense = FaceSense::of_same_sense(edge.normal(0.0).dot(up) > 0.0);
                let not = FaceSense::of_same_sense(!sense.same_sense());
                println!(
                    "{major} {minor} {ball}: aligned {:?}\n   opposed {:?}",
                    edge.wedge([sense, FaceSense::ALONG], (0.0, 1.0)),
                    edge.wedge([not, FaceSense::ALONG], (0.0, 1.0))
                );
            }
        }
    }
}

fn blend_surface(case: &Case, fit: NurbsSurface<f64>) -> Surface<f64> {
    Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
        description: SurfaceDescription::Blend(Arc::new(case.described().0)),
        window: ApproxWindow::of(&fit),
        fit,
    })))
}

/// P6. A chamfer whose chord stands on one side of its support's tangent
/// plane at one place of the edge and on the other at another touches the
/// support between them. No such edge, nor a piece with the touch in it, is
/// one crease.
#[test]
fn rev_m_chamfers_that_turn() {
    let mut rng = fuzz::start("rev-m-chamfers");
    let run = Tol::witness().eps();
    let (mut seen, mut turning, mut wrong_whole, mut wrong_piece) = (0, 0, 0, 0);
    let mut hard = Vec::new();
    if let Ok(which) = std::env::var("REVM_PINNED") {
        // A ring on a plate, and a chamfer of each setback inside its hole.
        let at: f64 = which.parse().unwrap();
        for d in [0.05, 0.1, 0.2, 0.3, 0.4] {
            hard.push(Case {
                form: BlendForm::Chamfer,
                bodies: [
                    Body::Cylinder(Point3::new(at, 0.0, 0.0), Vec3::unit_x(), 0.3),
                    Body::Ring(Point3::origin(), Vec3::unit_z(), 1.0, 0.35),
                ],
                sides: [NormalSide::Along; 2],
                length: d,
                near: Point3::new(at, 0.0, 0.3),
            });
        }
    }
    let rounds = if hard.is_empty() {
        fuzz::scaled(60)
    } else {
        hard.len()
    };
    for round in 0..rounds {
        let mut case = if hard.is_empty() {
            any_case(&mut rng, round % 2 == 0)
        } else {
            hard[round]
        };
        case.form = BlendForm::Chamfer;
        let Ok((fit, _)) = case.fitted(run) else {
            continue;
        };
        let surface = blend_surface(&case, fit);
        let fit = surface.approx().unwrap().fit();
        for foot in FEET {
            let k = foot.index();
            seen += 1;
            // Off the fit's own feet, a few 1e-3 of a metre apart, so ε is
            // nothing to them; the normal is the oracle's.
            let up = |u: f64| {
                let p = fit.eval(u, k as f64);
                let q = fit.eval(u, 1.0 - k as f64);
                (q - p).dot(case.bodies[k].foot(p).1) / case.length
            };
            let at = |i: u32| f64::from(i) / 4096.0;
            let lo = (0..=4096).map(|i| up(at(i))).fold(f64::INFINITY, f64::min);
            let hi = (0..=4096)
                .map(|i| up(at(i)))
                .fold(f64::NEG_INFINITY, f64::max);
            if !(lo < -1e-3 && hi > 1e-3) {
                continue;
            }
            turning += 1;
            let edge = Edge::of(surface.clone(), case.bodies[k].surface(), foot);
            let crease = |span| {
                let certified = edge.certify(&edge.row, span).is_ok();
                let v = edge.wedge([FaceSense::ALONG, FaceSense::ALONG], span);
                (certified, matches!(v, WedgeVerdict::Crease { .. }), v)
            };
            let whole = crease((0.0, 1.0));
            println!(
                "{foot:?} sine {lo:.3}..{hi:.3} certified {} crease {} {case:?}",
                whole.0, whole.1
            );
            wrong_whole += u32::from(whole.0 && whole.1);
            // A piece whose last eleventh holds the turn.
            for i in 0..4096 {
                if up(at(i)) * up(at(i + 1)) < 0.0 {
                    for reach in [0.05f64, 0.1, 0.2, 0.4] {
                        let (a, b) = (at(i) - reach, at(i) + reach * 0.1);
                        if a > 0.0 && b < 1.0 {
                            let got = crease((a, b));
                            println!(
                                "   piece {a:.4}..{b:.4}: sine {:.3} -> {:.3} certified {} crease {}",
                                up(a),
                                up(b),
                                got.0,
                                got.1
                            );
                            wrong_piece += u32::from(got.0 && got.1);
                        }
                    }
                    break;
                }
            }
        }
    }
    println!(
        "{seen} feet, {turning} turn, whole read one crease {wrong_whole}, pieces {wrong_piece}"
    );
}

/// P7. The same by the kernel's own reading: the edge whole reads one
/// crease, and two pieces of it read creases that turn opposite ways.
#[test]
fn rev_m_one_crease_that_turns_both_ways() {
    let eps = Tol::witness().eps();
    let z = Vec3::unit_z();
    let axis = |x: f64, y: f64, z: f64| Vec3::new(x, y, z).normalize();
    let wall = Body::Cylinder(Point3::origin(), z, 1.0);
    let ring = Body::Ring(
        Point3::new(0.953, -0.353, -0.072),
        axis(0.587, 0.222, 0.779),
        0.133,
        0.1,
    );
    let other = Body::Ring(
        Point3::new(1.4165, -0.6123, 0.8736),
        axis(-0.1938, -0.8883, 0.4163),
        1.2482,
        0.5716,
    );
    for (ring, length, near) in [
        (ring, 0.0124, Point3::new(0.8495, -0.52, 0.054)),
        (other, 0.458, Point3::new(0.0, 0.0, 0.0)),
    ] {
        let near = if length > 0.1 {
            // Any point of the crossing.
            (0..100_000)
                .map(|i| {
                    let t = f64::from(i);
                    Point3::new((t * 0.37).cos(), (t * 0.37).sin(), (t * 1e-4) % 4.0 - 2.0)
                })
                .min_by(|a, b| ring.distance(*a).abs().total_cmp(&ring.distance(*b).abs()))
                .unwrap()
        } else {
            near
        };
        let case = Case {
            form: BlendForm::Chamfer,
            bodies: [ring, wall],
            sides: [NormalSide::Against; 2],
            length,
            near,
        };
        let fit = match case.fitted(eps) {
            Ok((fit, _)) => fit,
            Err(e) => {
                println!("no fit {e:?}");
                continue;
            }
        };
        let surface = blend_surface(&case, fit);
        let edge = Edge::of(surface.clone(), ring.surface(), BlendFoot::First);
        let fit = surface.approx().unwrap().fit();
        let up = |u: f64| {
            let p = fit.eval(u, 0.0);
            (fit.eval(u, 1.0) - p).dot(ring.foot(p).1) / length
        };
        let at = |i: u32| f64::from(i) / 4096.0;
        let turn = (0..4096).find(|i| up(at(*i)) <= 0.0 && up(at(*i + 1)) > 0.0);
        let back = (0..4096).find(|i| up(at(*i)) > 0.0 && up(at(*i + 1)) <= 0.0);
        println!("rises at {:?}, falls at {:?}", turn.map(at), back.map(at));
        let said = |what: &str, span: (f64, f64)| {
            println!(
                "{what} {span:?}: sine {:.3}, {:.3}, certified {}, {:?}",
                up(span.0),
                up(span.1),
                edge.certify(&edge.row, span).is_ok(),
                match edge.wedge([FaceSense::ALONG, FaceSense::ALONG], span) {
                    WedgeVerdict::Crease { convexity, .. } => format!("{convexity:?}"),
                    v => format!("{v:?}"),
                }
            );
        };
        said("whole", (0.0, 1.0));
        if let (Some(a), Some(b)) = (turn.map(at), back.map(at)) {
            let wide = b - a;
            said("inside the turn", (a + 0.2 * wide, b - 0.2 * wide));
            said("before it", (0.2 * a, 0.8 * a));
            said("after it", (b + 0.2 * (1.0 - b), b + 0.8 * (1.0 - b)));
        }
    }
}
