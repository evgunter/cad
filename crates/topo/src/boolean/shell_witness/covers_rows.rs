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
use crate::euler::FaceSurface;
use crate::test_support_fixtures::{FaceGeometry, brick, prism_ops};
use geom::NurbsSurface;
use geom_brep::CarrierRelation;
use geom_core::spline::{KnotVector, Knots};
use geom_core::{Band, Point3, RigidMotion, Tol, Vec3};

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

/// Red where a pair in band is answered, or where one that only touches is
/// counted.
#[test]
fn a_pair_covers_by_the_area_it_shares() {
    let band = Band::linear(tol()).unwrap();
    let unit = (0.0, 1.0);
    let block = brick::<f64>(unit, unit, unit, tol());
    let in_band = 0.5 * (band.zero() + band.escalate());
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
            (1.0 - in_band, 0.0, None),
            (1.0 - in_band, 0.5, None),
        ] {
            assert_eq!(
                read(x, y, opposed),
                want,
                "at ({x}, {y}), opposed {opposed}"
            );
        }
    }
}

/// **Two discs apart by part of ε share their area**, though their rims say
/// nothing at a corner, where each turns by the move over the radius and is read
/// over the diameter. Red where the rims alone are asked.
#[test]
fn a_disc_covers_its_copy_moved_by_part_of_the_band() {
    let band = Band::linear(tol()).unwrap();
    let (cone, _) = crate::test_support_fixtures::cone_cap(0.5, 1.0, tol());
    let top = |body: &Body<f64>| {
        let flat = |f: &FaceKey| crate::face_normal::face_plane(body, *f).is_some();
        body.faces().map(|(f, _)| f).find(flat).unwrap()
    };
    let same = CarrierUse::fixture(CarrierRelation::SameOriented);
    for share in [0.0, 0.3, 0.5, 0.9] {
        for way in [Vec3::unit_x(), Vec3::unit_y()] {
            let by = RigidMotion::translation(way * (share * band.zero())).unwrap();
            let moved = crate::transform_rigid(&cone, &by).unwrap();
            let read = covers((&cone, top(&cone)), (&moved, top(&moved)), same, band);
            assert!(matches!(read, Ok(true)), "{share} ε along {way:?}");
        }
    }
}

/// *Not yet*: **two walls stored as splines side by side in one plane** meet
/// along a line, and count as covering, since the reader reads no spline face
/// (`work/boxfinish/a-pair-of-spline-faces-that-only-touch-is-taken-for-one-that-covers.md`).
#[test]
fn a_pair_of_spline_faces_counts_unread() {
    let band = Band::linear(tol()).unwrap();
    let topped = |x: f64| {
        // Its edges are chords, on neither face's record, so its top moves.
        let mut body = Body::new();
        let corners = [(x, 0.0), (x + 1.0, 0.0), (x + 1.0, 1.0), (x, 1.0)];
        let at = |x, y, z| Point3::new(x, y, z);
        let faces = FaceGeometry::Certified;
        prism_ops(&mut body, &corners, (0.0, 1.0), at, faces, tol());
        let top = facing(&body, [0.0, 0.0, 1.0]);
        let flat = || Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap());
        let net = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)];
        let net = net.map(|(u, v)| Point3::new(x + u, v, 1.0)).to_vec();
        let sheet = NurbsSurface::new(flat(), flat(), net, vec![1.0; 4]).unwrap();
        let key = body.add_surface(geom::Surface::Nurbs(std::sync::Arc::new(sheet)));
        let sense = geom_brep::FaceSense::ALONG;
        body.set_face_surface(top, FaceSurface::Shared { key, sense })
            .unwrap();
        (body, top)
    };
    let ((a, f), (b, g)) = (topped(0.0), topped(1.0));
    let same = CarrierUse::fixture(CarrierRelation::SameOriented);
    assert!(matches!(covers((&a, f), (&b, g), same, band), Ok(true)));
}
