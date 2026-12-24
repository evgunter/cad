//! Reviewer's draws for PR 10733: edges that follow the rim over all or part
//! of themselves and are not decided the rim. Prints what `crossings` says.
use super::*;
use geom::Curve3;
use geom_core::{Size, Vec3};

/// The `[0, 90°]` arc of radius `r` as a rational quadratic, then a second
/// Bézier leaving it tangent, straight on, bent by `bend`.
fn follow_then_leave(r: f64, bend: f64) -> Curve3<f64> {
    let p = |x: f64, y: f64| Point3::new(r * x, r * y, 0.0);
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let knots = geom_core::spline::KnotVector::clamped(
        vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
        2,
    )
    .unwrap();
    Curve3::Nurbs(std::sync::Arc::new(
        geom::NurbsCurve3::new(
            knots,
            vec![p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0), p(-0.5, 1.0), p(-1.0, 1.0 + bend)],
            vec![1.0, s, 1.0, 1.0, 1.0],
        )
        .unwrap(),
    ))
}

#[test]
#[ignore = "a reviewer's draw"]
fn rv_hug() {
    for eps in [1e-9, 1e-6, 1.37e-12] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for r in [1e-4_f64.max(1e4 * eps), 1.0] {
            let rim = Rim::of_circle(&geom::Circle::new(
                geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                Size::fixture(r),
            ));
            let show = |what: &str, k: &Curve3<f64>, span: (f64, f64)| {
                let ends = [span.0, span.1].map(|t| on_rim(rim, k.eval(t), band).ok());
                let got = crossings_on(k, span, rim, band);
                let met = geom_brep::curve_pair::meet(
                    &geom_brep::curve_pair::Span::new(k, span),
                    &geom_brep::curve_pair::Span::new(&rim.circle(), Locus::<f64>::period()),
                    band,
                );
                let shared = met.as_ref().map(|m| (m.shared, m.points.len())).ok();
                let got = match got {
                    Ok(Some(c)) => format!("{} cuts", c.len()),
                    Ok(None) => "UNREAD".into(),
                    Err(RimUnread::ReaderInBand(d)) => format!("in band {:?}", d.reading().predicate),
                    Err(e) => format!("{e:?}"),
                };
                println!("eps {eps:e} r {r:e} {what}: ends on rim {ends:?} -> {got}; meet shared {shared:?}");
            };
            show("spline follows 90° then leaves", &follow_then_leave(r, 0.3), (0.0, 1.0));
            show("spline follows 90°, its own part", &follow_then_leave(r, 0.3), (0.0, 0.5));
            show("spline follows from its middle", &follow_then_leave(r, 0.3), (0.2, 0.7));
            for (what, k) in [("tiny", 1e-1), ("short", 30.0), ("long", 1e3)] {
                // An arc of another radius, tangent to the rim at angle 0,
                // whose span stands off it by `k` zeros at each end.
                for d in [0.5_f64, 0.1, 0.01, 1e-3] {
                    if d * r < 30.0 * eps {
                        continue;
                    }
                    let big = r * (1.0 + d);
                    // off = x²/2 · (1/r − 1/big)
                    let x = (2.0 * k * eps / (1.0 / r - 1.0 / big)).sqrt();
                    let h = (x / big).min(3.0);
                    let c = Curve3::circle(
                        Point3::new(r - big, 0.0, 0.0),
                        Vec3::unit_z(),
                        Size::fixture(big),
                        Vec3::unit_x(),
                    );
                    show(&format!("arc {what} radius +{d}"), &c, (-h, h));
                    let e = Curve3::Ellipse(geom::Ellipse::new(
                        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_y()),
                        Size::fixture(r * (1.0 + d)),
                        Size::fixture(r),
                    ));
                    let q = core::f64::consts::FRAC_PI_2;
                    show(&format!("ellipse {what} a +{d}"), &e, (-q - h, -q + h));
                }
            }
        }
    }
}
