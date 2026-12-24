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
use geom_core::{Band, Point3, Size, Vec3};

use super::{Charted, InOnePlane};
use crate::curve_pair::{Hit, Span, SpanEnd};
use crate::keys::SurfaceKey;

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
            let (p, q) = (carrier.eval(t), held.a.carrier.eval(t));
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

/// **An edge's image is within two zeros of its charted points, and within
/// one where the arc rises four zeros over its chord** (module docs). The
/// arcs are drawn by that rise, each hinged about its middle's tangent and
/// about directions leaning off it. Red where a conic's image is placed at
/// its centre: a short arc's then stands off its own ends by any multiple
/// of the zero.
#[test]
fn an_edges_image_moves_by_no_more_than_two_zeros() {
    let mut most = 0.0_f64;
    for radii in [(1.0, 1.0), (1.0, 0.4), (30.0, 30.0), (0.01, 0.01)] {
        for rise in [
            0.5,
            1.0,
            1.9,
            2.0,
            2.1,
            3.0,
            4.0,
            10.0,
            1e2,
            1e4,
            1e6,
            f64::MAX,
        ] {
            for mid in [0.0, 0.7, 2.9] {
                // The arc's radius of curvature at its middle, and its
                // speed there.
                let (p, q) = radii;
                let speed = (p * f64::sin(mid)).hypot(q * f64::cos(mid));
                let bend = speed.powi(3) / (p * q);
                let half = ((2.0 * rise * Z * bend).sqrt() / speed).min(0.5 * TAU);
                let span = (mid - half, mid + half);
                let tangent = (q * mid.cos()).atan2(-p * mid.sin());
                for lean in [0.0, 1e-6, 1e-4, 1e-2, 0.3, 0.8, FRAC_PI_2, 2.5] {
                    let (carrier, tilt) = standing(radii, tangent + lean, span);
                    let off = moved(&carrier, span) / Z;
                    let label = format!("{radii:?} rising {rise} zeros, {lean} off, tilt {tilt:e}");
                    assert!(off <= 2.01, "{label}: moved {off} zeros");
                    assert!(off <= 1.0 || rise < 4.0, "{label}: moved {off} zeros");
                    most = most.max(off);
                }
            }
        }
    }
    assert!(most >= 1.0, "no arc comes near the bound: {most}");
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
