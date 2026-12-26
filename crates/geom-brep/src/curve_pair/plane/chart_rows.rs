//! **What charting an edge moves** (the module docs' section of that
//! name): the image against the edge's own charted points, for edges that
//! stand off their plane by up to the band's zero, tilted every way.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/plane.rs",
    "crates/geom/src/curves/conic.rs",
];

use core::f64::consts::{FRAC_PI_2, TAU};

use geom::{Circle, Curve3, Ellipse, Frame, Line, Surface};
use geom_core::lift::Stated;
use geom_core::{Arc2, Band, Bounds as _, Interval, Point2, Point3, Real, Size, Vec3};

use super::{Charted, InOnePlane, SketchSpan};
use crate::SketchLine;
use crate::curve_pair::{Hit, MeetFault, MeetRead, Span, SpanEnd};
use crate::keys::SurfaceKey;
use crate::roots::Unsettled;

const Z: f64 = 1e-9;

fn band() -> Band {
    Band::new(Z, 10.0 * Z).unwrap()
}

/// The plane `z = 0`.
fn plane() -> Charted<f64> {
    let up = Vec3::new(0.0, 0.0, 1.0);
    let frame = Frame::new(Point3::origin(), up, Vec3::new(1.0, 0.0, 0.0));
    Charted::record(SurfaceKey::default(), &Surface::Plane { frame })
}

fn pair<'a>(a: Span<'a, f64>, b: Span<'a, f64>) -> InOnePlane<'a, f64> {
    let key = SurfaceKey::default();
    InOnePlane::on_record(&plane(), [(key, a), (key, b)]).unwrap()
}

const STEPS: i32 = 200;

fn along(t0: f64, t1: f64) -> impl Iterator<Item = f64> {
    (0..=STEPS).map(move |i| t0 + (t1 - t0) * f64::from(i) / f64::from(STEPS))
}

/// The greatest distance, at one parameter, from the carrier's image to
/// its charted point.
fn moved(carrier: &Curve3<f64>, (t0, t1): (f64, f64)) -> f64 {
    let span = || Span::new(carrier, (t0, t1));
    let held = pair(span(), span());
    // The chart stands at the span's start.
    let start = carrier.eval(t0);
    along(t0, t1)
        .map(|t| {
            let (p, q) = (carrier.eval(t), held.spans[0].carrier.eval(t));
            (p.x - start.x - q.x).hypot(p.y - start.y - q.y)
        })
        .fold(0.0, f64::max)
}

/// A conic of radii `p` and `q` over `span`, its plane tilted about the
/// direction `about` until it stands from `−Z` to `Z` off the face over
/// the span, or square to the face where it cannot.
fn standing((p, q): (f64, f64), about: f64, (t0, t1): (f64, f64)) -> (Curve3<f64>, f64) {
    let at = |tilt: f64, up: f64| {
        let axis = Vec3::new(
            about.sin() * tilt.sin(),
            -about.cos() * tilt.sin(),
            tilt.cos(),
        );
        let hinge = Vec3::new(about.cos(), about.sin(), 0.0);
        let square = axis.cross(hinge);
        let seam = hinge * about.cos() - square * about.sin();
        let frame = Frame::new(Point3::new(0.0, 0.0, up), axis, seam);
        let (major, minor) = (Size::fixture(p), Size::fixture(q));
        if p == q {
            Curve3::Circle(Circle::new(frame, major))
        } else {
            Curve3::Ellipse(Ellipse::new(frame, major, minor))
        }
    };
    let heights = |c: &Curve3<f64>| {
        along(t0, t1)
            .map(|t| c.eval(t).z)
            .fold((f64::MAX, f64::MIN), |(l, h), z| (l.min(z), h.max(z)))
    };
    let (lo, hi) = heights(&at(FRAC_PI_2, 0.0));
    let tilt = (2.0 * Z / (hi - lo)).min(1.0).asin();
    let (lo, hi) = heights(&at(tilt, 0.0));
    (at(tilt, -0.5 * (lo + hi)), tilt)
}

/// **An edge's image is within `2·tan(γ/2)` zeros of its charted points**,
/// `γ` its lean, and so within two (module docs): whatever its shape, its
/// length, where on it the middle stands and which way it leans. The thin
/// ellipses' sharp ends are up to 1e5 times sharper than the zero. Red where
/// a conic's image is placed at its centre, and where it is turned to run
/// along its shadow at the middle.
#[test]
fn an_edges_image_moves_by_no_more_than_two_zeros() {
    let mut most = 0.0_f64;
    for radii in [
        (1.0, 1.0),
        (30.0, 30.0),
        (0.01, 0.01),
        (1.0, 0.4),
        (1.0, 1e-3),
        (1.0, 1e-5),
        (1.0, 3e-6),
        (100.0, 1e-6),
    ] {
        for mid in [0.0, 1e-6, 0.7, FRAC_PI_2] {
            let tangent = (radii.1 * mid.cos()).atan2(-radii.0 * mid.sin());
            for size in 0..=9 {
                let half = 0.5 * TAU * 10_f64.powf(-f64::from(size) / 1.5);
                let span = (mid - half, mid + half);
                for lean in [0.0, 1e-6, 1e-4, 1e-2, 0.3, 0.8, FRAC_PI_2, 2.5] {
                    let (carrier, tilt) = standing(radii, tangent + lean, span);
                    let off = moved(&carrier, span) / Z;
                    let bound = 2.0 * (0.5 * tilt).tan() + 1e-3;
                    assert!(
                        off <= bound,
                        "{radii:?} over {span:?}, {lean} off, tilt {tilt:e}: \
                         moved {off} zeros of {bound}"
                    );
                    most = most.max(off);
                }
            }
        }
    }
    assert!(most >= 1.0, "no arc comes near the bound: {most}");
}

/// **Charting an edge widens a box by a few roundings at its own size**: the
/// middle of each kind's image, on the tilted plane, against the widest that
/// the size's own rounding is. Red where the offset from an image's stored
/// point to its middle is a difference of two turned vectors, where a direction
/// is divided by its length, and where a chart reads its second axis as a cross
/// product.
#[test]
fn charting_an_edge_widens_it_by_a_few_roundings() {
    let i = <Interval as Real>::from_f64;
    let tilted = Frame::new(
        Point3::new(1e3, 700.0, -300.0),
        Vec3::new(1.0, 2.0, 3.0),
        Vec3::new(3.0, 0.0, -1.0),
    );
    let frame = tilted.fixture_at(i);
    let plane = Charted::record(SurfaceKey::default(), &Surface::Plane { frame });
    let size = 40.0;
    let mut most = [0.0_f64; 3];
    for k in 0..60 {
        let turn = 0.1 * f64::from(k);
        let toward = tilted.u_ref() * turn.cos() + tilted.v_ref() * turn.sin();
        let on = Frame::new(tilted.at_local((3.0, -7.0, 0.0)), tilted.axis(), toward);
        let (line, length) = Line::chord(on.origin(), on.at_local((size, 0.0, 0.0)));
        let (p, q) = (Size::fixture(size), Size::fixture(0.4 * size));
        let edges = [
            (Curve3::Line(line), (0.0, length)),
            (Curve3::Circle(Circle::new(on, p)), (turn, turn + 1.0)),
            (Curve3::Ellipse(Ellipse::new(on, p, q)), (turn, turn + 1.0)),
        ];
        for ((edge, (t0, t1)), most) in edges.into_iter().zip(&mut most) {
            let edge = edge.fixture_at(Stated(i));
            let span = Span::new(&edge, (i(t0), i(t1)));
            let key = SurfaceKey::default();
            let held = InOnePlane::on_record(&plane, [(key, span), (key, span)]).unwrap();
            let at = held.spans[0].carrier.eval(i(0.5 * (t0 + t1)));
            for x in [at.x, at.y] {
                let ends = x.ends().unwrap();
                *most = most.max((ends.hi() - ends.lo()) / (size * f64::EPSILON));
            }
        }
    }
    println!("{most:?} roundings");
    assert!(most.iter().all(|&most| most <= 26.0), "{most:?} roundings");
}

/// **A line's image does not move with where the line's origin stands**: a
/// millimetre's edge that rises two zeros, its origin 10 km behind it. Red
/// where the image is placed at the line's origin.
#[test]
fn a_lines_image_is_placed_at_the_edge() {
    let rise = 2.0 * Z / 1e-3;
    let dir = Vec3::new(1.0, 0.0, rise);
    let far = 1e4;
    let (line, _) = Line::chord(Point3::new(0.0, 0.0, -Z) - dir * far, Point3::origin());
    let line = Curve3::Line(line);
    let off = moved(&line, (far, far + 1e-3));
    assert!(off <= 0.1 * Z, "moved {off:e}");
}

/// **A short arc still meets its neighbour at their vertex**: 6 mm of the
/// unit circle, its plane tilted by the 4·10⁻⁴ that keeps it within the
/// zero of the face, and a line from its end. Red where
/// the image is placed at the circle's centre.
#[test]
fn a_short_tilted_arc_meets_at_its_joint() {
    let span = (FRAC_PI_2 - 3e-3, FRAC_PI_2 + 3e-3);
    let (arc, tilt) = standing((1.0, 1.0), 0.0, span);
    assert!(tilt > 4e-4, "{tilt:e}");
    let end = arc.eval(span.1);
    let vertex = Point3::new(end.x, end.y, 0.0);
    let (line, length) = Line::chord(vertex, vertex + Vec3::new(-0.3, 1.0, 0.0));
    let line = Curve3::Line(line);
    let joined = |c, params, which| Span::new(c, params).joined(which, vertex, band());
    let a = joined(&arc, span, SpanEnd::Stop);
    let b = joined(&line, (0.0, length), SpanEnd::Start);
    let got = pair(a, b).meet(band()).unwrap();
    let [m] = got.points[..] else {
        panic!("{got:?}");
    };
    assert!(
        matches!(
            (m.on_a, m.on_b),
            (Hit::End(SpanEnd::Stop), Hit::End(SpanEnd::Start))
        ),
        "{m:?}"
    );
}

/// **A line's reach is read against the arc's shadow, not its circle's**:
/// arcs tilted about their chord until their crown stands 0.9 zeros over the
/// face, and a line down their middle that stops just past the crown's shadow
/// or just short of it. The circles stand off their own shadows by 30 to
/// 3,000 zeros there, and `past` is half of that.
#[test]
fn a_line_that_stops_by_a_short_tilted_arc_reads_its_shadow() {
    for (r, chord, zero) in [(1.0, 0.005, 1e-9), (0.5, 0.01, 1e-7), (1.0, 0.0003, 1e-12)] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let half = f64::asin(chord / (2.0 * r));
        let rise = r * (1.0 - half.cos());
        let (sin, cos) = (0.9 * zero / rise).asin().sin_cos();
        let bulge = Vec3::new(0.0, cos, sin);
        let axis = Vec3::new(1.0, 0.0, 0.0).cross(bulge);
        let centre = Point3::origin() - bulge * (r * half.cos());
        let arc = Curve3::Circle(Circle::new(
            Frame::new(centre, axis, bulge),
            Size::fixture(r),
        ));
        let past = 0.5 * r * (1.0 - cos);
        assert!(past > 11.0 * zero, "r {r}: past {past:e}");
        let crown = arc.eval(0.0).y;
        for (from, meetings) in [(-0.1, 1), (0.1, 0)] {
            let stop = Point3::new(0.0, crown + past, 0.0);
            let (line, length) = Line::chord(Point3::new(0.0, crown + from, 0.0), stop);
            let line = Curve3::Line(line);
            let (a, b) = (
                Span::new(&arc, (-half, half)),
                Span::new(&line, (0.0, length)),
            );
            for held in [pair(a, b), pair(b, a)] {
                let got = held.meet(band).unwrap();
                assert_eq!(got.points.len(), meetings, "r {r}, from {from}: {got:?}");
            }
        }
    }
}

/// **A line that stops by a whole thin ellipse reads its true side.** The
/// ellipse has no vertex, its middle stands by its sharp end, and it leans
/// within the zero of the face; the line comes in square to its long axis and
/// stops 25 zeros short of the shadow or past it. Red where the image is
/// turned to run along its shadow at the middle: its far part then swings past
/// where the line stops.
#[test]
fn a_line_that_stops_by_a_whole_thin_ellipse_reads_its_side() {
    let (p, q) = (1.0, 3e-6);
    for (mid, lean) in [(q, 1e-6), (q, -1e-6), (0.6 * q, 1e-6), (1.7 * q, -1e-6)] {
        let span = (mid - 0.5 * TAU, mid + 0.5 * TAU);
        let (oval, _) = standing((p, q), lean, span);
        for t in [2.6, -2.6] {
            let at = oval.eval(t);
            let out = at.y.signum();
            for (by, meetings) in [(25.0, 0), (-25.0, 1)] {
                let stop = Point3::new(at.x, at.y + out * by * Z, 0.0);
                let from = Point3::new(at.x, at.y + out * 0.3, 0.0);
                let (line, length) = Line::chord(from, stop);
                let line = Curve3::Line(line);
                let (a, b) = (
                    Span::new(&oval, span).endless(),
                    Span::new(&line, (0.0, length)),
                );
                for held in [pair(a, b), pair(b, a)] {
                    let label = format!("{lean} off, by {t}, stopping {by} zeros out");
                    let got = held.meet(band());
                    let got = got.unwrap_or_else(|why| panic!("{label}: {why:?}"));
                    assert_eq!(got.points.len(), meetings, "{label}: {got:?}");
                }
            }
        }
    }
}

/// **A span said to have no ends has to close on itself**: a whole circle so
/// said is read, as a sketch's and as an edge, and half of one refuses.
#[test]
fn an_endless_span_that_does_not_close_refuses() {
    let (from, to) = (Point2::new(-3.0, 0.5), Point2::new(3.0, 0.5));
    let line = SketchSpan::line(&SketchLine::through(from, to).unwrap(), to);
    let up = Vec3::new(0.0, 0.0, 1.0);
    let frame = Frame::new(Point3::origin(), up, Vec3::new(1.0, 0.0, 0.0));
    let round = Curve3::Circle(Circle::new(frame, Size::fixture(1.0)));
    let (chord, length) = Line::chord(Point3::new(-3.0, 0.5, 0.0), Point3::new(3.0, 0.5, 0.0));
    let chord = Curve3::Line(chord);
    let read = |sweep: f64, stop: f64| {
        let arc = Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep,
        };
        let sketched = SketchSpan::arc(Point2::new(1.0, 0.0), Point2::new(stop, 0.0), arc);
        let edge = Span::new(&round, (0.0, sweep)).endless();
        [
            InOnePlane::in_sketch(sketched.unwrap().endless(), line.clone()).meet(band()),
            pair(edge, Span::new(&chord, (0.0, length))).meet(band()),
        ]
    };
    for got in read(TAU, 1.0) {
        assert_eq!(got.unwrap().points.len(), 2);
    }
    for got in read(0.5 * TAU, -1.0) {
        let why = got.unwrap_err().fault;
        assert!(
            matches!(why, MeetFault::Unsettled(Unsettled::Meter { row }) if row == MeetRead::EndOff.erased()),
            "{why:?}"
        );
    }
}

/// **A meeting's two places are one point, whichever span comes first.** On a
/// circle ten kilometres in radius rounding is the size of a picometre's
/// band, so an arm's root can miss one of the two curves; no pair then
/// answers with the two apart, and the two orders refuse about alike. Red in
/// one order of the line and circle, and of the ellipse and circle, where the
/// gap is read from the arm's own point.
#[test]
fn a_meetings_places_are_one_point_in_either_order() {
    const R: f64 = 1e4;
    const FINE: f64 = 1e-12;
    let band = Band::new(FINE, 10.0 * FINE).unwrap();
    let flat = |centre: Point3<f64>, toward: f64| {
        let seam = Vec3::new(toward.cos(), toward.sin(), 0.0);
        Frame::new(centre, Vec3::new(0.0, 0.0, 1.0), seam)
    };
    // Refused with the circle first, and second.
    let mut refused = [[0; 2]; 2];
    for i in 0..60 {
        let (t, lean) = (0.0613 * f64::from(i), 0.7 * f64::from(i));
        let round = Circle::new(flat(Point3::origin(), 0.0), Size::fixture(R));
        let round = Curve3::Circle(round);
        let q = round.eval(t);
        let along = Vec3::new(lean.cos(), lean.sin(), 0.0);
        let (line, length) = Line::chord(q - along, q + along);
        // An ellipse whose point at 0.8 is on the circle.
        let sizes = (Size::fixture(2.0), Size::fixture(1.0));
        let at = |centre| Curve3::Ellipse(Ellipse::new(flat(centre, lean), sizes.0, sizes.1));
        let oval = at(Point3::origin() + (q - at(Point3::origin()).eval(0.8)));
        let others = [(Curve3::Line(line), (0.0, length)), (oval, (0.2, 1.4))];
        for ((other, params), refused) in others.iter().zip(&mut refused) {
            let (a, b) = (
                Span::new(&round, (t - 0.3, t + 0.4)),
                Span::new(other, *params),
            );
            for (held, refused) in [pair(a, b), pair(b, a)].into_iter().zip(refused) {
                let Ok(got) = held.meet(band) else {
                    *refused += 1;
                    continue;
                };
                assert!(!got.points.is_empty(), "{i}");
                let [a, b] = &held.spans;
                let on = |s: &super::InPlane<f64>, hit| {
                    s.carrier.eval(Span::new(&s.carrier, s.params).at(hit))
                };
                for m in &got.points {
                    let apart = (on(a, m.on_a) - on(b, m.on_b)).norm();
                    assert!(apart <= FINE, "{i}: {apart:e} apart, {m:?}");
                }
            }
        }
    }
    for [first, second] in refused {
        assert!(first > 10 && second > 10, "refused {first}, and {second}");
    }
}
