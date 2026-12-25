//! **A box that settles a piece in a face leaves every member's answer
//! and record** ([`super::piece_held`]):
//! the piece leaves a corner of an L's top along a direction and to a
//! length that move with one parameter, read at the corner and then at its
//! midpoint as `settle_in_face` does.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::boolean::overlap::ladder_question_rows::{Draw, Tally, trial};
use crate::test_support_fixtures::prism_z;
use crate::{Body, FaceKey, VertexKey};
use geom_core::{Band, Interval, Point3, Tol, Vec3};

const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (0.0, 2.0),
];

fn read<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
    p: T,
    (body, top, corner): (&Body<T>, FaceKey, VertexKey),
    ((x, y), (dx, kx), (dy, ky)): ((f64, f64), (f64, f64), (f64, f64)),
) -> Option<bool> {
    let band = Band::linear(Tol::witness()).unwrap();
    let lit = T::from_f64;
    let at = Point3::new(lit(x), lit(y), T::zero());
    let to = at + Vec3::new(lit(dx) + lit(kx) * p, lit(dy) + lit(ky) * p, T::zero());
    let mid = at.mid(to);
    let normal = Vec3::new(T::zero(), T::zero(), T::one());
    let corners =
        || super::held_at_corners(body, top, [(Some(corner), at, to), (None, to, at)], band);
    super::piece_held(
        || {
            if super::beside_its_end(mid, at, band) {
                corners()
            } else {
                Ok(None)
            }
        },
        || {
            crate::contain::contfp_decided(body, top, normal, mid, band)
                .map(|at| matches!(at.0, crate::contain::FaceContainment::In))
                .map_err(|e| super::esc(e, crate::boolean::Operand::B, top))
        },
        corners,
    )
    .ok()
}

#[test]
fn piece_held_records_what_every_member_records() {
    let eps = Tol::witness().eps();
    let f: Body<f64> = prism_z(&L, -1.0, 0.0, Tol::witness()).body;
    let i: Body<Interval> = prism_z(&L, -1.0, 0.0, Tol::witness()).body;
    let top = f
        .faces()
        .map(|(k, _)| k)
        .find(|&k| crate::face_normal::face_plane(&f, k).unwrap().normal.z > 0.5)
        .unwrap();
    let corners: Vec<_> = [(0.0, 0.0), (1.0, 1.0), (2.0, 1.0)]
        .into_iter()
        .map(|(x, y)| {
            let at = Point3::new(x, y, 0.0);
            let v = f
                .vertices()
                .map(|(k, _)| k)
                .find(|&k| {
                    (*f.get_point(f.get_vertex(k).unwrap().point).unwrap() - at).norm() < 1e-15
                })
                .unwrap();
            ((x, y), v)
        })
        .collect();
    let mut draw = Draw(0x1050_1004);
    let mut tally = Tally::default();
    for _ in 0..6_000 {
        let (at, corner) = draw.pick(&corners);
        let mut leg = || {
            let c =
                draw.pick(&[0.0, 0.4, 5.0, 12.0, 18.0, 40.0, 1e4]) * eps * draw.pick(&[1.0, -1.0]);
            (c, draw.pick(&[0.0, 0.0, 1.0, -1.0]))
        };
        let (dx, dy) = (leg(), leg());
        let half = draw.pick(&[0.5, 3.0, 10.0, 50.0]) * eps;
        let pose = (at, dx, dy);
        trial(
            &mut tally,
            half,
            |p| read(p, (&i, top, corner), pose),
            |p| read(p, (&f, top, corner), pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("piece_held: {tally:?}");
    assert!(tally.answered > 300, "{tally:?}");
    assert_eq!(
        (tally.wrong, tally.refused, tally.parted),
        (0, 0, 0),
        "{:?}",
        tally.shown
    );
}
