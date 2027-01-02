//! A review's probe of PR 11943, claim 5: a planar face's boundary with a spline side that
//! turns back (`loop_crossing` cuts it into parts), its corners exact and its inner poles a box.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom::{Curve3, Surface};
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Interval, Point2, Point3, Real, Tol};
use topo::construction::{Construct as _, MefSite, MevSite};
use topo::{AtRestPolicy, Body, ValidationError};

type Q<T> = (T, T);

fn body<T: AtRestPolicy>(corners: &[Q<T>], net: &[Q<T>], imaged: bool) -> Result<Body<T>, String> {
    let tol = Tol::witness();
    let zero = T::from_f64(0.0);
    let p = |q: Q<T>| Point3::new(q.0, q.1, zero);
    let mut body = Body::<T>::new();
    let seed = body.mvfs(p(corners[0]), geom_brep::FaceSense::ALONG).unwrap();
    let r#loop = seed.r#loop;
    let first = body.mev_line(MevSite::Lone { r#loop }, p(corners[1]), tol).unwrap();
    let mut prev = first;
    for &c in &corners[2..] {
        let (he1, he2) = (prev.he_minus, prev.he_minus);
        prev = body.mev_line(MevSite::Fan { he1, he2 }, p(c), tol).unwrap();
    }
    body.mef_chord(MefSite::Chords { he1: prev.he_minus, he2: first.he_plus }, tol).unwrap();
    topo::test_support::plane_every_face(&mut body, tol);
    let edge = first.edge;
    let he = body.get_edge(edge).unwrap().he_plus;
    let lp = body.get_half_edge(he).unwrap().parent_loop;
    let face = body.get_loop(lp).unwrap().face;
    let chart = body.get_face(face).unwrap().surface;
    let Ok(&Surface::Plane { frame }) = body.get_surface(chart) else { panic!("a planar face") };
    let knots = Knots::from(KnotVector::bezier(net.len() - 1, (0.0, 1.0)).unwrap()).fixture_at(T::from_f64);
    let curve = geom::NurbsCurve3::new(knots, net.iter().map(|&q| p(q)).collect(), vec![T::from_f64(1.0); net.len()]).unwrap();
    let image = geom::NurbsCurve2::new(
        curve.knot_values().clone(),
        curve.control().iter().map(|&q| { let (u, v) = frame.in_plane(q); Point2::new(u, v) }).collect(),
        curve.held_weights().to_vec(),
    ).unwrap();
    let (param_start, param_end) = curve.knot_values().domain();
    let spec = geom_brep::EdgeCurveSpec {
        description: if imaged { geom_brep::EdgeDescriptionSpec::Chart {
            surface: chart,
            image: Some(Box::new(geom_brep::Pcurve::General(std::sync::Arc::new(image)))),
            wrap: false,
            declared: None,
        } } else { geom_brep::EdgeDescriptionSpec::chart(chart) },
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(std::sync::Arc::new(curve))),
        param_start,
        param_end,
    };
    body.set_edge_curve(edge, spec, tol).map_err(|e| format!("{e:?}"))?;
    Ok(body)
}

// bounds: a review's probe
fn words<T: AtRestPolicy + geom_core::Bounds>(corners: &[Q<T>], net: &[Q<T>], imaged: bool) -> String {
    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(corners, net, imaged)));
    let body = match made { Ok(Ok(b)) => b, Ok(Err(e)) => return format!("gate {e}"), Err(_) => return "gate at the outline".into() };
    match topo::validate_geometric_structural(&body, Tol::witness()) {
        Ok(()) => "passes".into(),
        Err(all) => {
            let mine: Vec<String> = all.iter().filter(|e| matches!(e, ValidationError::LoopSelfMeetingUndecided { .. } | ValidationError::LoopCrossesItself { .. })).map(|e| format!("{e:?}")).collect();
            format!("{} words of the loop arm {mine:?}, others {:?}", mine.len(), all.iter().filter(|e| !matches!(e, ValidationError::LoopSelfMeetingUndecided { .. } | ValidationError::LoopCrossesItself { .. })).map(|e| format!("{e:?}").chars().take(60).collect::<String>()).collect::<Vec<_>>())
        }
    }
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
const BULB: [(f64, f64); 4] = [(0.0, 0.0), (-3.0, -3.0), (7.0, -3.0), (4.0, 0.0)];

#[test]
fn w3_a_bulbs_parts_over_a_box() {
    let e = Interval::from_f64;
    for imaged in [true, false] {
        for w in [0.0, 1e-11, 1e-10, 5e-10, 1e-9, 2e-9, 5e-9, 1e-8, 1e-6, 1e-3] {
            let deep = Interval::from_bounds(-3.0 - w, -3.0 + w);
            let net = [(e(0.0), e(0.0)), (e(-3.0), deep), (e(7.0), deep), (e(4.0), e(0.0))];
            println!("BULB imaged {imaged} deep {w:e}: {}", words(&SQUARE.map(|(x, y)| (e(x), e(y))), &net, imaged));
            let at = Interval::from_bounds(-w, w);
            let moved = |(x, y): (f64, f64)| (e(x) + at, e(y) + at);
            println!("BULB imaged {imaged} place {w:e}: {}", words(&SQUARE.map(moved), &BULB.map(moved), imaged));
        }
    }
    // Large coordinates: enclosures as wide as their rounding.
    for far in [1e2, 1e3, 1e4, 1e5, 1e6, 1e7] {
        let far_off = |(x, y): (f64, f64)| (e(x) + e(far) / e(3.0), e(y) - e(far) / e(7.0));
        println!("BULB far {far:e}: {}", words(&SQUARE.map(far_off), &BULB.map(far_off), true));
    }
}
