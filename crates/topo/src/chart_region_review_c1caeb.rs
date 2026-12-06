//! Review probe (PR 8362 delta, `embed/joint-lift-review-c1caeb-delta`):
//! prints the minted chart polygons of four curved faces' bodies, to be
//! diffed between `JL_MUT=` (the head) and `JL_MUT=a7` (main's
//! `pcurve_entry`, the harmonic arm reverted).
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::pcurves::pole_slit_tests::{cylinder_patch_below, slit_cap_below};
use geom_core::{Band, Tol};

#[test]
fn review_c1caeb_polygons_of_four_curved_bodies() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut bodies = Vec::new();
    for p in [0.0, 6.0] {
        bodies.push((format!("cylinder patch {p}"), cylinder_patch_below(p).unwrap()));
    }
    for p in [0.0, 3.0] {
        bodies.push((format!("slit cap {p}"), slit_cap_below(p).unwrap().0));
    }
    for (what, body) in &bodies {
        for (f, _) in body.faces() {
            let s = body.proven_face(f).surface().unwrap().clone();
            match super::extract_face_uv(body, f, &s, super::ChartRead::Minted, band) {
                Ok(uv) => {
                    for p in uv.outer.iter().chain(uv.rings.iter().flatten()) {
                        println!("POLY {what} {f:?} {:016x} {:016x}", p.x.to_bits(), p.y.to_bits());
                    }
                }
                Err(e) => println!("POLY {what} {f:?} refused {e:?}"),
            }
        }
    }
}
