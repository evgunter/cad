//! **A ring read against its face's outer loop, a box against its members**
//! ([`super::ring_nesting`]): a rectangular hole of a plate, one or two of
//! its corners about the plate's edge.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{RingNestingVerdict, RingOuterVerdict, ring_nesting, ring_outer_contact};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{
    FaceGeometry, drill_hole, identity_map, plane_every_face, prism_ops,
};
use crate::{Body, FaceKey};
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Decide, Point3, Tol};

type Off = (f64, f64);

fn plate<T: Decide + AtRestPolicy>(p: T, corners: [Off; 2]) -> (Body<T>, FaceKey) {
    let tol = Tol::witness();
    let pt = identity_map::<T>;
    let mut body = Body::<T>::new();
    let square = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0)];
    let ops = prism_ops(
        &mut body,
        &square,
        (0.0, 2.0),
        pt,
        FaceGeometry::Declined,
        tol,
    );
    let entry = ops.sides[0].he_plus;
    let host = body
        .get_loop(body.get_half_edge(entry).unwrap().parent_loop)
        .unwrap()
        .face;
    let [a, b] = corners.map(|(c, k)| T::from_f64(3.0) + T::from_f64(c) + T::from_f64(k) * p);
    let at = |x: T, y: f64, z: f64| Point3::new(x, T::from_f64(y), T::from_f64(z));
    let half = T::from_f64(0.5);
    let rim = |z| {
        [
            at(half, 0.5, z),
            at(a, 0.5, z),
            at(b, 1.5, z),
            at(half, 1.5, z),
        ]
    };
    drill_hole(&mut body, entry, ops.bottom.face, &rim(2.0), &rim(0.0), tol);
    plane_every_face(&mut body, tol);
    (body, host)
}

fn read<T: geom_brep::ScalarLanes + AtRestPolicy>(
    p: T,
    corners: [Off; 2],
    whole: bool,
) -> Option<String> {
    let (body, face) = plate(p, corners);
    let band = Band::linear(Tol::witness()).unwrap();
    let f = body.get_face(face).unwrap();
    let (outer, ring) = (f.outer, f.rings[0]);
    let unit = |x: f64, y: f64, z: f64| {
        geom_core::Vec3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
    };
    let plane = geom::Frame::new(
        Point3::new(T::zero(), T::zero(), T::from_f64(2.0)),
        unit(0.0, 0.0, 1.0),
        unit(1.0, 0.0, 0.0),
    );
    if whole {
        match ring_outer_contact(&body, outer, ring, band) {
            RingOuterVerdict::Disjoint => {}
            RingOuterVerdict::Escalated(_) => return None,
            _ => return Some("meets".into()),
        }
    }
    match ring_nesting(&body, outer, ring, plane, band) {
        RingNestingVerdict::FaceSide => Some("in".into()),
        RingNestingVerdict::OffFaceSide { .. } => Some("off".into()),
        RingNestingVerdict::OnLoop(_) => Some("on".into()),
        RingNestingVerdict::Undecided(_) => None,
    }
}

/// By the nesting reading alone, and behind the contact arms, which refuse a
/// ring that meets the loop where they have an arm for its edges.
#[test]
fn a_ring_read_against_the_outer_loop_is_read_so_at_every_member() {
    let eps = Tol::witness().eps();
    for whole in [false, true] {
        let mut draw = Draw(0x1050_8001);
        let mut tally = Tally::default();
        for _ in 0..200 {
            let mut corner = || {
                // An edge's end is certified over the box, so a box is no
                // wider than the band's zero.
                let c = draw.pick(&[
                    -1.0,
                    -1.0,
                    0.0,
                    -5.0 * eps,
                    5.0 * eps,
                    9.97 * eps,
                    -9.97 * eps,
                    1.0 * eps,
                    30.0 * eps,
                ]);
                (c, draw.pick(&[0.0, 1.0, -1.0]))
            };
            let corners = [corner(), corner()];
            let half = draw.pick(&[0.01, 0.04]) * eps;
            trial(
                &mut tally,
                (half, Tol::witness()),
                |p| read(p, corners, whole),
                |p| read(p, corners, whole),
                || format!("{corners:?} ±{half:e}"),
            );
        }
        eprintln!("ring, contact arms {whole}: {tally:?}");
        assert!(tally.answered > 30, "{tally:?}");
        // The verdicts are the readings' own, which no question asks yet.
        assert_eq!((tally.wrong, tally.refused), (0, 0), "{:?}", tally.shown);
    }
}
