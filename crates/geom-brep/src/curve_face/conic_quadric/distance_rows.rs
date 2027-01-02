//! **A conic read by its distance from a sphere or a round wall** (the door's
//! module docs, "Against a sphere or a round wall"): every answer of
//! [`cross`] judged against the exact oracle
//! ([`crate::curve_face::conic_oracle::exact`]), where the surface is far
//! smaller or larger than the conic, where the conic is within a few bands of
//! the surface round its whole turn, and where it has two near points.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::collections::BTreeMap;

use crate::curve_face::conic_oracle::{exact, extremes, settled_outside, unit};
use crate::curve_face::cross::MeetingKind;
use crate::curve_face::{Pose, cross};
use crate::curve_pair::Span;
use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Size, Vec3};
use test_utils::fuzz;

test_utils::gated_to![
    "crates/geom-brep/src/conic_distance.rs",
    "crates/geom-brep/src/conic_distance/turned.rs",
    "crates/geom-brep/src/curve_face/conic_quadric.rs",
    "crates/geom-brep/src/curve_face/conic_oracle.rs",
    "crates/geom-brep/src/curve_face/pose.rs",
    "crates/geom-brep/src/half_angle.rs",
];

const EPS: [f64; 3] = [1e-6, 1e-9, 1.37e-12];

fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

fn radius(r: f64) -> geom::Radius<f64> {
    geom::Radius::fixture(r, geom_core::Tol::witness())
}

/// How far past `eps` an answer's distance may stand: the oracle's own rounding,
/// the coordinates', and what the residual `δ·(1 + δ/2r)` that a point is held
/// by has over the distance `δ` on a small surface.
fn slack(carrier: &Curve3<f64>, surface: &Surface<f64>, eps: f64) -> f64 {
    let (frame, r) = match surface {
        Surface::Cylinder { frame, radius } | Surface::Sphere { frame, radius } => {
            (frame, radius.get())
        }
        other => panic!("{other:?}"),
    };
    let far = |p: Point3<f64>| (p - Point3::origin()).norm();
    let size = far(frame.origin()) + far(carrier.eval(0.0)) + far(carrier.eval(2.0)) + r;
    0.002 * eps + eps.powi(2) / r + 8.0 * f64::EPSILON * size
}

/// What `cross` answers, `"2t 1x"` for two touches and a crossing, or what the
/// oracle holds against it.
fn judged(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    truth: &exact::Truth,
    arc: (f64, f64),
    eps: f64,
) -> Result<String, String> {
    let Ok(got) = cross(&Span::new(carrier, arc), surface, band(eps)) else {
        return Ok("refused".into());
    };
    let edge = eps + slack(carrier, surface, eps);
    if matches!(got.pose, Pose::Lies(_)) {
        let (lo, hi) = extremes(|t| truth.distance_at(t), arc.0, arc.1);
        return if lo.abs().max(hi.abs()) <= edge {
            Ok("lies".into())
        } else {
            Err(format!("lies, and runs over [{lo:e}, {hi:e}]"))
        };
    }
    let touches = got
        .meetings
        .iter()
        .filter(|m| matches!(m.kind, MeetingKind::Touch { .. }))
        .count();
    let of = (&truth.roots[..], |t| truth.distance_at(t));
    let edge = Band::new(edge, 10.0 * eps).unwrap();
    settled_outside(&got.meetings, &[], of, carrier, arc, edge)
        .map(|_| format!("{touches}t {}x", got.meetings.len() - touches))
        .map_err(|why| format!("{why}: {:?}", got.meetings))
}

/// What each pose answered, and the answers that the oracle refused.
#[derive(Default)]
struct Tally {
    said: BTreeMap<String, usize>,
    wrong: Vec<String>,
}

impl Tally {
    /// Each of `arcs` of one conic.
    fn read(
        &mut self,
        label: &str,
        (c, s): (&Curve3<f64>, &Surface<f64>),
        arcs: &[(f64, f64)],
        eps: f64,
    ) {
        let truth = exact::truth(c, s);
        for &arc in arcs {
            let said = judged(c, s, &truth, arc, eps)
                .map_err(|why| format!("ε {eps:e}, {arc:?}: {why}\n  {c:?} on {s:?}"));
            self.note(label, said);
        }
    }

    fn note(&mut self, label: &str, said: Result<String, String>) {
        match said {
            Ok(said) => *self.said.entry(said).or_default() += 1,
            Err(why) => self.wrong.push(format!("{label}, {why}")),
        }
    }

    /// No answer wrong, and at least `least` of each named one given.
    fn holds(&self, least: &[(&str, usize)]) {
        println!("{:?}", self.said);
        assert!(
            self.wrong.is_empty(),
            "{} wrong ({}):\n{}",
            self.wrong.len(),
            fuzz::replay(),
            self.wrong.join("\n")
        );
        for &(said, least) in least {
            let got = self.said.get(said).copied().unwrap_or_default();
            assert!(got >= least, "{got} answers of {said}, {:?}", self.said);
        }
    }
}

/// **A large rim beside a wall or a sphere far thinner than it is answered**,
/// clear of it by metres, and crossing it twice where its centre stands on the
/// rim.
#[test]
fn a_rim_far_larger_than_the_surface_is_answered() {
    for (eps, rho, r) in [
        (1e-9, 10.0, 1e-4),
        (1e-9, 100.0, 1e-2),
        (2e-12, 1.0, 1e-3),
        (2e-12, 10.0, 1e-3),
    ] {
        let rim = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            Size::fixture(rho),
            Vec3::unit_x(),
        );
        for (at, want) in [(0.25 * rho, "0t 0x"), (rho, "0t 2x")] {
            let frame = geom::Frame::new(Point3::new(at, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
            for surface in [
                Surface::Cylinder {
                    frame,
                    radius: radius(r),
                },
                Surface::Sphere {
                    frame,
                    radius: radius(r),
                },
            ] {
                let got = judged(
                    &rim,
                    &surface,
                    &exact::truth(&rim, &surface),
                    (-1.0, TAU - 1.0),
                    eps,
                );
                assert_eq!(
                    got.as_deref(),
                    Ok(want),
                    "ε {eps:e}, rim {rho}, {surface:?}"
                );
            }
        }
    }
}

/// A conic of 1 mm to 1 km that grazes a sphere or a wall, for the two rows
/// below: itself, the surface, two spans about the graze, and what was drawn.
type Graze = (Curve3<f64>, Surface<f64>, [(f64, f64); 2], String);

fn graze(rng: &mut fuzz::Rng, eps: f64) -> Graze {
    let rho = rng.log_uniform(1e-3, 1e3);
    // A radius is a length past the run's band.
    let least = 20.0 * eps.max(geom_core::Tol::witness().get().eps);
    let r = (rho * rng.log_uniform(1e-6, 1e3)).max(least);
    let axis = unit(|lo, hi| rng.range(lo, hi));
    let across = axis.orthonormal_basis().0;
    let o = Point3::origin() + unit(|lo, hi| rng.range(lo, hi)) * rng.log_uniform(0.1, 10.0);
    let frame = geom::Frame::new(o, axis, across);
    let sign = if rng.below(2) == 0 { -1.0 } else { 1.0 };
    let depth = sign * eps * rng.log_uniform(0.1, 1e4);
    let inside = rng.below(2) == 0;
    let off = if inside {
        r - rho + depth
    } else {
        r + rho - depth
    };
    let lean = [0.0, rng.log_uniform(1e-9, 1.0)][rng.below(2)];
    let normal = (axis + unit(|lo, hi| rng.range(lo, hi)) * lean).normalize();
    let u = (across - normal * across.dot(normal)).normalize();
    let wall = rng.below(2) == 0;
    // The conic's far or near point stands `depth` past the surface.
    let along = if wall { across } else { u };
    let near = o + along * off - along * rho * if inside { -1.0 } else { 1.0 };
    let centre = near + u * rho * if inside { -1.0 } else { 1.0 };
    let at = geom::Frame::new(centre, normal, u);
    let carrier = if rng.below(2) == 0 {
        Curve3::Circle(geom::Circle::new(at, Size::fixture(rho)))
    } else {
        let b = rho * (1.0 - rng.log_uniform(1e-9, 0.9));
        Curve3::Ellipse(geom::Ellipse::new(at, Size::fixture(rho), Size::fixture(b)))
    };
    let surface = if wall {
        Surface::Cylinder {
            frame,
            radius: radius(r),
        }
    } else {
        Surface::Sphere {
            frame,
            radius: radius(r),
        }
    };
    let vertex = if inside { 0.0 } else { core::f64::consts::PI };
    let arcs = [
        (vertex - 1.0, vertex + 1.0),
        (vertex - 1.0, vertex - 1.0 + TAU),
    ];
    let label = format!("depth {:.2} ε, inside {inside}", depth / eps);
    (carrier, surface, arcs, label)
}

/// **A conic beside a surface of any size is answered truly or not at all**:
/// circles and ellipses of 1 mm to 1 km that graze a sphere or a wall whose
/// radius is from a millionth of theirs to a thousand times it, from inside or
/// outside, by a depth or a clearance of a tenth of the band up, at any lean.
///
/// Mutant: the whole turn's least distance read as the root of a difference of
/// squares (`ConicDistance::round_the_turn`), red: a crossing of a small sphere
/// answers none.
#[test]
fn a_conic_beside_a_surface_of_any_size_is_answered_truly() {
    let mut rng = fuzz::start("conic_quadric::any_size");
    let mut tally = Tally::default();
    for eps in EPS {
        for _ in 0..fuzz::scaled(400) {
            let (carrier, surface, arcs, label) = graze(&mut rng, eps);
            // Coordinates that round by more than the band hold no such pose.
            if slack(&carrier, &surface, eps) < eps {
                tally.read(&label, (&carrier, &surface), &arcs, eps);
            }
        }
    }
    let n = fuzz::scaled(1);
    tally.holds(&[("0t 0x", 100 * n), ("0t 2x", 100 * n), ("1t 0x", 20 * n)]);
}

/// **Either bound of a cell answers truly, and alike**: the walk of a conic read
/// as it is, by the fourth derivative wherever a cell is shown off the spine, and
/// read by the conic's top speed on every cell. The oracle holds both, and where
/// both answer they find as many meetings. By speed alone no piece is shown to
/// turn or to climb, so what meets the surface is refused, and a miss is found.
///
/// On one cell, the two bounds hold the distance at every point of it. Red where
/// the speed is halved.
#[test]
fn either_bound_of_a_cell_answers_truly() {
    use crate::conic_distance::{ConicDistance, Surface as Of, by_speed};
    let mut rng = fuzz::start("conic_quadric::either_bound");
    let (mut read, mut by_speed_alone) = (Tally::default(), Tally::default());
    let mut cells = 0;
    for eps in EPS {
        for _ in 0..fuzz::scaled(60) {
            let (carrier, surface, arcs, label) = graze(&mut rng, eps);
            if slack(&carrier, &surface, eps) >= eps {
                continue;
            }
            let truth = exact::truth(&carrier, &surface);
            for arc in arcs {
                let ask = || judged(&carrier, &surface, &truth, arc, eps);
                let (one, other) = (ask(), by_speed::forcing(ask));
                if let (Ok(one), Ok(other)) = (&one, &other) {
                    assert!(
                        one == other || one == "refused" || other == "refused",
                        "{label}: {one} and by speed {other}"
                    );
                }
                read.note(&label, one);
                by_speed_alone.note(&label, other);
            }
            let conic = carrier.conic().unwrap();
            let distance = ConicDistance::new(&conic, Of::of(&surface).unwrap());
            for _ in 0..8 {
                let (m, w) = (rng.range(0.0, TAU), rng.log_uniform(1e-4, 0.2));
                let Some(fourth) = distance.fourth(m, w) else {
                    continue;
                };
                cells += 1;
                let jet = distance.jet(m);
                let round = slack(&carrier, &surface, eps);
                for k in -4..=4 {
                    let h = w * f64::from(k) / 4.0;
                    let at = truth.distance_at(m + h);
                    let taylor = jet[0] + h * (jet[1] + h * (jet[2] / 2.0 + h * jet[3] / 6.0));
                    assert!((at - taylor).abs() <= fourth * h.powi(4) / 24.0 + round);
                    assert!((at - jet[0]).abs() <= distance.slope_hi() * h.abs() + round);
                }
            }
        }
    }
    let n = fuzz::scaled(1);
    read.holds(&[("0t 2x", 10 * n), ("1t 0x", 2 * n)]);
    by_speed_alone.holds(&[("0t 0x", 10 * n), ("refused", 10 * n)]);
    assert!(cells > 100 * n, "{cells}");
}

/// **A conic that swings by a few bands, and one with two near points, are
/// answered truly or not at all**: a circle square to a wall, of its radius to
/// a few ε and as far off its axis, whose distance bends both ways within the
/// band; and an ellipse whose two flat points graze the wall at depths a few ε
/// apart, which touches it twice, or touches and crosses. Each is asked over
/// the turn, over arcs about a near point and over arcs that end beside one.
#[test]
fn a_conic_within_a_few_bands_of_a_wall_is_answered_truly() {
    const STEPS: [f64; 13] = [
        0.0, 0.3, 0.5, 0.9, 1.0, 1.1, 2.0, 5.0, 9.0, 9.9, 10.1, 11.0, 15.0,
    ];
    let mut rng = fuzz::start("conic_quadric::few_bands");
    let (mut swings, mut pairs) = (Tally::default(), Tally::default());
    for eps in EPS {
        for k in 0..fuzz::scaled(100) {
            let r = rng.log_uniform(0.05, 5.0);
            let axis = unit(|lo, hi| rng.range(lo, hi));
            let across = axis.orthonormal_basis().0;
            let o = Point3::origin() + unit(|lo, hi| rng.range(lo, hi));
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(o, axis, across),
                radius: radius(r),
            };
            let d = eps * STEPS[rng.below(13)];
            let c = eps * STEPS[rng.below(13)] * if rng.below(2) == 0 { -1.0 } else { 1.0 };
            let at = geom::Frame::new(
                o + axis * rng.range(-2.0, 2.0) + across * d,
                axis,
                axis.cross(across).normalize(),
            );
            let flat = Size::fixture(r + c);
            let (tally, carrier) = if k % 2 == 0 {
                (&mut swings, Curve3::Circle(geom::Circle::new(at, flat)))
            } else {
                let long = Size::fixture(r * rng.range(1.05, 6.0));
                (
                    &mut pairs,
                    Curve3::Ellipse(geom::Ellipse::new(at, long, flat)),
                )
            };
            let run = (2.0 * eps / r).sqrt();
            let low = FRAC_PI_2;
            let arcs = [
                (-0.1, TAU - 0.1),
                (low - 0.5, low + rng.range(0.6, 2.0)),
                (low, low + rng.range(0.1, 2.5)),
                (low - rng.range(0.1, 2.5), low + run * rng.range(-4.0, 4.0)),
            ];
            let label = format!("off the axis {:.1} ε, {:.1} ε wide", d / eps, c / eps);
            tally.read(&label, (&carrier, &wall), &arcs, eps);
        }
    }
    let n = fuzz::scaled(1);
    swings.holds(&[("lies", 5 * n), ("0t 0x", 5 * n), ("1t 0x", 2 * n)]);
    pairs.holds(&[("2t 0x", 2 * n), ("1t 2x", 1), ("0t 4x", 1)]);
}

/// **An arc within the band of a wall lies on it, though its conic does not**:
/// ellipses a few ε across that touch the wall at one end of their long axis, whose
/// turn leaves it by up to nine ε, over an arc about that end which stays
/// within ε. The turn's own pose decides none of them, and each is read by the
/// distance along its arc.
#[test]
fn an_arc_in_the_band_of_a_wall_lies_on_it_where_its_conic_does_not() {
    let mut rng = fuzz::start("conic_quadric::arc_in_band");
    for eps in EPS {
        let mut held = 0;
        for _ in 0..fuzz::scaled(400) {
            let axis = unit(|lo, hi| rng.range(lo, hi));
            let (x, y) = axis.orthonormal_basis();
            let r = rng.log_uniform(1e-3, 1.0);
            let (sin, cos) = rng.range(0.0, TAU).sin_cos();
            let o = Point3::new(0.1, -0.2, 0.3);
            let wall = Surface::Cylinder {
                frame: geom::Frame::new(o, axis, x),
                radius: radius(r),
            };
            let normal = unit(|lo, hi| rng.range(lo, hi));
            let along = normal.orthonormal_basis().0;
            let long = eps * rng.log_uniform(1.0, 20.0);
            let short = long / rng.range(1.0, 6.0);
            let near = o + (x * cos + y * sin) * r;
            let ellipse = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(near - along * long, normal, along),
                Size::fixture(long),
                Size::fixture(short),
            ));
            let arc = (-rng.range(0.5, 3.0), rng.range(0.5, 3.0));
            let far = |from: f64, to: f64| {
                let off = |k: u32| {
                    let d = ellipse.eval(from + (to - from) * f64::from(k) / 64.0) - o;
                    ((d - axis * d.dot(axis)).norm() - r).abs() / eps
                };
                (0..=64).map(off).fold(0.0, f64::max)
            };
            if far(arc.0, arc.1) > 0.95 || !(1.05..=9.0).contains(&far(0.0, TAU)) {
                continue;
            }
            let truth = exact::truth(&ellipse, &wall);
            held += 1;
            let read = judged(&ellipse, &wall, &truth, arc, eps);
            assert_eq!(read.as_deref(), Ok("lies"), "ε {eps:e}, r {r:e}, {arc:?}");
            if held == fuzz::scaled(1) {
                break;
            }
        }
        assert!(held > 0, "ε {eps:e}: none drawn");
    }
}

/// **A full turn whose seam lies inside a touch is read**, and the judge counts
/// its two true roots, one to either side of the seam, by their copies nearest
/// the end that holds them: a circle square to a wall twice as wide, which it
/// passes by 0.3 ε at one point.
#[test]
fn a_full_turn_seamed_inside_a_touch_is_read() {
    for eps in EPS {
        let frame = |x: f64| {
            let (z, x_axis) = (Vec3::unit_z(), Vec3::unit_x());
            geom::Frame::new(Point3::new(x, 0.0, 0.0), z, x_axis)
        };
        let wall = Surface::Cylinder {
            frame: frame(0.0),
            radius: radius(1.0),
        };
        let circle = Curve3::Circle(geom::Circle::new(
            frame(0.5 + 0.3 * eps),
            Size::fixture(0.5),
        ));
        let truth = exact::truth(&circle, &wall);
        assert_eq!(truth.roots.len(), 2, "ε {eps:e}: {:?}", truth.roots);
        // Half the angle between the two roots.
        let half = (2.4 * eps).sqrt();
        for part in [-0.9, -0.3, 0.0, 0.3, 0.9] {
            let arc = (part * half, part * half + TAU);
            let read = judged(&circle, &wall, &truth, arc, eps);
            assert_ne!(read.as_deref(), Ok("refused"), "ε {eps:e}, {part}");
            assert!(read.is_ok(), "ε {eps:e}, {part}: {read:?}");
        }
    }
}

/// **A touch within ε of a span's end is that end's, where the end itself stands
/// past ε off**: a circle 4.8 ε across that passes a wall by 0.9 ε, over an arc
/// that starts 0.84 ε from the near point by its chord and 1.05 ε off the wall.
#[test]
fn a_touch_by_an_end_that_stands_off_the_wall_is_the_ends() {
    for eps in EPS {
        let frame = |x: f64| {
            let (z, x_axis) = (Vec3::unit_z(), Vec3::unit_x());
            geom::Frame::new(Point3::new(x, 0.0, 0.0), z, x_axis)
        };
        let wall = Surface::Cylinder {
            frame: frame(0.0),
            radius: radius(1.0),
        };
        let size = 2.4 * eps;
        let circle = Curve3::Circle(geom::Circle::new(
            frame(1.0 + 0.9 * eps + size),
            Size::fixture(size),
        ));
        let arc = (PI - 0.35, PI + 2.0);
        let truth = exact::truth(&circle, &wall);
        let off = truth.distance_at(arc.0);
        assert!(off > 1.04 * eps && off < 1.05 * eps, "ε {eps:e}: {off:e}");
        let got = cross(&Span::new(&circle, arc), &wall, band(eps)).unwrap();
        let [touch] = got.meetings.as_slice() else {
            panic!("ε {eps:e}: {got:?}");
        };
        assert!(matches!(touch.kind, MeetingKind::Touch { .. }), "ε {eps:e}");
        let held = touch.on_span.end();
        assert_eq!(held, Some(crate::curve_pair::SpanEnd::Start), "ε {eps:e}");
        let read = judged(&circle, &wall, &truth, arc, eps);
        assert!(read.is_ok(), "ε {eps:e}: {read:?}");
    }
}
