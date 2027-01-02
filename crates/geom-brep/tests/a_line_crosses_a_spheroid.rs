//! **A line against a spheroid** (`curve_face::cross`, a brick's edge
//! against a spheroid's face): two crossings, a touch or none, at ratios
//! from a hundredth to a hundred.
//!
//! Each line here is a tangent line of the spheroid moved off it along the
//! normal. Moved out by `δ` it stands `δ` off exactly: the tangent plane is
//! between the two, and the point it touched is the nearest. Moved in by
//! `δ` no point of it is deeper than `δ`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use geom::{Curve3, Frame, Line, SpheroidRadii, Surface};
use geom_brep::ScalarLanes;
use geom_brep::curve_face::{Meeting, MeetingKind, OnSpan, Pose, cross};
use geom_brep::curve_pair::Span;
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, Tol, Vec3};

const RADII: [(f64, f64); 6] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
];

fn frame() -> Frame<f64> {
    Frame::new(
        Point3::new(0.4, -1.1, 0.7),
        Vec3::new(2.0, -1.0, 2.0) / 3.0,
        Vec3::new(1.0, 2.0, 0.0) / 5.0_f64.sqrt(),
    )
}

fn spheroid((a, c): (f64, f64)) -> Surface<f64> {
    Surface::Spheroid {
        frame: frame(),
        radii: SpheroidRadii::fixture(a, c, Tol::witness()),
    }
}

/// What `cross` read: nothing, a touch, the parameters of two crossings,
/// or a refusal. A parameter is its box's two ends.
#[derive(Debug, PartialEq)]
enum Read {
    Clear,
    Touch,
    Two((f64, f64), (f64, f64)),
    Refused,
}

fn read<T: ScalarLanes + RawEnds>(line: Line<f64>, span: (f64, f64), s: &Surface<f64>) -> Read {
    let at = |x: f64| T::from_f64(x);
    let carrier = Curve3::Line(line).fixture_at(Stated(&at));
    let surface = s.fixture_at(Stated(&at));
    let Ok(found) = cross(
        &Span::new(&carrier, (at(span.0), at(span.1))),
        &surface,
        band(),
    ) else {
        return Read::Refused;
    };
    if matches!(found.pose, Pose::Tangent(_)) {
        return Read::Touch;
    }
    match &found.meetings[..] {
        [] => Read::Clear,
        [one, two] => {
            for m in [one, two] {
                assert!(matches!(m.kind, MeetingKind::Cross), "{m:?}");
                assert!(matches!(m.on_span, OnSpan::Inside), "{m:?}");
            }
            let t = |m: &Meeting<T>| {
                let t = m.place.solved().unwrap().0;
                (t.lo(), t.hi())
            };
            Read::Two(t(one), t(two))
        }
        more => panic!("{more:?}"),
    }
}

/// Tangent lines of the spheroid: the point touched, the outward normal
/// there, and the line's direction, at places and headings that miss every
/// symmetry and one that has them all.
fn tangents(s: &Surface<f64>) -> Vec<(Point3<f64>, Vec3<f64>, Vec3<f64>)> {
    let mut out = Vec::new();
    for (u, v) in [(0.7, 0.4), (2.9, -1.1), (4.0, 1.5), (0.0, 0.0)] {
        let (p, n) = (s.eval(u, v), s.normal(u, v));
        let east = frame().axis().cross(n).normalize();
        let north = n.cross(east);
        for heading in [0.0_f64, 0.9, core::f64::consts::FRAC_PI_2] {
            out.push((p, n, east * heading.cos() + north * heading.sin()));
        }
    }
    out
}

/// The tangent line at `p` moved `off` along the normal, stated `back`
/// behind it, and the span that reaches as far past it.
fn moved(
    (p, n, way): (Point3<f64>, Vec3<f64>, Vec3<f64>),
    off: f64,
    back: f64,
) -> (Line<f64>, (f64, f64)) {
    let origin = p + n * off - way * back;
    let dir = geom::stated_direction(way);
    (Line { origin, dir }, (0.0, 2.2 * back))
}

fn every_class<T: ScalarLanes + RawEnds>(radii: &[(f64, f64)]) {
    let (zero, k) = (band().zero(), band().escalate());
    for &(a, c) in radii {
        let s = spheroid((a, c));
        let back = 3.0 * f64::max(a, c);
        for tangent in tangents(&s) {
            let at = |off: f64| {
                let (line, span) = moved(tangent, off, back);
                (line, read::<T>(line, span, &s))
            };
            let case = |off: f64| format!("({a}, {c}), {tangent:?}, off by {off:e}");
            for off in [0.0, 0.8 * zero, -0.8 * zero] {
                assert_eq!(at(off).1, Read::Touch, "{}", case(off));
            }
            for off in [1.2 * zero, 0.8 * k, -1.2 * zero, -0.8 * k] {
                assert_eq!(at(off).1, Read::Refused, "{}", case(off));
            }
            // Past the band, and well past it where the body is wider than it.
            let far = (1e-3 * a.min(c)).max(1.2 * k);
            for off in [1.2 * k, far] {
                assert_eq!(at(off).1, Read::Clear, "{}", case(off));
            }
            for off in [-1.2 * k, -far] {
                let (line, got) = at(off);
                let Read::Two(first, second) = got else {
                    panic!("{}: {got:?}", case(off));
                };
                // The point the line was moved off lies between the two.
                assert!(first.1 < back && back < second.0, "{}: {got:?}", case(off));
                for t in [first.0, first.1, second.0, second.1] {
                    let p = line.origin + line.dir.get() * t;
                    let residual = geom_brep::implicit_residual(&s, p);
                    assert!(
                        residual.abs() < 1e-13 * a.max(c),
                        "{}: {residual:e}",
                        case(off)
                    );
                }
            }
        }
    }
}

/// **A line that stands within `ε` of a spheroid touches it, one past `Kε`
/// misses it or crosses it twice, and one between is undecided**, wherever
/// on the spheroid and whichever way it runs.
///
/// Mutants:
/// - the depth read on the sphere the spheroid is mapped onto, which is up
///   to a hundred times too little: a line `1.2 ε` inside reads as a touch;
/// - the curvature levered by the radius that the depth is read over: a
///   touch refuses at 100:1;
/// - the image taken in world coordinates, whose rounding across the axis
///   is in the height: a line at the pole of the longest refuses `0.8 ε` off
///   it at the finest tolerance.
#[test]
fn a_line_touches_a_spheroid_within_the_band_and_crosses_it_past() {
    every_class::<f64>(&RADII);
}

/// [`a_line_touches_a_spheroid_within_the_band_and_crosses_it_past`] over
/// boxes, at the ratios whose boxes are narrow against the band.
#[test]
fn a_line_touches_a_spheroid_within_the_band_at_interval() {
    every_class::<Interval>(&RADII[..2]);
}

/// **A line past `ε` outside is no touch where its depth alone reads
/// within it**: beside the edge of a spheroid whose least radius of
/// curvature is twice `ε`, where the depth, exact at first order, is a
/// twelfth short of the distance.
///
/// Mutant: the touch's vertex not read on the spheroid.
#[test]
fn a_line_past_the_band_is_no_touch_where_its_depth_reads_within_it() {
    let zero = band().zero();
    let least = (2.0 * zero).sqrt();
    // The latitude, on the chart, that the shortfall is greatest at.
    let beside = (core::f64::consts::SQRT_2 * least).asin();
    for (radii, v) in [
        ((1.0, least), beside),
        ((least, 1.0), core::f64::consts::FRAC_PI_2 - beside),
    ] {
        let s = spheroid(radii);
        let (p, n) = (s.eval(0.7, v), s.normal(0.7, v));
        let across = frame().axis().cross(n).normalize();
        for (off, want) in [(0.8, Read::Touch), (1.05, Read::Refused)] {
            let (line, span) = moved((p, n, across), off * zero, 1.0);
            assert_eq!(
                read::<f64>(line, span, &s),
                want,
                "{radii:?}, off by {off} ε"
            );
        }
    }
}

/// **A line through the centre crosses at its two ends**, along the axis,
/// across it and between, where the depth has no tangent plane to be read
/// from.
///
/// Mutant: the depth over the tangent plane's own slope `|M·Mw|/|Mw|`, no
/// number at `w = 0`.
#[test]
fn a_line_through_the_centre_crosses_twice() {
    let (o, n, x) = (frame().origin(), frame().axis(), frame().u_ref());
    for (a, c) in RADII {
        let s = spheroid((a, c));
        for way in [n, x, (n + x).normalize()] {
            let far = 2.0 * f64::max(a, c);
            let line = Line {
                origin: o - way * far,
                dir: geom::stated_direction(way),
            };
            let half = 1.0 / (way.dot(x) / a).hypot(way.dot(n) / c);
            // How wide a box a root may take, in the line's length.
            for (got, wide) in [
                (read::<f64>(line, (0.0, 2.0 * far), &s), 0.0),
                (read::<Interval>(line, (0.0, 2.0 * far), &s), 1e-11),
            ] {
                let Read::Two(first, second) = got else {
                    panic!("({a}, {c}) along {way:?}: {got:?}");
                };
                for ((lo, hi), want) in [(first, far - half), (second, far + half)] {
                    let slack = 1e-13 * far;
                    assert!(
                        lo - slack <= want && want <= hi + slack && hi - lo <= wide * far,
                        "({a}, {c}) along {way:?}: [{lo}, {hi}] for {want}"
                    );
                }
            }
        }
    }
}
