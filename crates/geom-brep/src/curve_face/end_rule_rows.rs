//! **The end rule at the curve × face reader** ([`super::cross()`],
//! `cross::place`, the pose's graze reading): the span's end rule
//! ([`crate::curve_pair::Span::place_root`]) read with the surface as
//! its object, and the run's certificate
//! ([`super::carrier_distance::run_on`]). A line dips through `z = 0` a
//! stated number of zero bands along from its start, at a stated slope,
//! so its start stands a stated number of zero bands off the plane. The
//! same three rows stand at the rule's home (`curve_pair::span_rows`) and
//! at the boolean's reader (`topo`'s `wall_crossing`).
//!
//! Every length is a multiple of the session band's zero `ε`, or of its
//! escalation `Kε`, so the rows read the same at each ε row.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::curve_pair::span::SpanRead;
use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::carrier_distance::{Run, run_on, run_on_plane};
use super::cross::{PlaceWhy, place};
use super::{MeetingKind, OnSpan, Pose, cross};
use crate::curve_pair::{Span, SpanEnd};

/// A plane's run read as the end rule reads one, its certificate's
/// `false` as decided off (the plane rows' runs are clear either way).
fn on_or_off(on: bool) -> super::carrier_distance::RunReading {
    if on {
        super::carrier_distance::RunReading::On
    } else {
        super::carrier_distance::RunReading::Off
    }
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The band's zero, `ε`.
fn eps() -> f64 {
    band().zero()
}

/// The band's escalation in zero bands, `K`.
fn k() -> f64 {
    band().escalate() / band().zero()
}

fn frame() -> Frame<f64> {
    Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

fn plane_z() -> Surface<f64> {
    Surface::Plane { frame: frame() }
}

fn sphere(radius: f64) -> Surface<f64> {
    Surface::Sphere {
        frame: frame(),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}

fn wall(radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: frame(),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}

/// A line starting `along · sin` zero bands above `z = 0` and crossing it
/// `along` zero bands on.
fn dipping(along: f64, sin: f64) -> Curve3<f64> {
    let cos = (1.0 - sin * sin).sqrt();
    Curve3::line(
        Point3::new(0.0, 0.0, along * eps() * sin),
        UnitVec3::squared(Vec3::new(cos, 0.0, -sin)),
    )
}

/// What `cross` reads of the span of [`dipping`] from `from` zero bands
/// along: its meetings' places, or, where it refuses, the predicate of the
/// one reading every window of the refusal quotes.
fn read(along: f64, sin: f64, from: f64) -> Result<Vec<(OnSpan<f64>, f64)>, geom_core::Predicate> {
    let c = dipping(along, sin);
    match cross(&Span::new(&c, (from * eps(), 1.0)), &plane_z(), band()) {
        Ok(found) => Ok(found
            .meetings
            .iter()
            .map(|m| (m.on_span, m.place.value()))
            .collect()),
        Err(refusal) => {
            assert!(refusal.found.is_empty(), "{refusal:?}");
            let quoted: Vec<_> = refusal
                .windows
                .iter()
                .map(|w| w.why.diag().and_then(|d| d.predicate))
                .collect();
            match quoted.as_slice() {
                [Some(predicate), rest @ ..] if rest.iter().all(|p| p == &Some(*predicate)) => {
                    Err(*predicate)
                }
                _ => panic!("along {along}, sin {sin}: one reading quoted, got {refusal:?}"),
            }
        }
    }
}

/// **A root joined to the end by an in-band run is the end's by that
/// run, whatever its chord and whichever side of the end it lies on**:
/// the start `0.5ε` off the plane, the root `K/2·ε` along (a chord in the
/// band's gap) and `5K·ε` along (a chord past it), inside the span and
/// past its start. One meeting, the start's, carrying its run. Red where
/// the chord alone reads the end: the gap chords refuse, and the far root
/// inside the span is an inside crossing, the far one past it no meeting.
#[test]
fn a_root_joined_to_the_end_by_an_in_band_run_is_the_ends() {
    for (along, from) in [
        (0.5 * k(), 0.0),
        (5.0 * k(), 0.0),
        (0.5 * k(), k()),
        (5.0 * k(), 10.0 * k()),
    ] {
        let got = read(along, 0.5 / along, from);
        // The run's one root is the meeting's place.
        let Ok(
            &[
                (
                    OnSpan::Joined {
                        end,
                        run: (lo, hi),
                        several: false,
                    },
                    root,
                ),
            ],
        ) = got.as_deref()
        else {
            panic!("a root {along}ε along from a start 0.5ε off, the span from {from}ε: {got:?}");
        };
        assert_eq!(end, SpanEnd::Start);
        // The root's parameter is the door's, a rounding off the stated one.
        let slack = 1e-3 * eps();
        assert!(
            lo <= along.min(from) * eps() + slack && hi >= along.max(from) * eps() - slack,
            "the run ({lo}, {hi}) holds the end and the root"
        );
        assert!(
            (root - along * eps()).abs() <= slack,
            "the run's one root, {root}, is carried"
        );
    }
}

/// **A root near an end no run joins it to, its chord in the band's gap,
/// refuses**: the start `0.3K·ε` and `(K − ½)ε` off the plane, square to
/// it, and half that at a slope of a half; each start stands in the
/// band's gap of the plane, so no run is decided on it. Each refusal
/// quotes the reading that binds first, the start's own distance (the
/// run's question whether its end is off, `EndRunRead::Off`) or the
/// root's chord to it: at a slope of a half the distance, half the chord;
/// square to the plane the two are one length, and rounding decides
/// between them. And a root within the
/// band of the end by its chord is the end's with no run read.
#[test]
fn a_root_near_an_end_no_run_joins_it_to_refuses() {
    let (off, chord) = (
        super::carrier_distance::EndRunRead::Off.erased(),
        SpanRead::EndChord.erased(),
    );
    for (along, sin, from, quotes) in [
        (0.3 * k(), 1.0, 0.0, [off, chord]),
        (k() - 0.5, 1.0, 0.0, [off, chord]),
        (0.3 * k(), 0.5, 0.0, [off, off]),
        (0.3 * k(), 1.0, 0.6 * k(), [off, chord]),
    ] {
        let got = read(along, sin, from);
        assert!(
            matches!(got, Err(p) if quotes.contains(&p)),
            "a root {along}ε along at {sin}, the start in the gap, quoting one of {quotes:?}: {got:?}"
        );
    }
    let got = read(0.9, 1.0, 0.0);
    assert!(
        matches!(got.as_deref(), Ok([(OnSpan::End(SpanEnd::Start), _)])),
        "a root 0.9ε along is the start's by its chord, not by a run: {got:?}"
    );
}

/// **An end the object stands `(K + ½)ε` off owns no root `(K − ½)ε`
/// along.** A root's point lies within the band of the surface, not on
/// it, so a root that far from an end can stand beside an end past the
/// band from the surface: the plane `x = (K + ½)ε` against the `x` axis
/// from the origin, the root stated at `(K − ½)ε`. The end is decided off
/// the plane, no run joins the root to it, and the gap chord refuses. Red
/// where an end owns its chord's whole ball: the root would be the end's,
/// an end that holds no meeting.
#[test]
fn an_end_the_object_stands_off_owns_no_root_in_its_chords_gap() {
    let c = Curve3::line(Point3::origin(), UnitVec3::squared(Vec3::unit_x()));
    let span = Span::new(&c, (0.0, 1.0));
    let plane = (Point3::new((k() + 0.5) * eps(), 0.0, 0.0), Vec3::unit_x());
    let on = |run| on_or_off(run_on_plane(plane, &c, run, band()));
    let placed = place(&span, &[(k() - 0.5) * eps()], &[], &on, band());
    assert!(placed.meetings.is_empty(), "{:?}", placed.meetings);
    assert!(
        matches!(placed.refused[..], [(_, PlaceWhy::End(d), _)]
            if d.diag().predicate == Some(SpanRead::EndChord.erased())),
        "{:?}",
        placed.refused
    );
}

/// **Every root at one end is that end's one meeting, and it is the
/// end's by the run wherever a run joins one of them**: a line `0.5ε`
/// above the plane and parallel to it, the span long past the roots.
/// Two roots a run joins to the start; and a root within the band of the
/// start by its chord beside one `3K·ε` along that only the run joins, in
/// either order. One meeting each time, the start's by its run, the run
/// reaching the farthest root and carrying no one root. Red where the chord's end stands for the
/// meeting: the far root is absorbed with no run for a face's reader to
/// read the trim over.
#[test]
fn the_roots_at_one_end_are_one_meeting_by_the_run() {
    let c = Curve3::line(
        Point3::new(0.0, 0.0, 0.5 * eps()),
        UnitVec3::squared(Vec3::unit_x()),
    );
    let span = Span::new(&c, (0.0, 1.0));
    // A plane through the far end of the roots, tilted to stand `0.5ε`
    // under the start and to leave the band past the roots: the runs to
    // the start are on it and the run to the stop is not.
    let far = 3.0 * k() * eps();
    let sin = 0.5 * eps() / (2.0 * far);
    let plane = Surface::Plane {
        frame: Frame::new(
            Point3::new(2.0 * far, 0.0, 0.5 * eps()),
            Vec3::new(sin, 0.0, (1.0 - sin * sin).sqrt()),
            Vec3::unit_y(),
        ),
    };
    let on = |run| super::carrier_distance::run_reading(&plane, &c, run, band());
    for roots in [
        [0.5 * k() * eps(), far],
        [0.5 * eps(), far],
        [far, 0.5 * eps()],
    ] {
        let placed = place(&span, &roots, &[], &on, band());
        assert!(
            matches!(
                placed.meetings[..],
                [(t, OnSpan::Joined { end: SpanEnd::Start, run: (lo, hi), several: true })]
                    if t == 0.0 && lo == 0.0 && hi == far
            ),
            "roots {roots:?}: {:?}",
            placed.meetings
        );
        assert!(placed.refused.is_empty(), "{:?}", placed.refused);
    }
}

/// **A root a run joins to both ends is joined to neither**: a line
/// `0.5ε` above the plane and parallel to it over a span `20K·ε` long, a
/// root stated at its middle. The span is on the plane from end to end,
/// so no end owns the root over the other and it reads by its chords:
/// inside. (Through `cross` the pose reads such a span `Lies` first.)
/// Red where the first end asked takes it.
#[test]
fn a_root_on_a_span_on_the_surface_from_end_to_end_is_no_ends() {
    let c = Curve3::line(
        Point3::new(0.0, 0.0, 0.5 * eps()),
        UnitVec3::squared(Vec3::unit_x()),
    );
    let span = Span::new(&c, (0.0, 20.0 * k() * eps()));
    let plane = plane_z();
    let on = |run| super::carrier_distance::run_reading(&plane, &c, run, band());
    let root = 10.0 * k() * eps();
    let placed = place(&span, &[root], &[], &on, band());
    assert!(
        matches!(placed.meetings[..], [(t, OnSpan::Inside)] if t == root),
        "{:?}",
        placed.meetings
    );
    assert!(placed.refused.is_empty(), "{:?}", placed.refused);
    let got = cross(&Span::new(&c, span.params()), &plane, band());
    assert!(
        matches!(&got, Ok(found) if matches!(found.pose, Pose::Lies(_))),
        "{got:?}"
    );
}

/// **A graze is read by the same rule, at every distance from the end**
/// (the pose's `reaches`): a line tangent to the unit sphere, its touch
/// `0.5ε`, `K/2·ε`, `5K·ε` and `50K·ε` inside the span from its start.
/// Within the band of the start by its chord the touch is the start's;
/// past that its in-band arc still reaches the start, so the run from the
/// touch to the start is on the sphere and the touch is the start's by
/// that run. Red where the graze's place is read with no run: the chord
/// in the gap refuses on the pose's curvature rung.
#[test]
fn a_graze_is_its_ends_by_the_same_rule_at_every_distance() {
    let c = Curve3::line(
        Point3::new(1.0, 0.0, 0.0),
        UnitVec3::squared(Vec3::unit_y()),
    );
    for (back, by_run) in [
        (0.5, false),
        (0.5 * k(), true),
        (5.0 * k(), true),
        (50.0 * k(), true),
    ] {
        let got = cross(&Span::new(&c, (-back * eps(), 1.0)), &sphere(1.0), band());
        let Ok(found) = &got else {
            panic!("a touch {back}ε inside from the start: {got:?}");
        };
        assert!(matches!(found.pose, Pose::Tangent(_)), "{got:?}");
        let [m] = &found.meetings[..] else {
            panic!("a touch {back}ε inside from the start: {got:?}");
        };
        assert!(matches!(m.kind, MeetingKind::Touch { .. }), "{got:?}");
        assert!(
            match m.on_span {
                OnSpan::End(SpanEnd::Start) => !by_run,
                OnSpan::Joined {
                    end: SpanEnd::Start,
                    ..
                } => by_run,
                _ => false,
            },
            "a touch {back}ε inside from the start: {got:?}"
        );
    }
}

/// **A spline span is read by the same rule**: a cubic leaving `0.5ε`
/// above the plane and crossing it `5K·ε` along. The ring composite's
/// crossing is the start's by its run.
#[test]
fn a_spline_spans_joined_root_is_its_ends() {
    use geom_core::spline::KnotVector;
    let along = 5.0 * k() * eps();
    // The start `0.5ε` up, falling at the slope that crosses `along` on.
    let slope = 0.5 * eps() / along;
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let heights = [0.5 * eps(), 0.5 * eps() - slope / 3.0, -0.5, -0.5];
    let control = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]
        .into_iter()
        .zip(heights)
        .map(|(x, h)| Point3::new(x, 0.0, h))
        .collect();
    let net = geom::NurbsCurve3::new(knots, control, vec![1.0; 4]).unwrap();
    let c = Curve3::Nurbs(std::sync::Arc::new(net.clone()));
    let got = cross(&Span::new(&c, net.domain()), &plane_z(), band());
    assert!(
        matches!(
            &got,
            Ok(found) if matches!(
                found.meetings[..],
                [super::Meeting {
                    on_span: OnSpan::Joined {
                        end: SpanEnd::Start,
                        ..
                    },
                    ..
                }]
            )
        ),
        "{got:?}"
    );
}

/// A chord of the unit sphere or wall along `y` at `x = 1 + lift`, its
/// middle the nearest point.
fn chord(lift: f64) -> Curve3<f64> {
    Curve3::line(
        Point3::new(1.0 + lift, 0.0, 0.0),
        UnitVec3::squared(Vec3::unit_y()),
    )
}

/// **The run is certified, never sampled, and its bound reads the
/// curvature.** On the unit sphere and the unit wall, a chord of
/// half-length `h` stands `h²/2` nearer the surface at its middle than at
/// its ends:
///
/// - ends `0.5ε` outside, the middle `0.05ε` further in: on throughout;
/// - ends `0.5ε` outside, the middle `5ε` further in, so past the band's
///   zero inside: not on, though both ends are, the middle read first;
/// - the middle on the surface and the ends `5ε` outside: not on, though
///   the middle is on and the chord is square to the normal there. Red
///   where the bound drops its second-order term, or takes the surface's
///   level sets for flat: the whole chord certifies in one piece.
///
/// And a circle of radius 1 touching the plane `z = 0` at the run's
/// middle, the run's ends `5ε` up: not on. Red where the bound drops the
/// curve's own curvature. On a cone no circle's run is read, its own rim's
/// among them.
#[test]
fn a_run_is_on_the_surface_only_where_its_whole_length_is_in_band() {
    use super::carrier_distance::{RunReading, run_reading};
    let z = eps();
    let half = |dip: f64| (2.0 * dip * z).sqrt();
    for (surface, label) in [(sphere(1.0), "sphere"), (wall(1.0), "wall")] {
        for (label2, h, lift, want) in [
            (
                "ends in band, a shallow dip",
                half(0.05),
                0.5 * z - 0.05 * z,
                true,
            ),
            (
                "ends in band, the middle past it",
                half(5.0),
                0.5 * z - 5.0 * z,
                false,
            ),
            (
                "the middle on, the ends past the band",
                half(5.0),
                0.0,
                false,
            ),
        ] {
            let c = chord(lift);
            for run in [Run { root: -h, end: h }, Run { root: h, end: -h }] {
                assert_eq!(
                    run_on(&surface, &c, run, band()),
                    want,
                    "{label}: {label2}, the run {run:?}"
                );
            }
        }
    }
    let hoop = Curve3::circle(
        Point3::new(0.0, 0.0, 1.0),
        Vec3::unit_y(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let low = core::f64::consts::FRAC_PI_2;
    assert!(
        hoop.eval(low).z.abs() < 1e-15 || hoop.eval(-low).z.abs() < 1e-15,
        "the hoop touches the plane a quarter turn from its reference"
    );
    let low = if hoop.eval(low).z.abs() < 1e-15 {
        low
    } else {
        -low
    };
    let h = half(5.0);
    assert!(
        !run_on(
            &plane_z(),
            &hoop,
            Run {
                root: low - h,
                end: low + h
            },
            band()
        ),
        "a hoop touching the plane, the run's ends 5ε up"
    );
    assert!(
        run_on(
            &plane_z(),
            &hoop,
            Run {
                root: low - half(0.5),
                end: low + half(0.5)
            },
            band()
        ),
        "a hoop touching the plane, the run's ends 0.5ε up"
    );
    let cone = Surface::Cone {
        frame: frame(),
        slope: geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    };
    let rim = Curve3::circle(
        Point3::new(0.0, 0.0, 1.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let run = Run { root: -z, end: z };
    assert!(crate::implicit_residual(&cone, rim.eval(z)).abs() < 0.1 * z);
    assert_eq!(run_reading(&cone, &rim, run, band()), RunReading::Unread);
    assert!(!run_on(&cone, &rim, run, band()));
}

/// **Where only the 1-Lipschitz bound reads, it reads the whole reach**:
/// a sphere of radius `(K + ½)ε`, so small that no piece is decided clear
/// of its centre and the second-order bound is never taken, and a line
/// through its surface along the radius. A run `0.4ε` either side of the
/// surface is on it; one `1.5ε` either side is not, its ends past the
/// band's zero. Red where the bound reaches half the piece: the middle is
/// on the surface, and `0.75ε` reads in band.
#[test]
fn a_run_near_a_medial_axis_is_read_by_its_whole_reach() {
    let radius = (k() + 0.5) * eps();
    let c = Curve3::line(
        Point3::new(radius, 0.0, 0.0),
        UnitVec3::squared(Vec3::unit_x()),
    );
    let small = sphere(radius);
    assert!(run_on(
        &small,
        &c,
        Run {
            root: -0.4 * eps(),
            end: 0.4 * eps()
        },
        band()
    ));
    assert!(!run_on(
        &small,
        &c,
        Run {
            root: -1.5 * eps(),
            end: 1.5 * eps()
        },
        band()
    ));
}

/// **A spiric root stated a turn off its span is placed in it**
/// (`place`, which names each root about the span's middle on every
/// periodic carrier): on a spiric oval over `(5, 7)`, a span astride the
/// seam, the roots `6.5 − 2π` and `5.5` are both inside, and each meeting
/// is named on the span. Red where only a conic's roots are named about
/// the middle: the spiric's first root stays a turn below the span.
#[test]
fn a_spiric_root_stated_a_turn_off_its_span_is_placed_in_it() {
    use core::f64::consts::TAU;
    let c = Curve3::spiric(
        Point3::origin(),
        Vec3::unit_z(),
        Vec3::unit_x(),
        geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
        0.6,
        band(),
    )
    .unwrap();
    let span = Span::new(&c, (5.0, 7.0));
    let placed = place(
        &span,
        &[6.5 - TAU, 5.5],
        &[],
        &|_| super::carrier_distance::RunReading::Off,
        band(),
    );
    assert_eq!(
        placed.meetings.len(),
        2,
        "both roots meet the span: {:?}",
        placed.meetings
    );
    assert!(
        placed.meetings.iter().all(|(t, _)| (5.0..=7.0).contains(t)),
        "a meeting named off the span: {:?}",
        placed.meetings
    );
}

/// **A line's run from its root to an end on a plane is read at the end,
/// whatever the root's enclosure** (`carrier_distance::run_reading`):
/// at `Interval`, a plane tilted off every axis but `y`, its frame's zero
/// data widened by `0.05ε` either way, and a line starting `0.5ε` above it
/// that leaves it at a slope of `100ε`, so it crosses the plane `5·10⁻³`
/// along and its root is enclosed over a stretch of about `10⁻³`. The
/// offset is affine along the line and zero at the root, so the start's
/// own offset, decided in the band's zero, bounds the run: one meeting,
/// the start's by its run. Red where the root's own point is read, whose
/// offset the tilted normal reads over micrometres: the run is not joined,
/// and the root, its chord to the start past the band, is an inside
/// crossing.
#[test]
fn a_lines_run_from_its_root_to_an_end_on_a_plane_is_read_at_the_end() {
    use geom_core::Interval;
    use geom_core::test_support::RawEnds as _;
    let fat = 0.05 * eps();
    let point = |x: f64| Interval::from_bounds(x, x);
    let widened = |x: f64| {
        if x == 0.0 {
            Interval::from_bounds(-fat, fat)
        } else {
            point(x)
        }
    };
    let n = Vec3::new(0.6, 0.0, 0.8);
    let u = Vec3::new(0.8, 0.0, -0.6);
    let plane = Surface::Plane {
        frame: Frame::new(Point3::origin(), n, u),
    };
    let slope = 100.0 * eps();
    let line = Curve3::line(
        Point3::origin() + n * (0.5 * eps()),
        UnitVec3::squared(u * (1.0 - slope * slope).sqrt() - n * slope),
    );
    let surface = plane.fixture_at(geom_core::lift::Stated(&widened));
    let carrier = line.fixture_at(geom_core::lift::Stated(&point));
    let span = Span::new(&carrier, (point(0.0), point(1.0)));
    let got = cross(&span, &surface, band()).unwrap();
    let [meeting] = got.meetings.as_slice() else {
        panic!("one meeting: {:?}", got.meetings);
    };
    let OnSpan::Joined { end, run, .. } = meeting.on_span else {
        panic!("the start's by its run: {:?}", meeting.on_span);
    };
    assert_eq!(end, SpanEnd::Start);
    let (root, _) = meeting.place.solved().unwrap();
    let (lo, hi) = (root.lo(), root.hi());
    assert!(
        hi - lo > 1e-4 && lo < 5e-3 && 5e-3 < hi,
        "the root's enclosure holds the crossing over a long stretch: [{lo}, {hi}]"
    );
    assert_eq!((run.0.lo(), run.1.hi()), (0.0, hi), "the start to the root");
}

/// **A run whose end is decided off the surface is read at that end, and
/// its root's own height is not asked**, over a box of real width, on a
/// rim run either way. The rim is a pin's, turned an eighth of a turn
/// about x, its radius `0.5 ± 1e-4`, against a plane it crosses twice, at
/// `Interval`. Each root is a root of that plane, but its enclosure is
/// about `1e-4` rad wide, and the height of the carrier's point there is
/// decided neither within the band nor past it. Each span's ends stand
/// `0.1` m or more off the plane. Every span finds its roots and logs no
/// undecided reading. Red with the two ends read on the open frame as the
/// parameter runs: a root's height escalates there though no answer rests
/// on it.
#[test]
fn a_run_with_an_end_off_the_surface_asks_nothing_of_its_root_over_a_box() {
    use core::f64::consts::PI;
    use geom_core::{Interval, k_stats};
    let wide = 1e-4;
    let box_on_the_radius = |x: f64| {
        if x == 0.5 {
            Interval::from_bounds(x - wide, x + wide)
        } else {
            Interval::from_bounds(x, x)
        }
    };
    let (sin, cos) = core::f64::consts::FRAC_PI_4.sin_cos();
    let rim = |way: f64| {
        Curve3::Circle(geom::Circle::new(
            Frame::new(
                Point3::origin(),
                Vec3::new(0.0, -sin * way, cos * way),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(0.5),
        ))
        .fixture_at(geom_core::lift::Stated(&box_on_the_radius))
    };
    let point = |x: f64| Interval::from_bounds(x, x);
    let plane = Surface::Plane {
        frame: Frame::new(
            Point3::new(0.0, 0.1, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    }
    .fixture_at(geom_core::lift::Stated(&point));
    for (way, params, meetings) in [
        (1.0, (0.0, PI), 2),
        (1.0, (PI, 2.0 * PI), 0),
        (-1.0, (0.0, PI), 0),
        (-1.0, (PI, 2.0 * PI), 2),
    ] {
        let rim = rim(way);
        let span = Span::new(&rim, (point(params.0), point(params.1)));
        let (got, record) = k_stats::detached(|| cross(&span, &plane, band()));
        let got = got.unwrap_or_else(|why| panic!("{way} {params:?}: refused {:?}", why.windows));
        assert_eq!(got.meetings.len(), meetings, "{way} {params:?}");
        assert!(
            got.meetings
                .iter()
                .all(|m| matches!(m.on_span, OnSpan::Inside)),
            "{way} {params:?}: each crossing is inside, no end's"
        );
        let undecided: Vec<_> = record
            .recorded()
            .escalations
            .iter()
            .map(|e| e.predicate())
            .collect();
        assert!(undecided.is_empty(), "{way} {params:?}: {undecided:?}");
    }
}

/// **An end the band leaves open is still the reading's**: the run's end
/// `3ε` off a plane, in the band's gap, and its root on it. Neither is
/// decided off, so the question whether one is escalates. Red where an
/// undecided end is passed over in silence.
#[test]
fn a_runs_end_in_the_gap_escalates_once() {
    use geom_core::k_stats;
    let slope = 0.01;
    let line = Curve3::line(
        Point3::origin(),
        UnitVec3::squared(Vec3::new((1.0f64 - slope * slope).sqrt(), 0.0, slope)),
    );
    let run = Run {
        root: 0.0,
        end: 3.0 * eps() / slope,
    };
    let (_, record) =
        k_stats::detached(|| super::carrier_distance::run_reading(&plane_z(), &line, run, band()));
    let undecided: Vec<_> = record
        .recorded()
        .escalations
        .iter()
        .map(|e| e.predicate())
        .collect();
    assert_eq!(
        undecided,
        [super::carrier_distance::EndRunRead::Off.erased()]
    );
}

/// **Two open ends are one question**: a line `3ε` off a plane from end to
/// end, whichever end is called the root, escalates once, and the run
/// joins neither way, quoting that question (C5: a run with a point in
/// the gap, an end included). Red with an escalation an end, or with the
/// run read as not joined.
#[test]
fn two_open_ends_escalate_once() {
    use geom_core::k_stats;
    let line = Curve3::line(
        Point3::new(0.0, 0.0, 3.0 * eps()),
        UnitVec3::squared(Vec3::unit_x()),
    );
    for (root, end) in [(0.0, 1.0), (1.0, 0.0)] {
        let run = Run { root, end };
        let (read, record) = k_stats::detached(|| {
            super::carrier_distance::run_reading(&plane_z(), &line, run, band())
        });
        assert!(
            matches!(
                read,
                super::carrier_distance::RunReading::EndInGap(diag)
                    if diag.predicate == Some(super::carrier_distance::EndRunRead::Off.erased())
            ),
            "root {root}: {read:?}"
        );
        let open: Vec<_> = record
            .recorded()
            .escalations
            .iter()
            .map(|e| e.predicate())
            .collect();
        assert_eq!(
            open,
            [super::carrier_distance::EndRunRead::Off.erased()],
            "root {root}"
        );
    }
}

/// **A run off at either end alone is off, decided**: a unit circle rising
/// square off a plane, `3ε` off it at one end of the run, in the band's
/// gap, and `1.2·Kε` off it at the other, told both ways. The end decided
/// off answers for the run, so the gap at the other leaves no escalation.
/// Red with either end not asked.
#[test]
fn a_run_off_at_either_end_alone_is_off() {
    use super::carrier_distance::RunReading;
    use geom_core::k_stats;
    let hoop = Curve3::circle(
        Point3::origin(),
        Vec3::unit_y(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let (gap, far) = (3.0 * eps(), 1.2 * k() * eps());
    for (root, end) in [(gap, far), (far, gap)] {
        let run = Run { root, end };
        let (read, record) = k_stats::detached(|| {
            super::carrier_distance::run_reading(&plane_z(), &hoop, run, band())
        });
        assert_eq!(read, RunReading::Off, "root {root}");
        assert!(record.recorded().escalations.is_empty(), "root {root}");
    }
}

/// **A run between two of a span's points stays, leaves, or is neither
/// shown** ([`super::carrier_distance::between`]), on a unit circle whose top
/// stands `over` zero bands above the plane `z = 0`.
///
/// - Nine tenths of a band over at the top, between its two crossings: within
///   the zero throughout. `Stays`.
/// - Five over: in the band's gap, and never past it. `Undecided`, with the
///   diagnosis.
/// - Twenty over, between places five over and well under the plane: the
///   far end is decided off. `Leaves`.
///
/// A middle in the gap ending the walk of a run's pieces, which `between`
/// shares with the end rule, is red at
/// `slack_end_rows::a_run_reaching_off_past_a_middle_in_the_gap_reads_off`.
#[test]
fn a_run_between_two_points_stays_leaves_or_is_undecided() {
    use super::carrier_distance::{Between, between};
    let plane = Surface::Plane { frame: frame() };
    let read = |over: f64, from: f64, to: f64| {
        // The circle turns from its top; a place `h` zero bands under the top
        // stands at about `√(2h·ε)`.
        let circle = Curve3::Circle(geom::Circle::new(
            Frame::new(
                Point3::new(0.0, 0.0, over * eps() - 1.0),
                Vec3::unit_y(),
                Vec3::unit_z(),
            ),
            geom_core::Size::fixture(1.0),
        ));
        let turn = |under: f64| under.signum() * (2.0 * under.abs() * eps()).sqrt();
        between(
            &plane,
            &circle,
            (turn(from), turn(to)),
            super::carrier_distance::Root::Held,
            band(),
        )
    };
    assert!(matches!(read(0.9, -0.9, 0.9), Between::Stays));
    assert!(matches!(read(5.0, -5.0, 5.0), Between::Undecided(Some(_))));
    // The middle is half the far place's turn: a quarter of its fall.
    assert!(matches!(read(20.0, 0.0, 60.0), Between::Leaves));
}

/// **`Stays` rests on a bound over each piece, never on its middle alone**
/// (re-read of PR 9799). A unit circle square to the plane `z = 0`, centred
/// on it, read over a whole turn between two of its crossings: the run's
/// middle is the crossing between them, on the plane, and its quarters
/// stand a metre off.
///
/// Mutant: a piece whose middle reads zero settled with no bound, red
/// (`Stays`).
#[test]
fn a_run_whose_middle_is_on_the_surface_is_not_read_as_staying_by_it() {
    use super::carrier_distance::{Between, between};
    let plane = Surface::Plane { frame: frame() };
    let circle = Curve3::Circle(geom::Circle::new(
        Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_z()),
        geom_core::Size::fixture(1.0),
    ));
    let quarter = core::f64::consts::FRAC_PI_2;
    let got = between(
        &plane,
        &circle,
        (quarter, 5.0 * quarter),
        super::carrier_distance::Root::Held,
        band(),
    );
    assert!(matches!(got, Between::Leaves), "{got:?}");
}

/// **A cone's bend is charged to a piece's bound** (re-read of PR 9799). A
/// circle of 10 m, in the tangent plane of the cone of half angle `π/4`,
/// touches the cone at slant `√2`, square to the ruling: its middle is on the cone with no slope, and `s`
/// along it stands some `0.35·s²` off. The run's ends stand four zero bands
/// off, in the gap, so no end answers: the run is undecided.
///
/// Mutant: a cone read with no reach, so with no curl in a piece's bound,
/// red (`Stays`).
#[test]
fn a_circle_touching_a_cone_is_not_read_as_staying_on_it() {
    use super::carrier_distance::{Between, between};
    let cone = Surface::Cone {
        frame: frame(),
        slope: geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    };
    let ruling = Vec3::new(1.0, 0.0, 1.0) * core::f64::consts::FRAC_1_SQRT_2;
    let circle = Curve3::circle(
        Point3::new(1.0, 0.0, 1.0) + ruling * 10.0,
        ruling.cross(Vec3::unit_y()),
        geom_core::Size::fixture(10.0),
        ruling * -1.0,
    );
    let end = 0.1 * (4.0 * 2.0 * core::f64::consts::SQRT_2 * band().zero()).sqrt();
    let got = between(
        &cone,
        &circle,
        (-end, end),
        super::carrier_distance::Root::Held,
        band(),
    );
    assert!(matches!(got, Between::Undecided(Some(_))), "{got:?}");
}

/// **A run whose end is decided off leaves, from whichever end it is
/// given** (`carrier_distance::between`, delta review 2's m1). At
/// `Interval`, a plane through the origin turned 0.7 rad about `y`, and a
/// line through the origin leaving it at a slope of `30ε`: the run from
/// the root enclosed as `0 ± 10⁻⁵` to the point a metre along, `30ε` off.
/// Every middle carries a share of the root's width, so none decides; the
/// far end does. Read with the line as given and turned end for end.
///
/// Mutant: the ends not read, red (`Undecided`).
#[test]
fn a_run_whose_far_end_is_off_leaves_from_either_end() {
    use super::carrier_distance::{Between, between};
    use geom_core::Interval;
    let point = |x: f64| Interval::from_bounds(x, x);
    let (sin, cos) = 0.7_f64.sin_cos();
    let (n, level) = (Vec3::new(sin, 0.0, cos), Vec3::new(cos, 0.0, -sin));
    let slope = 30.0 * eps();
    let dir = level * (1.0 - slope * slope).sqrt() + n * slope;
    let plane = Surface::Plane {
        frame: Frame::new(Point3::origin(), n, level),
    }
    .fixture_at(geom_core::lift::Stated(&point));
    let root = Interval::from_bounds(-1e-5, 1e-5);
    let read = |turn: f64| {
        let line = Curve3::line(Point3::origin(), UnitVec3::squared(dir * turn))
            .fixture_at(geom_core::lift::Stated(&point));
        between(
            &plane,
            &line,
            (root, point(-turn)),
            super::carrier_distance::Root::Held,
            band(),
        )
    };
    for turn in [1.0, -1.0] {
        let got = read(turn);
        assert!(matches!(got, Between::Leaves), "turn {turn}: {got:?}");
    }
}
