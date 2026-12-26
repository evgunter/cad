//! **An image restated on its carrier run back**
//! ([`Pcurve::run_back`], [`geom::Curve3::reversed`]): at every `t` of the
//! span run back the image is the wall's point under the carrier at `t`,
//! and the pair certifies. The image as it stood is a function of the
//! parameter the carrier no longer has, so it refuses.

use geom::{Curve3, Frame, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Size, Tol, UnitVec3, Vec3};

use super::{Channel, ChartLine, Pcurve, PcurveCache, chart_pcurve_over};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The wall between two bulged columns, `(1, −1)` to `(1, 1)` at `z = 0`
/// and `2`, half as far out again at `z = 1`; and its column at `u = 0`
/// and row at `v = 0` as carriers over `[0, 1]`.
fn wall() -> (Surface<f64>, [Curve3<f64>; 2]) {
    let column =
        |y: f64| [(1.0, 0.0), (1.5, 1.0), (1.0, 2.0)].map(|(w, z)| Point3::new(w, w * y, z));
    let (left, right) = (column(-1.0), column(1.0));
    let line = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let arch = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = NurbsSurface::new(
        line(),
        arch(),
        left.iter().chain(&right).copied().collect(),
        vec![1.0; 6],
    )
    .unwrap();
    let curve = |knots, control: Vec<Point3<f64>>| {
        let weights = vec![1.0; control.len()];
        Curve3::Nurbs(NurbsCurve3::new(knots, control, weights).unwrap().into())
    };
    let row = curve(line(), vec![left[0], right[0]]);
    (
        Surface::Nurbs(net.into()),
        [curve(arch(), left.to_vec()), row],
    )
}

/// A wall, a carrier over a span of it, and the carrier's image there.
type Case = (
    &'static str,
    Surface<f64>,
    Curve3<f64>,
    (f64, f64),
    Pcurve<f64>,
);

/// Every form that restates: an iso column and row of a spline chart run
/// either way, and the analytic charts' harmonic rows, turning (a rim, a
/// parallel), sliding (a ruling, a line in a plane), and following a sine
/// (a tilted section of a cylinder).
fn cases() -> Vec<Case> {
    let (net, [column, row]) = wall();
    let mut out = vec![
        (
            "a column",
            net.clone(),
            column,
            (0.0, 1.0),
            Pcurve::iso_column(0.0, (0.0, 1.0), (0.0, 1.0)),
        ),
        (
            "a row",
            net,
            row,
            (0.0, 1.0),
            Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0)),
        ),
    ];
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let cylinder = Surface::Cylinder {
        frame,
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let sphere = Surface::Sphere {
        frame,
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let plane = Surface::Plane { frame };
    let ring = |z: f64, r: f64| {
        Curve3::circle(
            Point3::new(0.0, 0.0, z),
            Vec3::unit_z(),
            Size::fixture(r),
            Vec3::unit_x(),
        )
    };
    let up = Curve3::line(
        Point3::new(1.0, 0.0, 0.0),
        UnitVec3::squared(Vec3::unit_z()),
    );
    let across = Curve3::line(
        Point3::new(0.5, 0.25, 0.0),
        UnitVec3::squared(Vec3::unit_x()),
    );
    for (what, wall, carrier, span) in [
        ("a rim", cylinder.clone(), ring(0.5, 1.0), (0.25, 1.5)),
        ("a ruling", cylinder.clone(), up, (0.25, 1.5)),
        ("a parallel", sphere, ring(0.6, 0.8), (0.25, 1.5)),
        ("a line in a plane", plane, across, (0.25, 1.5)),
    ] {
        let image = chart_pcurve_over(&carrier, span.0, span.1, &wall, band()).unwrap();
        assert!(
            matches!(image, Pcurve::Harmonic { .. }),
            "{what}: {image:?}"
        );
        out.push((what, wall, carrier, span, image));
    }
    // A plane tilted half a unit in one about the horizontal the ellipse
    // starts at: the rim's azimuth, and a height that follows its sine.
    let section = |b: f64| {
        let (sin, cos) = (b.sin(), b.cos());
        let carrier = Curve3::ellipse(
            Point3::new(0.0, 0.0, 0.5),
            Vec3::new(-0.5 * cos, -0.5 * sin, 1.0).normalize(),
            Size::fixture(1.0),
            Size::fixture(1.25_f64.sqrt()),
            Vec3::new(sin, -cos, 0.0),
        );
        carrier.unwrap()
    };
    let tilt = 0.7_f64;
    out.push((
        "a tilted section of a cylinder",
        cylinder,
        section(tilt),
        (0.25, 1.5),
        Pcurve::Harmonic {
            u: Channel::Angle {
                phase: tilt - core::f64::consts::FRAC_PI_2,
                winding: 1,
            },
            v: Channel::Free {
                c: 0.5,
                a: 0.0,
                b: 0.5,
                l: 0.0,
            },
        },
    ));
    out
}

/// The module's fact, over every form that restates: at both ends and
/// inside, and to the bit the image's own point there.
#[test]
fn an_image_run_back_is_the_walls_point_under_the_carrier_run_back() {
    for (what, wall, carrier, (t0, t1), image) in cases() {
        PcurveCache::certify(image.clone(), t0, t1, &carrier, &wall, band())
            .unwrap_or_else(|e| panic!("{what}, the premise: {e:?}"));
        let (back, run) = (
            carrier.reversed(),
            image
                .run_back()
                .unwrap_or_else(|| panic!("{what}: {image:?}")),
        );
        let (s0, s1) = (-t1, -t0);
        for i in 0..=8 {
            let s = s0 + (s1 - s0) * f64::from(i) / 8.0;
            let (uv, was) = (run.eval(s), image.eval(-s));
            assert_eq!((uv.x, uv.y), (was.x, was.y), "{what} at {s}");
            let off = (wall.eval(uv.x, uv.y) - back.eval(s)).norm();
            assert!(off < band().zero(), "{what}: {off:e} off at {s}");
        }
        PcurveCache::certify(run, s0, s1, &back, &wall, band())
            .unwrap_or_else(|e| panic!("{what}, run back: {e:?}"));
        let kept = PcurveCache::certify(image, s0, s1, &back, &wall, band());
        assert!(kept.is_err(), "{what}: the image as it stood");
    }
}

/// **A column of unlike weights run back is one spline space with a carrier
/// whose weights run back too, and with no other**: the wall's column at
/// weights 1, 0.7, 0.5, under the carrier of its reversed net. The reversed
/// points under the weights as they stood are another curve, off the column
/// where it is sampled. *Breaks if* the two rows of weights are compared as
/// they are stored.
#[test]
fn a_column_run_back_meets_only_weights_run_back() {
    let (Surface::Nurbs(plain), [Curve3::Nurbs(column), _]) = wall() else {
        panic!("a spline wall and its column")
    };
    let weights = [1.0, 0.7, 0.5];
    let net = NurbsSurface::new(
        plain.knot_values_u().clone(),
        plain.knot_values_v().clone(),
        plain.control().to_vec(),
        [weights, weights].concat(),
    )
    .unwrap();
    let forth = NurbsCurve3::new(
        column.knot_values().clone(),
        column.control().to_vec(),
        weights.to_vec(),
    )
    .unwrap();
    let back = forth.reversed();
    let kept = NurbsCurve3::new(
        back.knot_values().clone(),
        back.control().to_vec(),
        weights.to_vec(),
    )
    .unwrap();
    let image = Pcurve::iso_column(0.0, (0.0, 1.0), (0.0, 1.0));
    let run = image.run_back().unwrap();
    let wall = Surface::Nurbs(net.into());
    let read = |carrier: NurbsCurve3<f64>| {
        let carrier = Curve3::Nurbs(carrier.into());
        PcurveCache::certify(run.clone(), -1.0, 0.0, &carrier, &wall, band())
    };
    read(back).unwrap_or_else(|e| panic!("the column run back: {e:?}"));
    let refused = read(kept);
    assert!(
        matches!(
            refused,
            Err(super::PcurveCertifyError::ResidualExceeded {
                check: super::PcurveCheck::MapResidual,
                ..
            })
        ),
        "{refused:?}"
    );
}

/// **A stored net answers for a carrier of its own weights alone.** An arc
/// of three points in a plane, imaged at weights 1, 0.7, 1, and the carrier
/// of the same points at 1, 0.8, 1: they stand apart, and no control point
/// says so. *Breaks if* the stored net's weights are not compared with the
/// carrier's.
#[test]
fn a_stored_net_refuses_a_carrier_of_other_weights() {
    let arc = |w: f64| {
        let points = [(0.0, 0.0), (1.0, 2.0), (2.0, 0.0)].map(|(x, y)| Point3::new(x, y, 0.0));
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = NurbsCurve3::new(knots, points.to_vec(), vec![1.0, w, 1.0]).unwrap();
        Curve3::Nurbs(net.into())
    };
    let plane = Surface::Plane {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let image = chart_pcurve_over(&arc(0.7), 0.0, 1.0, &plane, band()).unwrap();
    assert!(matches!(image, Pcurve::Projected(_)), "{image:?}");
    PcurveCache::certify(image.clone(), 0.0, 1.0, &arc(0.7), &plane, band())
        .unwrap_or_else(|e| panic!("its own: {e:?}"));
    let refused = PcurveCache::certify(image, 0.0, 1.0, &arc(0.8), &plane, band()).map(|_| ());
    assert!(
        format!("{refused:?}").contains("knots or weights are not the carrier's"),
        "{refused:?}"
    );
}

/// The forms that do not restate say so: an arc rim, and a general image.
#[test]
fn an_arc_rim_and_a_general_image_state_no_run_back() {
    let line = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let rim = Pcurve::<f64>::IsoArc {
        line: ChartLine::row(0.0),
        g0: 0.0,
        gd: 1.0,
        t0: 0.0,
        angle: 1.0,
        breaks: line(),
        ends: Box::default(),
    };
    assert!(rim.run_back().is_none(), "an arc rim");
    let ends = vec![
        geom_core::Point2::new(0.0, 0.0),
        geom_core::Point2::new(1.0, 1.0),
    ];
    let net = geom::NurbsCurve2::new(line(), ends, vec![1.0; 2]).unwrap();
    assert!(Pcurve::General(net.into()).run_back().is_none(), "a net");
}
