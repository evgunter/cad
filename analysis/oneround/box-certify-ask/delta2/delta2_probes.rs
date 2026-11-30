//! Reviewer probes for the second delta read of PR 7272 (head 1e656c82).
//! Child module of `session_box::tests` (see `delta2_probes.patch`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use super::*;
use crate::{CertifyError, EdgeCurve, EdgeCurveSpec, NurbsLane};
use geom_core::spline::KnotVector;
use std::sync::Arc;

fn held() -> EdgeCurve<f64> {
    let o = Point3::origin();
    let x = Point3::new(1.0, 0.0, 0.0);
    EdgeCurve::certify(
        EdgeCurveSpec::line_between(o, x),
        o,
        x,
        |_| None,
        geom_core::test_support::fixture_lever(1.0),
        band(),
        NurbsLane::certified(),
    )
    .unwrap()
}

fn said(e: &CertifyError) -> String {
    e.render(crate::recourse::Reading::Build)
}

/// E2: a NaN or an infinite coordinate at each of the five doors. None
/// is admitted, and none is told "past the box by inf m".
#[test]
fn e2_non_finite_coordinates_at_every_door() {
    let o = Point3::origin();
    let x = Point3::new(1.0, 0.0, 0.0);
    let inf = Point3::new(f64::INFINITY, 0.0, 0.0);
    let ninf = Point3::new(0.0, f64::NEG_INFINITY, 0.0);
    let nan = Point3::new(0.0, 0.0, f64::NAN);
    let held = held();
    let good = EdgeCurveSpec::line_between(o, x);
    let inf_origin = EdgeCurveSpec {
        carrier: Curve3::line(inf, geom_core::UnitVec3::exact_x()),
        ..good.clone()
    };
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let inf_net = EdgeCurveSpec {
        carrier: Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(
                knots,
                vec![o, Point3::new(0.5, f64::INFINITY, 0.0), x],
                vec![1.0; 3],
            )
            .unwrap(),
        )),
        ..good.clone()
    };
    let cases: Vec<(&str, &EdgeCurveSpec<f64>, (Point3<f64>, Point3<f64>))> = vec![
        ("+inf end", &good, (o, inf)),
        ("-inf end", &good, (ninf, x)),
        ("NaN end", &good, (nan, x)),
        ("both ends inf", &good, (inf, inf)),
        ("inf end beside an end 5 km out", &good, (Point3::new(5e3, 0.0, 0.0), inf)),
        ("line stored at an infinite origin", &inf_origin, (o, x)),
        ("spline with an infinite control point", &inf_net, (o, x)),
    ];
    for (name, spec, ends) in cases {
        // The two recertifying doors read a held edge: carry the held
        // line onto this case's carrier, unasked, as a move would.
        let held = held.carried(spec.carrier.clone(), 1.0, held.description().clone(), held.authority());
        for (door, got) in every_door(spec, &held, ends).into_iter().enumerate() {
            let Err(e) = got else {
                panic!("{name}, door {door}: ADMITTED");
            };
            let text = said(&e);
            if door == 0 || door == 3 {
                eprintln!("{name}, door {door}: {}", text.chars().take(230).collect::<String>());
            }
            assert!(
                !text.contains("inf m") && !text.contains("NaN m"),
                "{name}, door {door}: {text}"
            );
        }
    }
}

/// E4: each sentence of N3 against the body it names.
#[test]
fn e4_span_rules() {
    let o = Point3::origin();
    let x = Point3::new(1.0, 0.0, 0.0);
    let far = Point3::new(2e3, 0.0, 0.0);
    let nan = Point3::new(f64::NAN, 0.0, 0.0);
    let certify = |spec: EdgeCurveSpec<f64>, a, b| {
        EdgeCurve::certify(
            spec,
            a,
            b,
            |_| None,
            geom_core::test_support::fixture_lever(1.0),
            band(),
            NurbsLane::certified(),
        )
        .map(drop)
        .unwrap_err()
    };
    let show = |name: &str, e: &CertifyError| {
        eprintln!(
            "{name}: {} || {}",
            format!("{e:?}").chars().take(60).collect::<String>(),
            said(e)
        );
    };
    // An exactly empty span on a covered edge past the box.
    let e = certify(
        EdgeCurveSpec { param_end: 0.0, ..EdgeCurveSpec::line_between(far, Point3::new(2001.0, 0.0, 0.0)) },
        far,
        far,
    );
    show("covered, past the box, empty span", &e);
    assert!(matches!(e, CertifyError::OutsideSessionBox { .. }));
    // A reversed span on an uncovered edge (NaN direction).
    let e = certify(EdgeCurveSpec { param_end: -1.0, ..EdgeCurveSpec::line_between(o, o) }, o, o);
    show("uncovered (NaN line), reversed span", &e);
    assert!(matches!(e, CertifyError::StatedInterval { .. }));
    // A reversed span on an edge uncovered by a NaN END the caller handed.
    let e = certify(EdgeCurveSpec { param_end: -1.0, ..EdgeCurveSpec::line_between(o, x) }, o, nan);
    show("uncovered (NaN end), reversed span", &e);
    // An in-band span that is not zero, NaN line.
    let e = certify(EdgeCurveSpec { param_end: 5e-10, ..EdgeCurveSpec::line_between(o, o) }, o, o);
    show("uncovered (NaN line), span 5e-10", &e);
    assert!(matches!(e, CertifyError::SessionBoxUncovered { .. }));
    // A negative in-band span (reversed by less than the band).
    let e = certify(EdgeCurveSpec { param_end: -5e-10, ..EdgeCurveSpec::line_between(o, o) }, o, o);
    show("uncovered (NaN line), span -5e-10", &e);
    // A negative zero span.
    let e = certify(
        EdgeCurveSpec { param_start: 0.0, param_end: -0.0, ..EdgeCurveSpec::line_between(o, o) },
        o,
        o,
    );
    show("uncovered (NaN line), span -0.0", &e);
    // A NaN end on a good line, forward span: whose defect?
    let e = certify(EdgeCurveSpec::line_between(o, x), o, nan);
    show("NaN end, forward span, at Build", &e);
    eprintln!("   at rest: {}", e.render(crate::recourse::Reading::AtRest));
    // The caller's coincident points: line_between(p, p).
    let p = Point3::new(1.0, 2.0, 3.0);
    let e = certify(EdgeCurveSpec::line_between(p, p), p, p);
    show("line_between(p, p)", &e);
    assert!(matches!(e, CertifyError::StatedInterval { .. }));
    // Coincident up to one ulp: a covered edge of length 2e-16.
    let q = Point3::new(1.0 + f64::EPSILON, 2.0, 3.0);
    let e = certify(EdgeCurveSpec::line_between(p, q), p, q);
    show("line_between(p, p + ulp)", &e);
}
