//! r1 probe: a `Pcurve::Fitted` made outside the fitted lane's door, from a
//! mapped fit's net, through the public net entry.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::float_cmp)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, Surface};
use geom_brep::Pcurve;
use geom_core::solved::{NetLift, admit_net, net_certificate_roster::Listed};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3};

fn kv(knots: Vec<f64>, degree: usize) -> KnotVector {
    KnotVector::clamped(knots, degree).unwrap()
}

/// The lane's own fit, as `pcurve_mirror_v`'s `fit()` makes it.
fn fit() -> (Pcurve<f64>, Curve3<f64>, Surface<f64>) {
    let net = NurbsCurve2::new(
        kv(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2),
        vec![Point2::new(0.10, 0.20), Point2::new(0.40, -0.70), Point2::new(0.70, 1.00)],
        vec![1.0, 1.0, 1.0],
    )
    .unwrap();
    let flat = Surface::Nurbs(Arc::new(
        geom::NurbsSurface::new(
            kv(vec![0.0, 0.0, 2.0, 2.0], 1),
            kv(vec![-2.0, -2.0, 2.0, 2.0], 1),
            vec![
                Point3::new(0.0, -2.0, 0.0),
                Point3::new(0.0, 2.0, 0.0),
                Point3::new(2.0, -2.0, 0.0),
                Point3::new(2.0, 2.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap(),
    ));
    let carrier = Curve3::Nurbs(Arc::new(
        geom::NurbsCurve3::new(
            net.knot_values().clone(),
            net.control().iter().map(|q| Point3::new(q.x, q.y, 0.0)).collect(),
            net.weights().to_vec(),
        )
        .unwrap(),
    ));
    let row = geom_brep::PcurveCache::certify_general(
        net,
        0.0,
        1.0,
        &carrier,
        &flat,
        Band::new(1e-9, 1e-8).unwrap(),
        geom_brep::FittedLane::<f64>::certified(),
    )
    .expect("admitted");
    (row.pcurve().clone(), carrier, flat)
}

/// A certificate result of this test crate's own: the roster is no seal.
struct Nothing;
impl Listed for Nothing {}

#[test]
fn r1_a_mapped_fit_is_held_as_a_fit_through_the_public_net_entry() {
    let (fit, carrier, flat) = fit();
    assert!(matches!(fit, Pcurve::Fitted(_)));
    let moved: NurbsCurve2<f64> = fit
        .net()
        .unwrap()
        .map_points(|q| Point2::new(q.x + 1.0, q.y));
    let held = admit_net::<f64, _, _, _, ()>(
        &moved,
        |n: &NurbsCurve2<f64>, _: &NetLift<'_, f64>| Ok(Arc::new(n.clone())),
        |_| Ok(Nothing),
    )
    .unwrap()
    .into_parts()
    .0;
    let mapped = Pcurve::<f64>::Fitted(held);
    assert!(matches!(mapped, Pcurve::Fitted(_)), "a second maker: {mapped:?}");
    assert_eq!(mapped.eval(0.5).x, fit.eval(0.5).x + 1.0, "the fit, mapped");
    // And a row of it, never through `certify_general`: the stated door
    // takes any `Fitted` it is handed. The mapped net is off its carrier,
    // so this one refuses; the unmapped one re-enters as a row.
    let again = admit_net::<f64, _, _, _, ()>(
        &**fit.net().unwrap(),
        |n: &NurbsCurve2<f64>, _: &NetLift<'_, f64>| Ok(Arc::new(n.clone())),
        |_| Ok(Nothing),
    )
    .unwrap()
    .into_parts()
    .0;
    let row = geom_brep::PcurveCache::certify_stated_image(
        &Pcurve::Fitted(again),
        (0.0, 1.0),
        &carrier,
        &flat,
        Band::new(1e-9, 1e-8).unwrap(),
        Some(geom_brep::FittedLane::<f64>::certified()),
    );
    assert!(
        row.as_ref().is_ok_and(|r| matches!(r.pcurve(), Pcurve::Fitted(_))),
        "a Fitted row whose net never met the lane's fit-and-admit door: {row:?}"
    );
}
