//! **The end rule at the curve × face reader** ([`super::cross()`],
//! `cross::place`): the span's end rule
//! ([`crate::curve_pair::Span::place_root`]) read with the surface as
//! its object. A line dips through `z = 0` a stated number of zero bands
//! along from its start, at a stated slope, so its start stands a stated
//! number of zero bands off the plane. The same three rows stand at the
//! rule's home (`curve_pair::span_rows`) and at the boolean's reader
//! (`topo`'s `wall_crossing`).

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, UnitVec3, Vec3};

use super::carrier_distance::{run_on, run_on_plane};
use super::cross::{PlaceWhy, place};
use super::{OnSpan, cross};
use crate::curve_pair::{Span, SpanEnd};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

fn plane_z() -> Surface<f64> {
    Surface::Plane {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A line starting `along · sin` zero bands above `z = 0` and crossing it
/// `along` zero bands on.
fn dipping(along: f64, sin: f64) -> Curve3<f64> {
    let cos = (1.0 - sin * sin).sqrt();
    Curve3::line(
        Point3::new(0.0, 0.0, along * ZERO * sin),
        UnitVec3::squared(Vec3::new(cos, 0.0, -sin)),
    )
}

/// What `cross` reads of the span of [`dipping`] from `from` zero bands
/// along: its meetings' places, or `None` where it refuses a window on
/// the span's end chord.
fn read(along: f64, sin: f64, from: f64) -> Option<Vec<OnSpan<f64>>> {
    let c = dipping(along, sin);
    match cross(&Span::new(&c, (from * ZERO, 1.0)), &plane_z(), band()) {
        Ok(found) => Some(found.meetings.iter().map(|m| m.on_span).collect()),
        Err(refusal) => {
            assert!(
                refusal.windows.iter().all(|w| w
                    .why
                    .diag()
                    .is_some_and(|d| d.predicate == Some("curve_pair_span_end_chord"))),
                "along {along}, sin {sin}: refused otherwise than on the end's chord: {refusal:?}"
            );
            assert!(refusal.found.is_empty(), "{refusal:?}");
            None
        }
    }
}

/// **A root joined to the end by an in-band run is the end's, whatever
/// its chord and whichever side of the end it lies on**: the start `0.5ε`
/// off the plane, the root `5ε` along (a chord in the band's gap) and
/// `50ε` along (a chord past it), inside the span and past its start.
/// One meeting, at the start, carrying its run. Red where the chord alone
/// reads the end: the gap chords refuse, and the far root inside the span
/// is an inside crossing, the far one past it no meeting.
#[test]
fn a_root_joined_to_the_end_by_an_in_band_run_is_the_ends() {
    for (along, sin, from) in [
        (5.0, 0.1, 0.0),
        (50.0, 0.01, 0.0),
        (5.0, 0.1, 10.0),
        (50.0, 0.01, 100.0),
    ] {
        let got = read(along, sin, from);
        assert!(
            matches!(got.as_deref(), Some([OnSpan::End(SpanEnd::Start)])),
            "a root {along}ε along from a start {}ε off, the span from {from}ε: {got:?}",
            along * sin
        );
        let c = dipping(along, sin);
        let found = cross(&Span::new(&c, (from * ZERO, 1.0)), &plane_z(), band()).unwrap();
        let (lo, hi) = found.meetings[0].joined.unwrap();
        // The root's parameter is the door's, a rounding off the stated one.
        let slack = 1e-3 * ZERO;
        assert!(
            lo <= (along * ZERO).min(from * ZERO) + slack
                && hi >= (along * ZERO).max(from * ZERO) - slack,
            "the run ({lo}, {hi}) holds the end and the root"
        );
    }
}

/// **A root near an end no run joins it to, its chord in the band's gap,
/// refuses**: the start `3ε` and `9.5ε` off the plane, square to it, and
/// `1.5ε` off at a slope of a half, the root `3ε` along; each start
/// stands in the band's gap of the plane, so no run is decided on it.
/// And a root within the band of the end by its chord is the end's with
/// no run read.
#[test]
fn a_root_near_an_end_no_run_joins_it_to_refuses() {
    for (along, sin, from) in [
        (3.0, 1.0, 0.0),
        (9.5, 1.0, 0.0),
        (3.0, 0.5, 0.0),
        (3.0, 1.0, 6.0),
    ] {
        let got = read(along, sin, from);
        assert_eq!(got, None, "a root {along}ε along, the start in the gap");
    }
    let got = read(0.9, 1.0, 0.0);
    assert!(
        matches!(got.as_deref(), Some([OnSpan::End(SpanEnd::Start)])),
        "a root 0.9ε along is the start's by its chord: {got:?}"
    );
    let c = dipping(0.9, 1.0);
    let found = cross(&Span::new(&c, (0.0, 1.0)), &plane_z(), band()).unwrap();
    assert_eq!(found.meetings[0].joined, None, "by its chord, not by a run");
}

/// **An end the object stands `10.5ε` off owns no root `9.5ε` along.** A
/// root's point lies within the band of the surface, not on it, so a root
/// `9.5ε` from an end can stand beside an end `10.5ε` off: the plane
/// `x = 10.5ε` against the `x` axis from the origin, the root stated at
/// `9.5ε`. The end is decided off the plane, no run joins the root to it,
/// and the gap chord refuses. Red where an end owns its chord's whole
/// ball: the root would be the end's, an end that holds no meeting.
#[test]
fn an_end_the_object_stands_off_owns_no_root_in_its_chords_gap() {
    let c = Curve3::line(Point3::origin(), UnitVec3::squared(Vec3::unit_x()));
    let span = Span::new(&c, (0.0, 1.0));
    let plane = (Point3::new(10.5 * ZERO, 0.0, 0.0), Vec3::unit_x());
    let on = |run| run_on_plane(plane, &c, run, band());
    let placed = place(&span, &[9.5 * ZERO], &on, band());
    assert!(placed.meetings.is_empty(), "{:?}", placed.meetings);
    assert!(
        matches!(placed.refused[..], [(_, PlaceWhy::End(d))]
            if d.predicate == Some("curve_pair_span_end_chord")),
        "{:?}",
        placed.refused
    );
}

/// **The roots one run joins to an end are that end's one meeting**: a
/// line `0.5ε` above the plane and parallel to it, two roots stated `5ε`
/// and `30ε` along. One meeting at the start, its run to the farther.
#[test]
fn the_roots_a_run_joins_to_one_end_are_one_meeting() {
    let c = Curve3::line(
        Point3::new(0.0, 0.0, 0.5 * ZERO),
        UnitVec3::squared(Vec3::unit_x()),
    );
    let span = Span::new(&c, (0.0, 1.0));
    let plane = plane_z();
    let on = |run| run_on(&plane, &c, run, band());
    let placed = place(&span, &[5.0 * ZERO, 30.0 * ZERO], &on, band());
    assert!(
        matches!(placed.meetings[..], [(t, OnSpan::End(SpanEnd::Start))] if t == 0.0),
        "{:?}",
        placed.meetings
    );
    assert!(placed.refused.is_empty(), "{:?}", placed.refused);
}

/// **The run is certified, never sampled**: on a unit sphere and a unit
/// cylinder wall, a chord whose ends stand `0.5ε` outside the surface and
/// whose middle dips inside it is on the surface throughout only while
/// the dip stays in the band. A chord `2e-5` long dips `5e-11`, and is
/// on; one `2e-4` long dips `5e-9`, in the band's gap, and is not, though
/// both its ends are. On a cone, which has no distance here, no run is.
#[test]
fn a_run_is_on_the_surface_only_where_its_whole_length_is_in_band() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let sphere = Surface::Sphere { frame, radius: 1.0 };
    let wall = Surface::Cylinder { frame, radius: 1.0 };
    let cone = Surface::Cone {
        frame,
        half_angle: 0.5,
    };
    // A chord along `y` at `x = 1 + lift`, its middle the nearest point.
    let chord = |lift: f64| {
        Curve3::line(
            Point3::new(1.0 + lift, 0.0, 0.0),
            UnitVec3::squared(Vec3::unit_y()),
        )
    };
    for (surface, label) in [(&sphere, "sphere"), (&wall, "wall")] {
        for (half, want) in [(1e-5, true), (1e-4, false)] {
            // The ends `0.5ε` outside: the middle `half²/2` further in.
            let lift = 0.5 * ZERO - half * half / 2.0;
            let c = chord(lift);
            assert_eq!(
                run_on(surface, &c, (-half, half), band()),
                want,
                "{label}: a chord of half-length {half}"
            );
            assert_eq!(
                run_on(surface, &c, (half, -half), band()),
                want,
                "{label}: the same run named from its other end"
            );
        }
    }
    assert!(!run_on(&cone, &chord(0.0), (-1e-9, 1e-9), band()));
}
