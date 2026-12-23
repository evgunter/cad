//! **The end rule's run, its two ends read in either order, against the
//! ascending reading it replaced** (never-merge review rows): one random
//! search over a line, a circle, an ellipse and a spline against a plane,
//! a sphere, a cylinder and a torus, at `f64` and at `Interval`, each end
//! landing within the zero, in the gap, off, and (at `Interval`) wide.
#![allow(
    clippy::unwrap_used,
    clippy::panic,
    clippy::disallowed_methods,
    clippy::expect_used
)]

use std::collections::BTreeMap;

use geom::{Curve3, Frame, Surface};
use geom_core::bisect::{Budget, Step, bisect_within};
use geom_core::k_stats::{self, decide};
use geom_core::{Band, Bounds, Decide, Interval, Margin, Point3, Sign, Size, Tol, UnitVec3, Vec3};
use test_utils::fuzz;

use super::carrier_distance::{
    Run, RunReading, distance, piece_curl, piece_range, reach, run_reading, slope_along,
};

/// The reading at the merge base `312541cf0`, its text kept.
fn ascending_reading<T: Decide>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    run: (T, T),
    band: Band,
) -> RunReading {
    let Some(rho) = reach(surface) else {
        return RunReading::Unread;
    };
    let dist = |q: Point3<T>| distance(surface, q).map(|(dist, _, normal)| (dist, normal));
    let run = super::ascending(run);
    let mut an_end_in_the_gap = false;
    for end in [run.0, run.1] {
        if let Some((dist, _)) = dist(carrier.eval(end)) {
            match decide("curve_face_end_run_at", Margin::of(dist), band) {
                Ok(Sign::Zero) => {}
                Ok(_) => return RunReading::Off,
                Err(_) => an_end_in_the_gap = true,
            }
        }
    }
    let speed = geom::carrier_speed::speed_between(carrier, run.0, run.1).1;
    let bend = geom::carrier_speed::curvature_hi_over(carrier, run);
    let piece = |(a, b): (T, T)| {
        let mid = geom::mid_param(a, b);
        let Some((dist, normal)) = dist(carrier.eval(mid)) else {
            return Step::Stop(RunReading::Uncertified(None));
        };
        match decide("curve_face_end_run_at", Margin::of(dist), band) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Step::Stop(RunReading::Off),
            Err(diag) => return Step::Stop(RunReading::Uncertified(Some(diag))),
        }
        let ell = geom_core::bisect::reach(speed, (a, b));
        let curl = piece_curl(rho, bend, dist, ell, |axis_gap| {
            matches!(
                decide("curve_face_end_run_off_axis", Margin::of(axis_gap), band),
                Ok(Sign::Positive)
            )
        });
        let (_, bound) = piece_range(dist, slope_along(normal, carrier.deriv(mid)), ell, curl);
        match decide("curve_face_end_run", Margin::of(bound), band) {
            Ok(Sign::Zero) => Step::Settled,
            _ => Step::Halve([(a, mid), (mid, b)]),
        }
    };
    let (walk, record) = k_stats::detached(|| bisect_within([run], &mut Budget::new(64), piece));
    let reading = match walk {
        Ok(None) => RunReading::On,
        Ok(Some(stop)) => stop,
        Err(_) => RunReading::Uncertified(None),
    };
    let reading = match reading {
        RunReading::Uncertified(_) if an_end_in_the_gap => RunReading::Off,
        other => other,
    };
    if reading == RunReading::On {
        k_stats::splice(record);
    } else {
        k_stats::splice_superseded(record);
    }
    reading
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// How an end reads: `0` zero, `-` gap or undecided, `x` off.
fn end_class<T: Decide>(s: &Surface<T>, c: &Curve3<T>, t: T, band: Band) -> &'static str {
    let (read, _) = k_stats::detached(|| {
        decide(
            "curve_face_end_run_at",
            Margin::of(distance(s, c.eval(t)).unwrap().0),
            band,
        )
    });
    match read {
        Ok(Sign::Zero) => "zero",
        Ok(_) => "off",
        Err(_) => "open",
    }
}

type Tally = BTreeMap<(&'static str, &'static str, &'static str), usize>;

/// Old and new agree, whichever end is called the root; the record's
/// escalations are none where the run is off by a decided end, and one
/// named for the question where an end is open and none is off.
fn agree<T: Decide>(
    what: &str,
    s: &Surface<T>,
    c: &Curve3<T>,
    (a, b): (T, T),
    nested: bool,
    band: Band,
    tally: &mut Tally,
    lane: &'static str,
) -> (RunReading, Vec<k_stats::Verdict>, usize) {
    let (old, was) = k_stats::detached(|| ascending_reading(s, c, (a, b), band));
    let ends = (end_class(s, c, a, band), end_class(s, c, b, band));
    *tally.entry((lane, ends.0, ends.1)).or_default() += 1;
    let mut last = None;
    for run in [Run { root: a, end: b }, Run { root: b, end: a }] {
        let (new, record) = k_stats::detached(|| run_reading(s, c, run, band));
        let got: Vec<_> = record
            .recorded()
            .escalations
            .iter()
            .map(k_stats::Escalation::predicate)
            .collect();
        let old_got = was.recorded().escalations.len();
        let off = ends.0 == "off" || ends.1 == "off";
        let open = ends.0 == "open" || ends.1 == "open";
        if nested {
            // The two parameters' enclosures nest, so their `min` and `max`
            // are neither: the old reading read those, the new reads the
            // ends. Its answer moves two ways only: off by the narrower
            // end, decided; or a refusal read as not joined, the wider end
            // open, with the question's escalation left on the record.
            *tally.entry((lane, "nested", "all")).or_default() += 1;
            if old != new {
                assert_eq!(new, RunReading::Off, "{what} {ends:?}: was {old:?}");
                assert!(off || (open && !got.is_empty()), "{what} {ends:?}");
                let was = match old {
                    RunReading::On => "On",
                    RunReading::Uncertified(_) => "Uncertified",
                    RunReading::Off | RunReading::Unread => "other",
                };
                let by = if off {
                    "moved, an end off"
                } else {
                    "moved, an end open"
                };
                *tally.entry((lane, was, by)).or_default() += 1;
            }
        } else {
            assert_eq!(old, new, "{what} {ends:?}");
            if off {
                assert!(got.is_empty(), "{what} {ends:?}: {got:?}");
            } else if open {
                assert_eq!(got.first(), Some(&"curve_face_end_run_off"), "{what}");
                // What the pieces left is what they left before.
                let of_ends = usize::from(ends.0 == "open") + usize::from(ends.1 == "open");
                assert_eq!(got.len() - 1, old_got - of_ends, "{what} {ends:?}: {got:?}");
            } else {
                assert_eq!(got.len(), old_got, "{what} {ends:?}: {got:?}");
            }
        }
        let here = (new, record.recorded().verdicts.clone(), got.len());
        if let Some((_, verdicts, count)) = &last {
            assert_eq!(
                (verdicts, count),
                (&here.1, &here.2),
                "{what}: the order shows"
            );
        }
        last = Some(here);
    }
    last.unwrap()
}

fn unit(rng: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if v.norm() > 0.2 && v.norm() < 1.0 {
            return v.normalize();
        }
    }
}

#[test]
fn a_run_reads_as_the_ascending_order_read_it() {
    let band = band();
    let (zero, wide) = (band.zero(), band.escalate());
    let mut rng = fuzz::start("review_end_run");
    let mut tally = Tally::new();
    let (mut both_off, mut parted) = (0, 0);
    for i in 0..fuzz::scaled(4000) {
        // A surface, and a point of it with its normal.
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let r = rng.log_uniform(0.05, 20.0);
        let kind = i % 4;
        let surface: Surface<f64> = match kind {
            0 => Surface::Plane { frame },
            1 => Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(r, Tol::witness()),
            },
            2 => Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(r, Tol::witness()),
            },
            _ => Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(r, r * rng.range(0.05, 0.95), Tol::witness()),
            },
        };
        let (u, v) = (rng.range(-3.0, 3.0), rng.range(-1.2, 1.2));
        let p = surface.eval(u, v);
        let (_, p, n) = distance(&surface, p).unwrap();
        // A direction nearly along the surface: its slope off the tangent
        // plane so the far end lands about the band, or anywhere.
        let run = rng.log_uniform(1e-8, 3.0);
        let t = n.cross(unit(&mut rng)).normalize();
        let rise =
            rng.log_uniform(0.05 * zero, 50.0 * wide) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let slope = if rng.below(5) == 0 {
            rng.range(-0.9, 0.9)
        } else {
            (rise / run).clamp(-0.9, 0.9)
        };
        let dir = (t + n * slope).normalize();
        // The near end off the surface by any amount about the band.
        let lift = match rng.below(3) {
            0 => 0.0,
            _ => rng.log_uniform(0.05 * zero, 20.0 * wide),
        };
        let start = p + n * lift;
        let side = n.cross(t);
        let (curve, t0, t1): (Curve3<f64>, f64, f64) = match rng.below(4) {
            0 => (Curve3::line(start, UnitVec3::squared(dir)), 0.0, run),
            k @ (1 | 2) => {
                let big = rng.log_uniform(0.1, 10.0);
                let bend = if rng.below(2) == 0 { side } else { n * -1.0 };
                let uref = (bend - dir * bend.dot(dir)).normalize() * -1.0;
                let f = Frame::new(start - uref * big, uref.cross(dir), uref);
                let c = if k == 1 {
                    Curve3::Circle(geom::Circle::new(f, Size::fixture(big)))
                } else {
                    Curve3::Ellipse(geom::Ellipse::new(
                        f,
                        Size::fixture(big),
                        Size::fixture(big * rng.range(0.3, 1.0)),
                    ))
                };
                (c, 0.0, (run / big).min(3.0))
            }
            _ => {
                use geom_core::spline::KnotVector;
                let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
                let control = vec![
                    start,
                    start + dir * (run * 0.5) + side * (run * rng.range(-0.2, 0.2)),
                    start + dir * run,
                ];
                let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap();
                (Curve3::Nurbs(std::sync::Arc::new(net)), 0.0, 1.0)
            }
        };
        // The run told either way round.
        let what = format!("{} #{i} kind {kind}", fuzz::replay());
        let (at, verdicts, open) = agree(
            &what,
            &surface,
            &curve,
            (t0, t1),
            false,
            band,
            &mut tally,
            "f64",
        );
        // The same at `Interval`, each parameter over a width of its own.
        let point = |x: f64| Interval::from_bounds(x, x);
        let (s, c) = (
            surface.fixture_at(geom_core::lift::Stated(&point)),
            curve.fixture_at(geom_core::lift::Stated(&point)),
        );
        let mut width = |t: f64| {
            let w = match rng.below(3) {
                0 => 0.0,
                _ => rng.log_uniform(1e-10, 1e-5) * (t1 - t0).max(1e-3),
            };
            match curve {
                Curve3::Nurbs(_) => Interval::from_bounds((t - w).max(0.0), (t + w).min(1.0)),
                _ => Interval::from_bounds(t - w, t + w),
            }
        };
        let mut run = (width(t0), width(t1));
        // One case in four, one end's enclosure about the other's whole.
        if i % 16 < 4 {
            let past = (t1 - t0) * rng.log_uniform(1e-3, 1.0);
            let (lo, hi) = (run.1.lo() - past, run.1.hi() + past);
            run.0 = match curve {
                Curve3::Nurbs(_) => Interval::from_bounds(lo.max(0.0), hi.min(1.0)),
                _ => Interval::from_bounds(lo, hi),
            };
        }
        let holds = |a: Interval, b: Interval| a.lo() <= b.lo() && b.hi() <= a.hi();
        let nested = holds(run.0, run.1) || holds(run.1, run.0);
        let (boxed, boxed_verdicts, boxed_open) =
            agree(&what, &s, &c, run, nested, band, &mut tally, "box");
        // Both lanes, each decided at an end: one verdict, the same one.
        if open == 0 && boxed_open == 0 && at == RunReading::Off && boxed == RunReading::Off {
            both_off += 1;
            if verdicts != boxed_verdicts {
                parted += 1;
            }
        }
    }
    println!("{tally:#?}");
    println!("both lanes off: {both_off}, records apart: {parted}");
    assert_eq!(parted, 0, "the lanes' records part");
}

/// **Two open ends are one question**: a line `3ε` off a plane from end to
/// end, whichever end is called the root. Red with an escalation an end.
#[test]
fn two_open_ends_escalate_once() {
    let band = band();
    let plane = Surface::Plane {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let line = Curve3::line(
        Point3::new(0.0, 0.0, 3.0 * band.zero()),
        UnitVec3::squared(Vec3::unit_x()),
    );
    for run in [
        Run {
            root: 0.0,
            end: 1.0,
        },
        Run {
            root: 1.0,
            end: 0.0,
        },
    ] {
        let (read, record) = k_stats::detached(|| run_reading(&plane, &line, run, band));
        assert_eq!(read, RunReading::Off);
        let open: Vec<_> = record
            .recorded()
            .escalations
            .iter()
            .map(k_stats::Escalation::predicate)
            .collect();
        assert_eq!(open, ["curve_face_end_run_off"]);
    }
}
