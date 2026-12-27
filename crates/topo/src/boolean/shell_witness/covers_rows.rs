//! **Which settled pairs cover** ([`super::covers`]): two faces of one plane
//! that share area do, and two that meet along a line, at a corner or nowhere
//! do not, whichever way the two face. One that shares less than the band can
//! tell is left open.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/boolean/overlap.rs",
];

use super::{CarrierUse, Uncovered, covers};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support_fixtures::brick;
use geom_brep::CarrierRelation;
use geom_core::{Band, Tol};

fn tol() -> Tol {
    Tol::witness()
}

/// The face of `body` whose outward normal is `out`.
fn facing(body: &Body<f64>, out: [f64; 3]) -> FaceKey {
    let points = |f: &FaceKey| {
        crate::face_normal::face_plane(body, *f)
            .is_some_and(|p| [p.normal.x, p.normal.y, p.normal.z] == out)
    };
    body.faces().map(|(f, _)| f).find(points).unwrap()
}

#[test]
fn a_pair_covers_by_the_area_it_shares() {
    let band = Band::linear(tol()).unwrap();
    let unit = (0.0, 1.0);
    let block = brick::<f64>(unit, unit, unit, tol());
    let eps = tol().eps();
    // The other block's near corner, over the first's far one at (1, 1).
    let read = |x: f64, y: f64, opposed: bool| {
        let (z, relation) = if opposed {
            ((1.0, 2.0), CarrierRelation::SameOpposite)
        } else {
            (unit, CarrierRelation::SameOriented)
        };
        let other = brick::<f64>((x, x + 1.0), (y, y + 1.0), z, tol());
        let top = facing(&block, [0.0, 0.0, 1.0]);
        let its = facing(&other, [0.0, 0.0, if opposed { -1.0 } else { 1.0 }]);
        match covers(
            (&block, top),
            (&other, its),
            CarrierUse::fixture(relation),
            band,
        ) {
            Ok(covered) => Some(covered),
            Err(Uncovered::Open(_)) => None,
            Err(Uncovered::Contradicts(what)) => panic!("{x} {y}: {what}"),
        }
    };
    for opposed in [false, true] {
        for (x, y, want) in [
            (0.0, 0.0, Some(true)),
            (0.5, 0.25, Some(true)),
            (1.0, 0.0, Some(false)),
            (1.0, 0.5, Some(false)),
            (1.0, 1.0, Some(false)),
            (2.0, 0.0, Some(false)),
            (1.0 - 3.0 * eps, 0.0, None),
            (1.0 - 3.0 * eps, 0.5, None),
        ] {
            assert_eq!(
                read(x, y, opposed),
                want,
                "at ({x}, {y}), opposed {opposed}"
            );
        }
    }
}
