//! **A root the walk located past a span's start, its place refused by
//! its slack meter, read by the end rule** ([`super::cross()`],
//! `Walked::past_ends`). A circle near a Villarceau circle of a torus
//! crosses it shallowly; the arc starts a little past the crossing, its
//! start on the surface. The walk locates the crossing and refuses its
//! place (`circle_torus_sub_root_slack`), over a window wholly before the
//! start: the run from it to the start is on the surface, so the start
//! is owed that meeting (C5's end rule, [`crate::curve_pair::Span::place_root`]).
//! Started far enough past that the start is off the surface, the same
//! arc is owed none.
//!
//! The band is stated: the walk's slack refusal is the pose's at this
//! band, not at every session ε.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

use super::conic_oracle::exact::truth;
use super::cross::Place;
use super::{Held, OnSpan, cross};
use crate::curve_pair::{Span, SpanEnd};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

fn torus(major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
    }
}

/// The Villarceau circle of the torus `(major, minor)`, its radius off by
/// `off`: it crosses the torus shallowly.
fn near_villarceau(major: f64, minor: f64, off: f64) -> Curve3<f64> {
    let tilt = (minor / major).asin();
    let n = Vec3::new(tilt.sin(), 0.0, tilt.cos()).normalize();
    let frame = geom::Frame::new(Point3::new(0.0, minor, 0.0), n, n.orthonormal_basis().0);
    Curve3::Circle(geom::Circle::new(
        frame,
        geom_core::Size::fixture(major + off),
    ))
}

/// The arc of two radians starting `past` metres along from the true
/// crossing `root`, and the start's distance from the torus.
fn arc_past(carrier: &Curve3<f64>, surface: &Surface<f64>, root: f64, past: f64) -> (f64, f64) {
    let speed = carrier.conic().unwrap().speed_hi();
    let t0 = root + past / speed;
    let (d0, ..) = super::carrier_distance::distance(surface, carrier.eval(t0)).unwrap();
    (t0, d0)
}

/// On R 1 / r 0.25 and R 100 / r 0.01, each crossing of the circle, the
/// arc starting 1e-6 m past it: the start's meeting by its run, the
/// walk's located root its place.
#[test]
fn an_arc_starting_just_past_a_shallow_crossing_meets_at_its_start() {
    let band = band();
    for (major, minor) in [(1.0, 0.25), (100.0, 0.01)] {
        let surface = torus(major, minor);
        let carrier = near_villarceau(major, minor, -1e-7);
        let roots = truth(&carrier, &surface).roots;
        assert!(
            !roots.is_empty(),
            "R {major} / r {minor}: the circle crosses the torus"
        );
        for &root in &roots {
            let (t0, d0) = arc_past(&carrier, &surface, root, 1e-6);
            assert!(
                d0.abs() < band.zero(),
                "R {major} / r {minor} at {root}: the start stands on the surface ({d0:e})"
            );
            let span = Span::new(&carrier, (t0, t0 + 2.0));
            let found = cross(&span, &surface, band)
                .unwrap_or_else(|r| panic!("R {major} / r {minor} at {root}: refused {r:?}"));
            let starts: Vec<_> = found
                .meetings
                .iter()
                .filter(|m| {
                    matches!(
                        m.on_span,
                        OnSpan::Joined {
                            end: SpanEnd::Start,
                            ..
                        }
                    )
                })
                .collect();
            assert_eq!(
                starts.len(),
                1,
                "R {major} / r {minor} at {root}: one meeting at the start by its run, got {:?}",
                found.meetings
            );
            assert!(
                matches!(starts[0].place, Place::Proposed(p) if matches!(p.held(), Held::Located(_))),
                "R {major} / r {minor} at {root}: the meeting is the walk's located root, got {:?}",
                starts[0].place
            );
        }
    }
}

/// The same arcs started 0.3 rad past the crossing, the start off the
/// surface past the band: no meeting at the start.
#[test]
fn an_arc_starting_off_the_surface_past_a_crossing_meets_nothing_there() {
    let band = band();
    for (major, minor) in [(1.0, 0.25), (100.0, 0.01)] {
        let surface = torus(major, minor);
        let carrier = near_villarceau(major, minor, -1e-7);
        for &root in &truth(&carrier, &surface).roots {
            let (t0, d0) = arc_past(&carrier, &surface, root, 0.3 * major);
            assert!(
                d0.abs() > band.escalate(),
                "R {major} / r {minor} at {root}: the start stands off the surface ({d0:e})"
            );
            let span = Span::new(&carrier, (t0, t0 + 2.0));
            let meetings = match cross(&span, &surface, band) {
                Ok(found) => found.meetings,
                Err(refusal) => refusal.found,
            };
            assert!(
                meetings
                    .iter()
                    .all(|m| m.on_span.end() != Some(SpanEnd::Start)),
                "R {major} / r {minor} at {root}: no meeting at the start, got {meetings:?}"
            );
        }
    }
}
