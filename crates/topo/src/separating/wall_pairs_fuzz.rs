//! **Two drawn cylinder walls, one lying across the other**, read along the
//! direction found from their supports ([`super::parted_between`]) and by the
//! whole reading of a face pair. Their radii run from 50 mm to 2 m, they cross at
//! any angle down to none, and the pair is turned as a whole.

#![allow(clippy::unwrap_used)]

test_utils::gated_to![
    "crates/topo/src/separating.rs",
    "crates/topo/src/nearest_points.rs",
    "crates/topo/src/census/face_pair.rs",
    "crates/geom/src/cover.rs",
    "crates/geom/src/curves/boxes.rs",
];

use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use test_utils::fuzz::{Rng, pinned, replay, scaled, start};

use super::tests::found_apart;
use crate::body::Body;
use crate::census::faces_stand_apart;
use crate::entity::FaceKey;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A wall along `axis` whose ruling nearest the other is at height `at`, and
/// which lies over it (`up` one) or under it (less one).
fn wall(r: &mut Rng, axis: Vec3<f64>, up: f64, at: f64) -> (Body<f64>, FaceKey) {
    let radius = r.log_uniform(0.05, 2.0);
    let (before, past) = (r.range(0.05, 1.5), r.range(0.05, 1.5));
    let frame = CylFrame {
        origin: Point3::origin() - axis * before + Vec3::unit_z() * (at + radius * up),
        axis,
        radius,
        u_ref: Vec3::unit_z() * -up,
    };
    let turn = (-r.range(0.1, 1.4), r.range(0.1, 1.4));
    let mut body = Body::new();
    let face = cyl_wall_sheet(&mut body, frame, turn, (0.0, before + past), Tol::witness());
    (body, face)
}

/// Two walls `gap` apart where they pass, crossed at `cross`, and turned.
fn pair(r: &mut Rng, gap: f64, cross: f64) -> [(Body<f64>, FaceKey); 2] {
    let (sin, cos) = cross.sin_cos();
    let under = wall(r, Vec3::unit_x(), -1.0, 0.0);
    let over = wall(r, Vec3::new(cos, sin, 0.0), 1.0, gap);
    let about = Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(0.2, 1.0));
    let by = RigidMotion::rotation(UnitVec3::along(about), r.range(0.0, 6.0)).unwrap();
    [under, over].map(|(body, face)| {
        let body = crate::transform::transform_rigid(&body, &by).unwrap();
        (body, face)
    })
}

/// The angles the walls are crossed at.
const CROSSED: [f64; 6] = [1.5, 0.3, 1e-2, 1e-4, 1e-6, 0.0];

/// What the direction found and the whole reading answer, and the same of the
/// other order.
fn answers([x, y]: &[(Body<f64>, FaceKey); 2]) -> [[bool; 2]; 2] {
    [[x, y], [y, x]].map(|[a, b]| {
        let found = found_apart(&[a.clone(), b.clone()]);
        let whole = faces_stand_apart((&a.0, a.1), (&b.0, b.1), &[], band());
        [found, whole].map(|read| read == Some(true))
    })
}

/// **No two walls that touch, overlap by the band's zero or stand in the band are
/// parted, and which is first never turns an answer.** Red where the iteration's
/// own gap stands for the one decided.
#[test]
fn walls_that_touch_are_never_parted() {
    let mut r = start("walls_that_touch_are_never_parted");
    let zero = band().zero();
    for _ in 0..scaled(40) {
        for cross in CROSSED {
            for gap in [0.0, -zero, zero, 5.0 * zero] {
                let read = answers(&pair(&mut r, gap, cross));
                let what = format!("crossed at {cross:e}, {gap:e} apart; {}", replay());
                assert_eq!(read, [[false; 2]; 2], "{what}");
            }
        }
    }
}

/// **Walls a micrometre past the pads and the band are parted**, at every angle:
/// what the count of steps is held to. The draws are fixed, since a walk of any
/// fixed length loses some pair, and this asks of these. Red at twelve steps, and
/// where the walk stops at a step that reads no nearer.
#[test]
fn walls_that_nearly_touch_are_parted() {
    let mut r = pinned("walls_that_nearly_touch_are_parted", 21);
    let gap = 1e-6 + 2.0 * crate::boxes::sweep_pad(band()) + 2.0 * band().escalate();
    for cross in CROSSED {
        for k in 0..40 {
            let read = answers(&pair(&mut r, gap, cross));
            assert_eq!(read, [[true; 2]; 2], "draw {k}, crossed at {cross:e}");
        }
    }
}
