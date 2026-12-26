//! **An end the band reads in its gap owns no meeting** (C5's curve ×
//! face clause; `cross::owed_ends`, `Span::place_root`). A unit circle
//! crosses a surface shallowly, at ε 1e-12, and an arc of it stands
//! beside one crossing with one end in the band's gap (2ε to 3ε off) and
//! every point between within that: one stretch, one crossing. Whether
//! the crossing lies just past the other end or inside the span, the gap
//! end is held by no meeting and lies farther than the band's escalation
//! from the crossing, so the arc refuses on it. Each arc is built on the
//! plane door, the conic × quadric door (a sphere and a cylinder), the
//! conic × torus door and the line × quadric door (a line into a sphere),
//! the ends' distances checked first. A straight line on the plane door
//! takes the inside arc alone: an arc of it beside the crossing stands on
//! one side of the plane, within the band's escalation at both ends, and so
//! drifts by less than that. Neither its ends nor its drift settle it, and
//! the pose refuses it whole (`PoseRung::AxisParallel`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Indeterminate, Point3, Tol, Vec3};

use super::carrier_distance::{Run, RunReading, run_reading};
use super::conic_oracle::exact::truth;
use super::cross::{CrossRefusal, CrossWhy, ends_agree};
use super::{OnSpan, cross};
use crate::curve_pair::{MeetFault, Span, SpanEnd};

/// The band's zero.
const E: f64 = 1e-12;

/// The crossing's slope on the sphere and the torus.
const S: f64 = 2e-2;

fn band() -> Band {
    Band::new(E, 10.0 * E).unwrap()
}

/// The unit circle in `z = 0` about `(x, 0, 0)`.
fn unit_circle(x: f64) -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(1.0),
    ))
}

/// A carrier, a surface, the crossing's parameter, and the carrier's
/// signed distance from the surface at a parameter.
struct Pose {
    name: &'static str,
    carrier: Curve3<f64>,
    surface: Surface<f64>,
    root: f64,
    distance: Box<dyn Fn(f64) -> f64>,
}

/// A pose and its arc, as the parameters about the pose's crossing.
type Arc = (Pose, fn(f64) -> (f64, f64));

/// The designers' plane: the unit circle about the origin against the
/// plane `x = 1 − 1e-8`, its belly 1e-8 m deep, crossing it at
/// `θ ≈ ±1.414e-4` with slope about 1.414e-4.
fn plane() -> Pose {
    let depth = 1e-8;
    Pose {
        name: "the plane",
        carrier: unit_circle(0.0),
        surface: Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(1.0 - depth, 0.0, 0.0),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
        },
        root: (2.0 * depth).sqrt(),
        distance: Box::new(move |t: f64| t.cos() - (1.0 - depth)),
    }
}

/// The unit circle bulging `slope²` past the equator of radius 2 of
/// `surface` (a sphere of radius 2, or the torus R 1.5 / r 0.5), crossing
/// it at slope `slope`; its distance by the exact oracle.
fn bulging(name: &'static str, surface: Surface<f64>, slope: f64) -> Pose {
    let carrier = unit_circle(1.0 + slope * slope);
    let exact = truth(&carrier, &surface);
    let root = exact
        .roots
        .iter()
        .map(|&r| geom_core::period::Period::angle().near(r, 0.0))
        .filter(|&r| r > 0.0)
        .fold(f64::INFINITY, f64::min);
    Pose {
        name,
        carrier,
        surface,
        root,
        distance: Box::new(move |t| exact.distance_at(t)),
    }
}

fn sphere(slope: f64) -> Pose {
    let surface = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(2.0, Tol::witness()),
    };
    bulging("the sphere", surface, slope)
}

fn torus(slope: f64) -> Pose {
    let surface =
        super::conic_oracle::torus(Point3::origin(), Vec3::unit_z(), 1.5, 0.5, Tol::witness());
    bulging("the torus", surface, slope)
}

fn cylinder(slope: f64) -> Pose {
    let surface = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(2.0, Tol::witness()),
    };
    bulging("the cylinder", surface, slope)
}

/// A straight line crossing the plane `z = 0` at the origin, rising at
/// `slope`, its parameter arc length: its distance is its height.
fn line_on_the_plane(slope: f64) -> Pose {
    let carrier = Curve3::line(
        Point3::origin(),
        geom_core::UnitVec3::squared(Vec3::new((1.0 - slope * slope).sqrt(), 0.0, slope)),
    );
    let at = carrier.clone();
    Pose {
        name: "a line on the plane",
        carrier,
        surface: Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        },
        root: 0.0,
        distance: Box::new(move |t| at.eval(t).z),
    }
}

/// A straight line entering the sphere of radius 2 about the origin at
/// `(2, 0, 0)` at `slope` to its tangent plane, its parameter arc length.
fn line_into_the_sphere(slope: f64) -> Pose {
    let carrier = Curve3::line(
        Point3::new(2.0, 0.0, 0.0),
        geom_core::UnitVec3::squared(Vec3::new(-slope, (1.0 - slope * slope).sqrt(), 0.0)),
    );
    let at = carrier.clone();
    Pose {
        name: "a line into the sphere",
        carrier,
        surface: Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(2.0, Tol::witness()),
        },
        root: 0.0,
        distance: Box::new(move |t| (at.eval(t) - Point3::origin()).norm() - 2.0),
    }
}

/// The arc `params` of `pose`, its start checked to stand in the band's
/// gap and its stop to read `stop` (`"on"` within the zero, `"off"` past
/// `Kε`): `cross`'s refusal, panicking on an answer.
fn refused(pose: &Pose, what: &str, params: (f64, f64), stop: &str) -> CrossRefusal<f64> {
    let what = format!("{}, {what}", pose.name);
    let (start, end) = (
        (pose.distance)(params.0).abs(),
        (pose.distance)(params.1).abs(),
    );
    assert!(
        start > band().zero() && start <= band().escalate(),
        "{what}: the start stands in the gap, {start:e} m off"
    );
    let stop_reads = if end <= band().zero() {
        "on"
    } else if end > band().escalate() {
        "off"
    } else {
        "gap"
    };
    assert_eq!(stop_reads, stop, "{what}: the stop {end:e} m off");
    match cross(&Span::new(&pose.carrier, params), &pose.surface, band()) {
        Ok(found) => panic!(
            "{what}: refused on the start, answered {:?}",
            found.meetings
        ),
        Err(refusal) => refusal,
    }
}

/// The end's own reading against the surface, as the end pass reads it.
const END_AT: geom_core::Predicate = super::carrier_distance::EndRunRead::At.erased();

/// The run's question whether an end of it is off the surface, as the
/// root's place reads it.
const RUN_OFF: geom_core::Predicate = super::carrier_distance::EndRunRead::Off.erased();

/// **A crossing just past the stop, the start in the gap: the stop's
/// meeting is found and the arc refuses on the start.** The root's one
/// run, to the stop, is on the surface, so it is the stop's meeting; no
/// run reads the start, which the end pass reads in the gap, held by no
/// meeting and farther from the crossing than the band's escalation.
/// The designers' arc on the plane (the root 1e-9 m past the stop, the
/// start 2.1e-8 m before it), and its shape on the other doors at slope
/// 2e-2 (the stop 0.5ε off, the start 3ε). The end pass refuses the start
/// on its own reading. Red where the arc answers the stop's meeting with
/// the start silently off the surface.
#[test]
fn a_root_past_the_stop_leaves_a_gap_start_refused() {
    let arcs: [Arc; 5] = [
        (plane(), |r| (r - 2.1e-8, r - 1e-9)),
        (sphere(S), |r| (r - 3.0 * E / S, r - 0.5 * E / S)),
        (cylinder(S), |r| (r - 3.0 * E / S, r - 0.5 * E / S)),
        (torus(S), |r| (r - 3.0 * E / S, r - 0.5 * E / S)),
        (line_into_the_sphere(S), |r| {
            (r - 3.0 * E / S, r - 0.5 * E / S)
        }),
    ];
    for (pose, params) in arcs {
        let params = params(pose.root);
        let refusal = refused(&pose, "past the stop", params, "on");
        assert!(
            refusal.found.iter().any(|m| matches!(
                m.on_span,
                OnSpan::Joined {
                    end: SpanEnd::Stop,
                    ..
                }
            )),
            "{}: the stop's meeting is found, got {:?}",
            pose.name,
            refusal.found
        );
        assert!(
            refusal.escalated_over(params.0, END_AT),
            "{}: escalated over the start on its own reading, got {:?}",
            pose.name,
            refusal.windows
        );
        assert_eq!(ends_named(&refusal), [SpanEnd::Start], "{}", pose.name);
        // The same arc run the other way: the gap end is the stop.
        let (flipped, params) = (flipped(&pose.carrier), (-params.1, -params.0));
        let Err(refusal) = cross(&Span::new(&flipped, params), &pose.surface, band()) else {
            panic!("{}: refused run the other way too", pose.name);
        };
        assert_eq!(ends_named(&refusal), [SpanEnd::Stop], "{}", pose.name);
    }
}

/// The ends the refusal names in the gap ([`CrossWhy::End`]), in the
/// span's order.
fn ends_named(refusal: &CrossRefusal<f64>) -> Vec<SpanEnd> {
    refusal
        .windows
        .iter()
        .filter_map(|w| match w.why {
            CrossWhy::End { end, .. } => Some(end),
            _ => None,
        })
        .collect()
}

/// `carrier`, a unit circle or a line, run the other way: its point at
/// `-t` is `carrier`'s at `t`.
fn flipped(carrier: &Curve3<f64>) -> Curve3<f64> {
    match carrier {
        Curve3::Circle(c) => {
            let f = c.frame();
            Curve3::Circle(geom::Circle::new(
                geom::Frame::new(f.origin(), -f.axis(), f.u_ref()),
                geom_core::Size::fixture(1.0),
            ))
        }
        Curve3::Line(l) => Curve3::line(l.origin, -l.dir),
        other => panic!("a circle or a line: {other:?}"),
    }
}

/// **An end given a meeting while its vertex is decided off, and read in
/// the gap itself, is refused as that end** (`cross::ends_agree`): a line
/// rising from the plane, its answer read with each end on the plane, held
/// against the span whose end stands `3ε` up there. Red where the refusal
/// names the other end, or no end.
#[test]
fn a_met_end_in_the_gap_is_named_by_the_agreement() {
    let pose = line_on_the_plane(0.5);
    let reach = 1.0;
    let gap = 3.0 * E / 0.5;
    for (on, held, off, want) in [
        ((0.0, reach), (gap, reach), [true, false], SpanEnd::Start),
        ((-reach, 0.0), (-reach, -gap), [false, true], SpanEnd::Stop),
    ] {
        let answer = cross(&Span::new(&pose.carrier, on), &pose.surface, band());
        assert!(answer.is_ok(), "{want:?}: {answer:?}");
        let agree = ends_agree(
            &Span::new(&pose.carrier, held),
            &pose.surface,
            &answer,
            (off, false),
            band(),
        );
        assert!(
            matches!(agree, Err(CrossWhy::End { end, diag, .. })
                if end == want && diag.predicate == Some(END_AT)),
            "{want:?}: {agree:?}"
        );
    }
}

/// **The same stretch with the crossing just inside the stop refuses on
/// the start too**: the root's run to the start is in the gap at its end,
/// so whether the root joins the start turns on a run the band does not
/// read, and the root's place escalates on that run's question whether
/// its end is off. The plane's arc moved 2e-9 m; on the other doors the
/// root 0.5ε of rise inside the stop, the start 2ε off.
#[test]
fn a_root_just_inside_the_stop_refuses_on_the_gap_start() {
    let arcs: [Arc; 5] = [
        (plane(), |r| (r - 1.9e-8, r + 1e-9)),
        (sphere(S), |r| (r - 2.0 * E / S, r + 0.5 * E / S)),
        (cylinder(S), |r| (r - 2.0 * E / S, r + 0.5 * E / S)),
        (torus(S), |r| (r - 2.0 * E / S, r + 0.5 * E / S)),
        (line_into_the_sphere(S), |r| {
            (r - 2.0 * E / S, r + 0.5 * E / S)
        }),
    ];
    for (pose, params) in arcs {
        let params = params(pose.root);
        let refusal = refused(&pose, "just inside the stop", params, "on");
        assert!(
            refusal.escalated_over(params.0, RUN_OFF),
            "{}: escalated over the start on its run, got {:?}",
            pose.name,
            refusal.windows
        );
    }
}

/// **A root inside the span whose run to a gap end is nowhere decided off
/// refuses** (the inside-root case): read not joined it is inside, read
/// joined it is the start's, and the band decides neither, so the root's
/// place escalates over the run on that run's reading: its question
/// whether its end is off. The stop is decided off (1e-6 m past the root
/// on the plane, 100ε of rise on the other doors).
#[test]
fn an_inside_root_whose_run_to_a_gap_end_is_undecided_refuses() {
    let arcs: [Arc; 6] = [
        (plane(), |r| (r - 2.1e-8, r + 1e-6)),
        (sphere(S), |r| (r - 3.0 * E / S, r + 100.0 * E / S)),
        (cylinder(S), |r| (r - 3.0 * E / S, r + 100.0 * E / S)),
        (torus(S), |r| (r - 3.0 * E / S, r + 100.0 * E / S)),
        (line_on_the_plane(S), |r| {
            (r - 3.0 * E / S, r + 100.0 * E / S)
        }),
        (line_into_the_sphere(S), |r| {
            (r - 3.0 * E / S, r + 100.0 * E / S)
        }),
    ];
    for (pose, params) in arcs {
        let params = params(pose.root);
        let refusal = refused(&pose, "inside", params, "off");
        assert!(
            refusal.found.is_empty(),
            "{}: no meeting found, got {:?}",
            pose.name,
            refusal.found
        );
        assert!(
            refusal.escalated_over(params.0, RUN_OFF) && refusal.escalated_over(pose.root, RUN_OFF),
            "{}: escalated from the start over the root on its run, got {:?}",
            pose.name,
            refusal.windows
        );
    }
}

/// **A spline's end in the gap is named wherever its walk stops**, on the
/// plane and along a cylinder's ruling: beside a crossing too shallow to
/// place, where the end is a side the bracket cannot decide; and on a span
/// that stays within the band, where the end reads no farther off than any
/// share of it. A span within the band whose middle stands nearer is a
/// graze, and no end's. Red where the walk drops the end it read, or takes
/// every span within the band for its end's.
#[test]
fn a_splines_gap_end_is_named_where_the_walk_stops_on_it() {
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let cylinder = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_x(), Vec3::unit_z()),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let spline = |heights: [f64; 3]| {
        let net = heights
            .into_iter()
            .zip([0.0, 0.2, 0.4])
            .map(|(h, x)| Point3::new(x, 0.0, h))
            .collect();
        let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
        let knots = geom_core::spline::KnotVector::clamped(knots, 2).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, net, vec![1.0; 3]).unwrap(),
        ))
    };
    let gap = 3.0 * E;
    let named = |surface: &Surface<f64>, heights| {
        let carrier = spline(heights);
        let refusal = cross(&Span::new(&carrier, (0.0, 1.0)), surface, band())
            .expect_err("an end in the gap refuses");
        for w in &refusal.windows {
            if let CrossWhy::End { diag, .. } = w.why {
                let margin = diag.margin.diagnostic_f64_for_error_text().value();
                assert!(
                    margin.is_some_and(|m| (m - gap).abs() < 0.01 * E),
                    "the end's own distance, got {diag:?}"
                );
            }
        }
        ends_named(&refusal)
    };
    for surface in [&plane, &cylinder] {
        for slope in [1e-4, 1e-6] {
            let dips = [gap, gap - 0.2 * slope, -0.05];
            let [start, middle, stop] = dips;
            assert_eq!(named(surface, dips), [SpanEnd::Start], "at {slope:e}");
            assert_eq!(
                named(surface, [stop, middle, start]),
                [SpanEnd::Stop],
                "at {slope:e}"
            );
        }
        assert_eq!(named(surface, [gap; 3]), [SpanEnd::Stop], "level");
        assert_eq!(named(surface, [gap, 1.5 * E, gap]), [], "nearer inside");
    }
}

/// **A run left open at its end is told from one left open elsewhere.**
/// On each pose, the run between the crossing and the point `3ε` off beside
/// it: read to that point it is that end's, and read from it, with the
/// crossing the end, the root's. And a run of the unit circle whose two
/// ends are the crossings of a plane `5ε` under its belly, open at neither:
/// its middle's. Red where a run's gap is its end's wherever it is.
#[test]
fn a_run_open_away_from_its_end_is_not_the_ends() {
    let read = |pose: &Pose, root, end| {
        let run = Run { root, end };
        run_reading(&pose.surface, &pose.carrier, run, band())
    };
    let off = |diag: Indeterminate, want: f64| {
        let margin = diag.margin.diagnostic_f64_for_error_text().value();
        assert!(
            margin.is_some_and(|m| (m.abs() - want).abs() < 0.1 * E),
            "{want:e} off, got {diag:?}"
        );
    };
    for pose in [sphere(S), cylinder(S), torus(S)] {
        let (on, gap) = (pose.root, pose.root - 3.0 * E / S);
        match (read(&pose, on, gap), read(&pose, gap, on)) {
            (RunReading::EndInGap(at_end), RunReading::Uncertified(Some(at_root))) => {
                off(at_end, 3.0 * E);
                off(at_root, 3.0 * E);
            }
            got => panic!("{}: {got:?}", pose.name),
        }
    }
    let belly = 5.0 * E;
    let pose = Pose {
        surface: Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(1.0 - belly, 0.0, 0.0),
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
        },
        ..plane()
    };
    let root = (1.0 - belly).acos();
    match read(&pose, -root, root) {
        RunReading::Uncertified(Some(middle)) => off(middle, belly),
        got => panic!("the belly: {got:?}"),
    }
}

/// **An end decided on the surface that no meeting holds refuses**
/// (`CrossRead::EndOwed`). On the sphere at slope 1.414e-4, the arc past
/// the stop: the first-harmonic arm's slack window about the root lies
/// past the stop and is dropped, so the door places no meeting at all
/// (`work/splice/a-closed-form-roots-slack-past-a-span-end-is-dropped-unread.md`);
/// the stop, 0.5ε off, is owed one, and the start, 3ε off, is in the gap.
#[test]
fn an_end_on_the_surface_no_meeting_holds_refuses() {
    let s = 1.414e-4;
    let pose = sphere(s);
    let params = (pose.root - 3.0 * E / s, pose.root - 0.5 * E / s);
    let refusal = refused(&pose, "past the stop", params, "on");
    assert!(
        refusal.escalated_over(params.0, END_AT),
        "escalated over the start on its own reading, got {:?}",
        refusal.windows
    );
    assert!(
        refusal.windows.iter().any(|w| {
            w.window.0 <= params.1
                && params.1 <= w.window.1
                && matches!(
                    w.why,
                    CrossWhy::Method {
                        fault: MeetFault::Unsettled(crate::roots::Unsettled::Meter { row }),
                        ..
                    } if row == super::cross::CrossRead::EndOwed.erased()
                )
        }),
        "the stop refused as owed a meeting, got {:?}",
        refusal.windows
    );
}

/// **A gap end no window holds is read beside a window at the other
/// end** (`cross::owed_ends`: each end is read unless a window holds
/// it). At ε 1e-9 the unit circle about `(1.09, 0, 0)` crosses the sphere
/// of radius 2 at slope 0.303, at `θ ≈ ±0.5896`; the arc's start stands
/// `1.5ε` off and its stop `3ε` off, its root `9.9ε` of chord past the
/// stop. The start's run reads in the gap, so a window holds it; the
/// stop, 1.18 rad away, is in no window and no meeting holds it, so it is
/// refused on its own reading. A reader that sets the start's window
/// aside as off the face would otherwise answer nothing at the stop. Red
/// where a window anywhere on the span stops the end pass.
#[test]
fn a_gap_end_no_window_holds_is_refused_beside_a_window_at_the_other_end() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let surface = Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(2.0, Tol::witness()),
    };
    let carrier = unit_circle(1.09);
    let exact = truth(&carrier, &surface);
    let params = (-0.589_629_441_703_747_1, 0.589_629_426_854_659_5);
    for (t, off) in [(params.0, 1.5), (params.1, 3.0)] {
        let d = exact.distance_at(t).abs() / band.zero();
        assert!(
            (d - off).abs() < 0.05,
            "the end at {t} stands {off}ε off: {d}"
        );
    }
    let Err(refusal) = cross(&Span::new(&carrier, params), &surface, band) else {
        panic!("the arc refuses");
    };
    assert!(
        refusal
            .windows
            .iter()
            .all(|w| w.window.1 < 0.0 || w.window.0 > 0.0),
        "no window spans the arc: {:?}",
        refusal.windows
    );
    assert!(
        refusal.escalated_over(params.1, END_AT),
        "the stop refused on its own reading: {:?}",
        refusal.windows
    );
}
