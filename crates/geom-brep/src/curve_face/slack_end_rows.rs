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
//! The band is stated: the walk's slack refusal is the pose's at this
//! band, not at every session ε.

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

/// The near-Villarceau ellipse on R 100 / r 0.01, the arc starting
/// 2.5e-4 and 3.16e-4 m past its crossing at a quarter turn, where a
/// slack meter's three readings of the located root disagreed and the
/// answer refused over the start. The walk bisects the root to two
/// adjacent scalars, so one reading stands: where the run from the root
/// to the start is decided on the surface (2.5e-4), the start has the
/// root's one meeting by its run; where it is not (3.16e-4), the start
/// has none and the answer stands (C5's end rule owes a meeting only by
/// a run).
#[test]
fn a_root_beside_the_start_meets_there_only_by_its_run() {
    let surface = torus(100.0, 0.01);
    let carrier = near_villarceau_ellipse(100.0, 0.01);
    let roots = truth(&carrier, &surface).roots;
    let root = *roots
        .iter()
        .find(|&&r| (r - core::f64::consts::FRAC_PI_4).abs() < 1e-3)
        .unwrap_or_else(|| panic!("a crossing at a quarter turn, got {roots:?}"));
    for past in [2.5e-4, 3.16e-4] {
        let params = arc_beside(&carrier, root, SpanEnd::Start, past);
        let (meetings, refused) = read(&carrier, &surface, params);
        let at_start: Vec<_> = meetings
            .iter()
            .filter(|m| m.on_span.end() == Some(SpanEnd::Start))
            .collect();
        assert!(
            at_start.iter().all(|m| located_at(m, SpanEnd::Start)),
            "{past:e}: a meeting at the start is the root's by its run, got {meetings:?}"
        );
        let joined = super::carrier_distance::run_on(&surface, &carrier, (root, params.0), band());
        assert_eq!(
            joined,
            past < 3e-4,
            "{past:e}: the run to the start is decided on the surface at 2.5e-4 only"
        );
        assert!(!refused, "{past:e}: answered, got {meetings:?}");
        assert_eq!(
            at_start.len(),
            usize::from(joined),
            "{past:e}: a meeting at the start by its run alone, got {meetings:?}"
        );
    }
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
