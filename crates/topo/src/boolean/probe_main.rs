//! Scratch probe (not for any PR): the U against a prism wall whose two
//! faces share one record, through main's pipeline.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::AtRestBody;
use crate::body::Body;
use crate::test_support::finished;
use crate::test_support_fixtures::{brick, prism_z};
use geom_core::Tol;

fn tol() -> Tol {
    Tol::witness()
}

#[test]
#[ignore = "scratch probe"]
fn probe_u_against_a_two_face_wall() {
    let mut prism = prism_z::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
        0.0,
        1.0,
        tol(),
    );
    let [w1, w2] = [prism.side_faces[0], prism.side_faces[1]];
    let (key, sense) = prism.body.get_face(w1).map(|w| (w.surface, w.sense)).unwrap();
    prism
        .body
        .set_face_surface_unvouched_for_tests(w2, crate::euler::FaceSurface::Shared { key, sense })
        .unwrap();
    let wall: Body<f64> = prism.body;
    let post = |x: (f64, f64)| finished("post", brick::<f64>(x, (-2.0, 0.0), (0.0, 1.0), tol()), tol());
    let base = finished("base", brick::<f64>((0.0, 2.0), (-3.0, -1.5), (0.0, 1.0), tol()), tol());
    let union = |p: &AtRestBody<f64>, q: &AtRestBody<f64>| match super::union(p, q, tol()) {
        Ok(super::BooleanResult::Body(bb)) => bb.body,
        other => panic!("the U unites: {:?}", other.map(|_| ())),
    };
    let u = union(&union(&post((0.0, 0.9)), &base), &post((1.1, 2.0)));
    let out = super::ops::boolean_pipeline(
        super::BooleanOp::Union,
        &u,
        &wall,
        &super::Glue::none(),
        super::SweepStrategy::Realized,
        super::ops::Pass::First,
        tol(),
    );
    match out {
        Ok(super::BooleanResult::Body(bb)) => {
            let fronts: Vec<_> = bb
                .body
                .faces()
                .filter_map(|(f, face)| match bb.body.face_surface(f) {
                    Ok(geom::Surface::Plane { frame, .. }) if frame.axis().y.abs() > 0.99 && frame.origin().y.abs() < 1e-9 => {
                        Some((f, face.surface))
                    }
                    _ => None,
                })
                .collect();
            println!(
                "PROBE u-wall | BUILT f={} tier3 {:?} faces at y=0: {fronts:?}",
                bb.body.faces().count(),
                crate::validate_geometric(&bb.body, tol()).map(|_| ())
            );
        }
        Ok(_) => println!("PROBE u-wall | EMPTY"),
        Err(e) => println!("PROBE u-wall | ERR {e:?}"),
    }
}
