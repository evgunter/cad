//! A spline that runs along a conic, as a lofted wall's rim does along the
//! round edge it was drawn from.

use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};

use super::*;
use crate::curve_face::composite::off_conic;

/// The quarter of the ellipse of semi-axes `a` along `x` and `b` along `y`
/// about `centre`, from its `x` end to its `y` end, as a rational spline of
/// degree two; `out` scales its middle weight, which is the conic's at one.
fn quarter(centre: Point3<f64>, (a, b): (f64, f64), out: f64) -> Curve3<f64> {
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2);
    let control = [(a, 0.0), (a, b), (0.0, b)]
        .map(|(x, y)| centre + Vec3::new(x, y, 0.0))
        .to_vec();
    let weights = vec![1.0, FRAC_1_SQRT_2 * out, 1.0];
    let net = geom::NurbsCurve3::new(knots.unwrap(), control, weights).unwrap();
    Curve3::Nurbs(Arc::new(net))
}

/// The conic [`quarter`] runs along, zero at its `x` end.
fn whole(centre: Point3<f64>, (a, b): (f64, f64)) -> Curve3<f64> {
    let frame = geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_x());
    if a.to_bits() == b.to_bits() {
        return Curve3::circle(centre, Vec3::unit_z(), Size::fixture(a), Vec3::unit_x());
    }
    Curve3::Ellipse(geom::Ellipse::new(
        frame,
        Size::fixture(a),
        Size::fixture(b),
    ))
}

/// **A spline that is its conic runs together with it**, from either end,
/// whichever is the longer, on the flat face they bound and on the round
/// wall, whichever is named first.
#[test]
fn a_spline_quarter_runs_together_with_the_conic_it_is() {
    let centre = Point3::new(0.3, -0.2, 0.0);
    for axes in [(1.0, 1.0), (0.05, 0.05), (1.0, 0.7), (0.2, 3.0)] {
        let (spline, conic) = (quarter(centre, axes, 1.0), whole(centre, axes));
        for (share, turn) in [(1.0, 1.0), (0.4, 1.0), (1.0, 0.3)] {
            for from in [SpanEnd::Start, SpanEnd::Stop] {
                let run = |carrier: &Curve3<f64>, end: f64, share: f64| EdgeRun {
                    carrier: carrier.clone(),
                    params: match from {
                        SpanEnd::Start => (0.0, end * share),
                        SpanEnd::Stop => (end * (1.0 - share), end),
                    },
                    from,
                };
                let (a, b) = (run(&spline, 1.0, share), run(&conic, FRAC_PI_2, turn));
                let up = Vec3::unit_z();
                let mut faces = vec![(plane(centre, up), up)];
                if axes.0.to_bits() == axes.1.to_bits() {
                    let radius = geom::Radius::fixture(axes.0, geom_core::Tol::witness());
                    let frame = geom::Frame::new(centre, up, Vec3::unit_x());
                    let out = (a.start() - centre).normalize();
                    faces.push((Surface::Cylinder { frame, radius }, out));
                }
                for (face, n) in &faces {
                    for (first, second) in [(&a, &b), (&b, &a)] {
                        let got = read_on(face, *n, first, second);
                        assert!(
                            matches!(got, Ok(EdgeSide::Together(_))),
                            "{axes:?}, {share} of the spline and {turn} of the conic from \
                             {from:?}: {got:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **The bound holds every point of the spline, and is within ten times the
/// farthest**, off the conic's plane as along it; a spline that bulges
/// past the band is on its side, and one that bulges less than the zero is
/// together with it.
#[test]
fn a_splines_distance_from_a_conic_is_bounded_by_its_coefficients() {
    let centre = Point3::new(0.3, -0.2, 0.0);
    let axes = (1.0, 0.7);
    let conic = whole(centre, axes);
    for (bulge, lift) in [
        (0.0, 0.0),
        (1e-6, 0.0),
        (0.1, 0.0),
        (0.0, 0.2),
        (-0.1, 0.05),
    ] {
        let spline = quarter(centre + Vec3::unit_z() * lift, axes, 1.0 + bulge);
        let Curve3::Nurbs(net) = &spline else {
            unreachable!()
        };
        for params in [(0.0, 1.0), (0.2, 0.7)] {
            let most = off_conic(net, params, &conic).unwrap();
            let farthest = (0..=400)
                .map(|k| {
                    let t = params.0 + (params.1 - params.0) * f64::from(k) / 400.0;
                    let p = spline.eval(t);
                    (0..=2000)
                        .map(|j| (conic.eval(FRAC_PI_2 * f64::from(j) / 2000.0) - p).norm())
                        .fold(f64::INFINITY, f64::min)
                })
                .fold(0.0, f64::max);
            // The conic's samples stand at most this far from its points.
            let grain = 5e-4;
            assert!(
                farthest <= most + grain && most <= 10.0 * farthest + 1e-12,
                "bulging {bulge}, lifted {lift}, over {params:?}: at most {most}, farthest {farthest}"
            );
        }
    }
    for (out, want) in [(1e-10, "Together"), (1e-5, "Negative"), (-1e-5, "Positive")] {
        let mut a = edge(quarter(centre, axes, 1.0 + out), 1.0);
        a.from = SpanEnd::Start;
        let b = edge(conic.clone(), FRAC_PI_2);
        let got = match read(&a, &b) {
            Ok(EdgeSide::Clear(clear)) => format!("{:?}", clear.side()),
            other => format!("{other:?}"),
        };
        assert!(got.contains(want), "bulging {out}: {got}");
    }
}
