//! **A root the walk found past a span's end, read by the end rule**
//! ([`super::cross()`], `cross::place_past`). A conic near one lying on
//! the surface (a Villarceau circle of a torus, or a cylinder's
//! cross-section turned a little) crosses it shallowly; the arc starts a
//! little past the crossing, or stops a little before it, its end on the
//! surface. The walk places the crossing's root on its monotone piece,
//! with no test of its steepness (`crate::conic_distance`); where the run
//! from the root to that end is decided on the surface, the end is owed
//! that meeting (C5's end rule, [`crate::curve_pair::Span::place_root`]).
//!
//! The band is stated: what the end rule reads of a run, on, off or
//! neither, is read at this band, not at every session ε.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

use super::conic_oracle::exact::truth;
use super::cross::{Meeting, Place};
use super::{Held, OnSpan, cross};
use crate::curve_pair::{Span, SpanEnd};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn frame() -> geom::Frame<f64> {
    geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

fn torus(major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame: frame(),
        ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
    }
}

fn wall(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}

/// The plane frame of the torus `(major, minor)`'s Villarceau circles.
fn villarceau_frame(major: f64, minor: f64) -> geom::Frame<f64> {
    let tilt = (minor / major).asin();
    let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
    geom::Frame::new(Point3::new(0.0, minor, 0.0), n, n.orthonormal_basis().0)
}

/// The Villarceau circle of the torus `(major, minor)`, its radius off by
/// `off`: it crosses the torus shallowly.
fn near_villarceau(major: f64, minor: f64, off: f64) -> Curve3<f64> {
    Curve3::Circle(geom::Circle::new(
        villarceau_frame(major, minor),
        geom_core::Size::fixture(major + off),
    ))
}

/// The ellipse in a Villarceau circle's plane, its semi-axes off the
/// circle's radius by `1e-7` each way: it crosses the torus shallowly four
/// times, on the ellipse × torus door.
fn near_villarceau_ellipse(major: f64, minor: f64) -> Curve3<f64> {
    Curve3::Ellipse(geom::Ellipse::new(
        villarceau_frame(major, minor),
        geom_core::Size::fixture(major + 1e-7),
        geom_core::Size::fixture(major - 1e-7),
    ))
}

/// A cross-section circle of the cylinder of radius `radius`, turned by
/// `1e-3` rad and its radius `1e-6` larger: it crosses the wall shallowly
/// four times, on the conic × quadric door.
fn turned_section(radius: f64) -> Curve3<f64> {
    let n = Vec3::new(1e-3, 0.0, 1.0).normalize();
    Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::origin(), n, n.orthonormal_basis().0),
        geom_core::Size::fixture(radius + 1e-6),
    ))
}

/// The arc of two radians ending `past` metres along the carrier from the
/// true crossing `root`, on `end`'s side: starting past it, or stopping
/// before it.
fn arc_beside(carrier: &Curve3<f64>, root: f64, end: SpanEnd, past: f64) -> (f64, f64) {
    let along = past / carrier.conic().unwrap().speed_hi();
    match end {
        SpanEnd::Start => (root + along, root + along + 2.0),
        SpanEnd::Stop => (root - along - 2.0, root - along),
    }
}

/// The meetings `cross` reads on `params`, found ones of a refusal too,
/// and whether it refused.
fn read(
    carrier: &Curve3<f64>,
    surface: &Surface<f64>,
    params: (f64, f64),
) -> (Vec<Meeting<f64>>, bool) {
    match cross(&Span::new(carrier, params), surface, band()) {
        Ok(found) => (found.meetings, false),
        Err(refusal) => (refusal.found, true),
    }
}

/// Whether `m` is `end`'s meeting by its run, its place the walk's root:
/// bisected on its monotone piece, or located where a door's meter
/// refuses its place.
fn located_at(m: &Meeting<f64>, end: SpanEnd) -> bool {
    matches!(m.on_span, OnSpan::Joined { end: e, .. } if e == end)
        && matches!(
            m.place,
            Place::Proposed(p) if matches!(p.held(), Held::Located(_) | Held::Bisected(_))
        )
}

/// On R 1 / r 0.25 and R 100 / r 0.01, each crossing of the circle, the
/// arc starting 1e-6 m past it, and the arc stopping 1e-6 m before it:
/// that end's one meeting, by its run, the walk's located root its place.
#[test]
fn an_arc_ending_just_beside_a_shallow_crossing_meets_at_that_end() {
    for (major, minor) in [(1.0, 0.25), (100.0, 0.01)] {
        let surface = torus(major, minor);
        let carrier = near_villarceau(major, minor, -1e-7);
        let roots = truth(&carrier, &surface).roots;
        assert!(
            !roots.is_empty(),
            "R {major} / r {minor}: the circle crosses the torus"
        );
        for &root in &roots {
            for end in [SpanEnd::Start, SpanEnd::Stop] {
                let params = arc_beside(&carrier, root, end, 1e-6);
                let at_end = match end {
                    SpanEnd::Start => params.0,
                    SpanEnd::Stop => params.1,
                };
                let (d, ..) =
                    super::carrier_distance::distance(&surface, carrier.eval(at_end)).unwrap();
                let what = format!("R {major} / r {minor} at {root}, {end:?}");
                assert!(
                    d.abs() < band().zero(),
                    "{what}: the end stands on the surface ({d:e})"
                );
                let (meetings, refused) = read(&carrier, &surface, params);
                assert!(
                    !refused,
                    "{what}: answered, got a refusal finding {meetings:?}"
                );
                let at: Vec<_> = meetings
                    .iter()
                    .filter(|m| m.on_span.end() == Some(end))
                    .collect();
                assert!(
                    at.len() == 1 && located_at(at[0], end),
                    "{what}: one meeting at the end, the located root's by its run, got {meetings:?}"
                );
            }
        }
    }
}

/// The located root on the other doors that walk a slack meter: a turned
/// cross-section of a cylinder of radius 100 (conic × quadric), and the
/// near-Villarceau ellipse on R 1 / r 0.25 (ellipse × torus), each arc
/// ending 1e-5 m (the cylinder) or 1e-6 m (the ellipse) beside a crossing.
/// The end's meeting is the located root's, answered or found beside the
/// refusal another crossing's window makes.
#[test]
fn a_located_root_beside_an_end_meets_there_on_the_quadric_and_ellipse_doors() {
    let cases = [
        (
            "a turned section of a cylinder",
            turned_section(100.0),
            wall(100.0),
            1e-5,
        ),
        (
            "a near-Villarceau ellipse",
            near_villarceau_ellipse(1.0, 0.25),
            torus(1.0, 0.25),
            1e-6,
        ),
    ];
    for (name, carrier, surface, past) in &cases {
        let roots = truth(carrier, surface).roots;
        assert!(!roots.is_empty(), "{name}: the conic crosses the surface");
        for &root in &roots {
            for end in [SpanEnd::Start, SpanEnd::Stop] {
                let (meetings, _) = read(carrier, surface, arc_beside(carrier, root, end, *past));
                assert!(
                    meetings.iter().any(|m| located_at(m, end)),
                    "{name} at {root}, {end:?}: the end's meeting is the located root's, got {meetings:?}"
                );
            }
        }
    }
}

/// Arcs starting 1e-4 to 1e-2 m past a shallow crossing, at every crossing
/// of three carriers: the near-Villarceau circles on R 100 / r 0.01 and
/// on R 1 / r 0.25 (both reviews' stand-offs) and the near-Villarceau
/// ellipse on R 100 / r 0.01. Where the start stands inside the zero band
/// (ε 1e-9) by the exact oracle's distance, C5's end rule owes it a
/// meeting, or a refusal, never an answer without one. Near the crossing
/// the run from the root to the start is certified on the torus and the
/// start meets by it; farther out the run is not certified within its
/// budget, and the walk's root is refused over the run
/// (`cross::place_by_runs`), where a two-valued run reading answered no
/// meeting.
#[test]
fn a_root_beside_the_start_meets_there_or_refuses() {
    let cases = [
        (
            "the circle on R 100 / r 0.01",
            near_villarceau(100.0, 0.01, -1e-7),
            torus(100.0, 0.01),
        ),
        (
            "the circle on R 1 / r 0.25",
            near_villarceau(1.0, 0.25, -1e-7),
            torus(1.0, 0.25),
        ),
        (
            "the ellipse on R 100 / r 0.01",
            near_villarceau_ellipse(100.0, 0.01),
            torus(100.0, 0.01),
        ),
    ];
    let (mut met, mut refused_at) = (0, 0);
    for (name, carrier, surface) in &cases {
        let read_before = met + refused_at;
        let exact = truth(carrier, surface);
        assert!(
            !exact.roots.is_empty(),
            "{name}: the conic crosses the torus"
        );
        for &root in &exact.roots {
            for past in [
                1e-4, 2.5e-4, 2.9e-4, 3.16e-4, 5e-4, 1e-3, 1.2e-3, 3e-3, 1e-2,
            ] {
                let params = arc_beside(carrier, root, SpanEnd::Start, past);
                if exact.distance_at(params.0).abs() > band().zero() {
                    continue;
                }
                let (meetings, refused) = read(carrier, surface, params);
                let at_start: Vec<_> = meetings
                    .iter()
                    .filter(|m| m.on_span.end() == Some(SpanEnd::Start))
                    .collect();
                let what = format!("{name} at {root}, {past:e} past");
                match (refused, at_start.len()) {
                    (_, 1) => {
                        assert!(
                            located_at(at_start[0], SpanEnd::Start),
                            "{what}: the start's meeting is the root's by its run, got {meetings:?}"
                        );
                        met += 1;
                    }
                    (true, 0) => refused_at += 1,
                    _ => panic!("{what}: an answer with no meeting at the start, got {meetings:?}"),
                }
            }
        }
        assert!(
            met + refused_at > read_before,
            "{name}: some start stands inside the zero band"
        );
    }
    assert!(
        met >= 20 && refused_at >= 1,
        "{met} met, {refused_at} refused"
    );
}

/// The circles of the first row started 0.3 rad past the crossing, the
/// start off the surface past the band: no meeting at the start. Main
/// answers so too; the row pins that the slack's reading adds none.
#[test]
fn an_arc_starting_off_the_surface_past_a_crossing_meets_nothing_there() {
    for (major, minor) in [(1.0, 0.25), (100.0, 0.01)] {
        let surface = torus(major, minor);
        let carrier = near_villarceau(major, minor, -1e-7);
        for &root in &truth(&carrier, &surface).roots {
            let params = arc_beside(&carrier, root, SpanEnd::Start, 0.3 * major);
            let (d0, ..) =
                super::carrier_distance::distance(&surface, carrier.eval(params.0)).unwrap();
            assert!(
                d0.abs() > band().escalate(),
                "R {major} / r {minor} at {root}: the start stands off the surface ({d0:e})"
            );
            let (meetings, _) = read(&carrier, &surface, params);
            assert!(
                meetings
                    .iter()
                    .all(|m| m.on_span.end() != Some(SpanEnd::Start)),
                "R {major} / r {minor} at {root}: no meeting at the start, got {meetings:?}"
            );
        }
    }
}

/// **An arc starting in the band's gap past a shallow crossing reads its
/// start as off the surface, as main reads it** (`carrier_distance::
/// run_within_reading`, the arm that names the open half of
/// `work/splice/an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out.md`).
/// The near-Villarceau circle on R 1 / r 0.25 and the ellipse on
/// R 100 / r 0.01, every crossing, the arc starting 1e-2 to 0.3 m past
/// it, where the exact oracle stands the start in the gap (ε 1e-9 to
/// 1e-8): no meeting at the start, and no refusal over it. Main answers
/// the circle's arcs so, with no meeting; an answer here holds the
/// settled standard on the arc.
#[test]
fn an_arc_starting_in_the_bands_gap_reads_its_start_as_main_does() {
    let cases = [
        (
            "the circle on R 1 / r 0.25",
            near_villarceau(1.0, 0.25, -1e-7),
            torus(1.0, 0.25),
        ),
        (
            "the ellipse on R 100 / r 0.01",
            near_villarceau_ellipse(100.0, 0.01),
            torus(100.0, 0.01),
        ),
    ];
    let mut read_in_gap = 0;
    for (name, carrier, surface) in &cases {
        let exact = truth(carrier, surface);
        for &root in &exact.roots {
            for k in 0..30 {
                let past = 1e-2 * 10f64.powf(f64::from(k) / 20.0);
                let params = arc_beside(carrier, root, SpanEnd::Start, past);
                let off = exact.distance_at(params.0).abs();
                if off <= band().zero() || off > band().escalate() {
                    continue;
                }
                read_in_gap += 1;
                let what = format!("{name} at {root}, {past:e} past, the start {off:e} off");
                let found = match cross(&Span::new(carrier, params), surface, band()) {
                    Ok(found) => found.meetings,
                    Err(refusal) => panic!("{what}: refused, {:?}", refusal.windows),
                };
                assert!(
                    found
                        .iter()
                        .all(|m| m.on_span.end() != Some(SpanEnd::Start)),
                    "{what}: no meeting at the start, got {found:?}"
                );
                let at: Vec<f64> = found
                    .iter()
                    .map(|m| match m.place {
                        Place::Solved { t, .. } => t,
                        Place::Proposed(p) => p.candidate(),
                    })
                    .collect();
                super::conic_oracle::settled(&at, &exact, params, band().zero())
                    .unwrap_or_else(|why| panic!("{what}: {why}"));
            }
        }
    }
    assert!(read_in_gap >= 40, "{read_in_gap} starts in the gap");
}


/// **A root inside the span whose runs to both ends are neither on nor
/// off is refused** (`cross::place_by_runs`). Read with no run joined,
/// the root is inside; with both joined, it is joined to both; with one,
/// joined to that end. Where the readings differ the place turns on the
/// runs, and it refuses over both. From `cross` the pose reads such a
/// span first (its two runs cover it), so the row hands `place_by_runs`
/// a reading that leaves every run uncertified, on an arc whose ends and
/// root stand apart by their chords.
#[test]
fn a_root_inside_with_both_runs_uncertified_is_refused() {
    use super::carrier_distance::RunReading;
    use super::cross::{PlaceWhy, place_by_runs};
    let carrier = near_villarceau(100.0, 0.01, -1e-7);
    let span = Span::new(&carrier, (0.0, 1.0));
    let uncertified = |_: (f64, f64)| RunReading::Uncertified(None);
    match place_by_runs(&span, 0.5, &uncertified, band()) {
        Err(PlaceWhy::Unjoined(None, (r0, r1))) => assert!(
            r0 <= 0.0 && r1 >= 1.0,
            "the refusal covers both runs, got ({r0}, {r1})"
        ),
        other => panic!("refused over both runs, got {other:?}"),
    }
    // One end's run on and the other's uncertified: the place turns on
    // the one, and refuses over it alone.
    let start_on = |run: (f64, f64)| {
        if run.0.min(run.1) <= 0.0 {
            RunReading::On
        } else {
            RunReading::Uncertified(None)
        }
    };
    match place_by_runs(&span, 0.5, &start_on, band()) {
        Err(PlaceWhy::Unjoined(None, (r0, r1))) => assert!(
            r0 >= 0.5 - 1e-12 && r1 >= 1.0,
            "the refusal covers the stop's run, got ({r0}, {r1})"
        ),
        other => panic!("refused over the stop's run, got {other:?}"),
    }
}

/// **A run whose middle stands in the band's gap reads neither on nor
/// off** (`carrier_distance::run_reading`): uncertified, with the gap
/// reading's diagnosis. The near-Villarceau circle on R 1 / r 0.25, the
/// run from a crossing to 5e-2 m past it, whose middle the exact oracle
/// stands between ε and Kε off the torus; its ends are within ε and in
/// the gap, which decide nothing.
#[test]
fn a_run_whose_middle_is_in_the_gap_is_uncertified() {
    use super::carrier_distance::{RunReading, run_reading};
    let (carrier, surface) = (near_villarceau(1.0, 0.25, -1e-7), torus(1.0, 0.25));
    let exact = truth(&carrier, &surface);
    let speed = carrier.conic().unwrap().speed_hi();
    for &root in &exact.roots {
        let run = (root, root + 5e-2 / speed);
        let middle = exact.distance_at(0.5 * (run.0 + run.1)).abs();
        assert!(
            middle > band().zero() && middle < band().escalate(),
            "at {root}: the middle stands in the gap, {middle:e} m off"
        );
        let read = run_reading(&surface, &carrier, run, band());
        assert!(
            matches!(read, RunReading::Uncertified(Some(_))),
            "at {root}: the run reads uncertified by the gap, got {read:?}"
        );
    }
}
