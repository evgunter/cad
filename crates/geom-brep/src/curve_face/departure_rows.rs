//! **Which side of a cone or a spline chart a span leaves its end to**
//! ([`super::carrier_distance::departure`],
//! [`super::carrier_distance::chart_departure`]). Each answer is held
//! against points of the span measured on the surface's own equation,
//! written out here.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

use super::carrier_distance::{Leaves, WallRead, chart_departure, departure};
use crate::curve_pair::{Span, SpanEnd};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn quadratic(control: [Point3<f64>; 3]) -> Curve3<f64> {
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, control.to_vec(), vec![1.0; 3]).unwrap(),
    ))
}

fn line(from: Point3<f64>, along: Vec3<f64>) -> Curve3<f64> {
    Curve3::line(from, UnitVec3::squared(along))
}

/// The cone about `z` from the origin, its rulings at 45°.
fn cone() -> Surface<f64> {
    Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        slope: geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    }
}

/// Both ends of a span: the span over `[0, t]` from its start, and the
/// same points walked from the far end of the carrier turned round.
fn from_either_end(curve: &Curve3<f64>, t: f64) -> [(Curve3<f64>, (f64, f64), SpanEnd); 2] {
    let back = match curve {
        Curve3::Line(l) => line(curve.eval(t), -l.dir.get()),
        Curve3::Nurbs(n) => {
            let mut control = n.control().to_vec();
            control.reverse();
            quadratic(control.try_into().unwrap())
        }
        _ => unreachable!("a line or a quadratic"),
    };
    [
        (curve.clone(), (0.0, t), SpanEnd::Start),
        (back, (0.0, t), SpanEnd::Stop),
    ]
}

/// **A span leaves a point of a cone on it, inside it or outside**: a ruling
/// and a circle of latitude lie on it, a line along the wall across the
/// ruling leaves it outside at second order, a chord goes in, and a spline
/// that starts along the ruling goes where it bends. A line that comes back
/// to the cone further on leaves to the side it takes first. Red where a
/// cone reads no departure.
#[test]
fn a_span_leaves_a_cone_to_the_side_its_points_stand_on() {
    let (cone, at) = (cone(), Point3::new(1.0, 0.0, 1.0));
    let ruling = Vec3::new(1.0, 0.0, 1.0);
    let bent = |toward: f64| {
        let out = Vec3::new(1.0, 0.0, -1.0) * toward;
        quadratic([at, at + ruling * 0.2, at + ruling * 0.4 + out])
    };
    let rows = [
        ("up the ruling", line(at, ruling), 0.5, Leaves::On),
        ("across it", line(at, Vec3::unit_y()), 0.5, Leaves::Above),
        ("a chord", line(at, -Vec3::unit_x()), 1.0, Leaves::Below),
        ("past a chord", line(at, -Vec3::unit_x()), 3.0, Leaves::Below),
        ("away", line(at, Vec3::unit_x()), 1.0, Leaves::Above),
        ("bent out", bent(0.05), 1.0, Leaves::Above),
        ("bent in", bent(-0.05), 1.0, Leaves::Below),
        ("not bent", bent(0.0), 1.0, Leaves::On),
    ];
    for (what, curve, t, want) in rows {
        let near = curve.eval(0.05);
        let stands = near.x.hypot(near.y) - near.z;
        let side = |height: f64| match height {
            h if h > 1e-12 => Leaves::Above,
            h if h < -1e-12 => Leaves::Below,
            _ => Leaves::On,
        };
        assert_eq!(side(stands), want, "{what}: the row's own statement");
        for (curve, params, from) in from_either_end(&curve, t) {
            let span = Span::new(&curve, params);
            let got = departure(WallRead::Kind, &span, from, &cone, band());
            assert_eq!(got.unwrap(), want, "{what} from {from:?}");
        }
    }
    let circle = Curve3::circle(
        Point3::new(0.0, 0.0, 1.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let span = Span::new(&circle, (0.0, 2.0));
    let got = departure(WallRead::Kind, &span, SpanEnd::Start, &cone, band());
    assert_eq!(got.unwrap(), Leaves::On, "a circle of latitude");
}

/// The wall `z = −k·x²` over `|x|, |y| ≤ 1`, as a spline chart, `flip`
/// turning its normal over.
fn bowed(k: f64, flip: bool) -> Surface<f64> {
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ends = if flip { [1.0, -1.0] } else { [-1.0, 1.0] };
    let control = [(-1.0, -k), (0.0, k), (1.0, -k)]
        .into_iter()
        .flat_map(|(x, z)| ends.map(|y| Point3::new(x, y, z)))
        .collect();
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap(),
    ))
}

/// **A span leaves a point of a spline chart on it, or to a side its points
/// stand on**, whichever way the chart's own normal runs, `z` called out:
/// - a straight ruling and a parabola of the wall lie on it;
/// - a line along the tangent plane across the rulings leaves it at second
///   order, and so does one that rises less than the wall falls away;
/// - of two parabolas tangent to the wall, the one that bends more goes in;
/// - a line that dips into the wall and comes out of it again leaves in.
///
/// Red where the chart's side is read by the direction alone.
#[test]
fn a_span_leaves_a_spline_chart_to_the_side_its_points_stand_on() {
    let k = 0.2;
    let o = Point3::origin();
    let parabola = |k: f64| {
        // `z = −k·x²` over `x ∈ [0, 0.8]`.
        let end = 0.8;
        quadratic([
            o,
            Point3::new(0.5 * end, 0.0, 0.0),
            Point3::new(end, 0.0, -k * end * end),
        ])
    };
    let slanted = |z: f64| line(o, Vec3::new(1.0, 0.0, z));
    let rows = [
        ("a ruling", line(o, Vec3::unit_y()), Leaves::On),
        ("the wall's parabola", parabola(k), Leaves::On),
        ("the tangent", slanted(0.0), Leaves::Above),
        ("a flatter parabola", parabola(0.9 * k), Leaves::Above),
        ("a tighter parabola", parabola(1.1 * k), Leaves::Below),
        ("up", slanted(0.5), Leaves::Above),
        ("in, and out again", slanted(-0.05), Leaves::Below),
        ("in", slanted(-0.7), Leaves::Below),
    ];
    for (what, curve, want) in rows {
        let near = curve.eval(0.1);
        let stands = near.z + k * near.x * near.x;
        let own = match want {
            Leaves::Above => stands > 1e-6,
            Leaves::Below => stands < -1e-6,
            Leaves::On => stands.abs() < 1e-12,
        };
        assert!(own, "{what}: the row's own statement, {stands:e}");
        for (curve, params, from) in from_either_end(&curve, 1.0_f64.min(0.8)) {
            // A quadratic turned round ends at parameter 1.
            let params = match (&curve, from) {
                (Curve3::Nurbs(_), _) => (0.0, 1.0),
                _ => params,
            };
            for flip in [false, true] {
                let span = Span::new(&curve, params);
                let read = |outward| {
                    chart_departure(
                        WallRead::Kind,
                        &span,
                        from,
                        &bowed(k, flip),
                        outward,
                        band(),
                    )
                };
                let turned = match want {
                    Leaves::Above => Leaves::Below,
                    Leaves::Below => Leaves::Above,
                    Leaves::On => Leaves::On,
                };
                assert_eq!(read(Vec3::unit_z()), Some(want), "{what} {from:?} {flip}");
                assert_eq!(read(-Vec3::unit_z()), Some(turned), "{what} {from:?} {flip}");
            }
        }
    }
}

/// **A span that runs past the chart's side is read on neither side of it**
/// where nothing of it beside the end is off it: a line along the ruling,
/// from the end of the ruling outward. Red on a foot pressed against the
/// side read as a square one.
#[test]
fn a_span_past_the_charts_side_reads_nothing() {
    let end = Point3::new(0.0, 1.0, 0.0);
    let away = line(end, Vec3::unit_y());
    let span = Span::new(&away, (0.0, 0.5));
    let read = chart_departure(
        WallRead::Kind,
        &span,
        SpanEnd::Start,
        &bowed(0.2, false),
        Vec3::unit_z(),
        band(),
    );
    assert_eq!(read, None);
}
