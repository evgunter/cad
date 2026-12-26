//! **`topo::least_draft`**: whether faces lean from a pull by at least an
//! angle at every point (`docs/DRAFT-DESIGN.md` DR6).
//!
//! Each part's answer is written down by hand from its shape: how far
//! sideways each face falls behind the asked angle, and how tall the part of
//! it that does is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::test_support::RawEnds as _;
use geom_core::{Angle, Band, Interval, Point2, Tol, UnitVec3, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::test_support::{ball_poled_y, corners, extruded, sketch_at};
use topo::{Body, DraftUndecided, FaceKey, LeastDraft, ShortFace, least_draft};

trait Lane: topo::props::CertifiedPolicy + geom_core::CertifiedBounds {}
impl Lane for f64 {}
impl Lane for Interval {}

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn mid<T: Lane>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// `outline` in the plane of `x` and `y`, `deep` along `z`.
fn prism<T: Lane>(outline: &[(f64, f64)], deep: f64) -> Body<T> {
    let loops = vec![bulge_loop(corners(outline))];
    extruded(sketch_at(T::zero()), loops, T::from_f64(deep), tol())
}

/// A loop turned once about `y`.
fn turned<T: Lane>(loop_: ProfileLoop<T>) -> Body<T> {
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![loop_])
        .validate(tol())
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    };
    let made = sweep::revolve(&profile, axis, sweep::Revolution::Full, tol()).unwrap();
    topo::LeafBody::into_body(made.body)
}

fn lathed<T: Lane>(outline: &[(f64, f64)]) -> Body<T> {
    turned(bulge_loop(corners(outline)))
}

fn torus<T: Lane>() -> Body<T> {
    let at = Point2::new(T::from_f64(1.5), T::zero());
    turned(profile::circle(at, T::from_f64(0.5), tol()).unwrap().into())
}

fn along<T: Lane>([x, y, z]: [f64; 3]) -> UnitVec3<T> {
    UnitVec3::squared(Vec3::new(x, y, z).map(T::from_f64))
}

/// Asks along `p` and against it, which must agree, and gives the first.
fn both_ways<T: Lane>(body: &Body<T>, faces: &[FaceKey], p: [f64; 3], asked: f64) -> LeastDraft<T> {
    let ask = |pull| {
        let asked = Angle::radians(T::from_f64(asked));
        least_draft(body, faces, pull, asked, band()).expect("an angle to ask")
    };
    let [up, down] = [ask(along(p)), ask(-along::<T>(p))];
    match (&up, &down) {
        (LeastDraft::Held, LeastDraft::Held) => {}
        (LeastDraft::NotDecided { face: a, .. }, LeastDraft::NotDecided { face: b, .. }) => {
            assert_eq!(a, b);
        }
        (LeastDraft::Short(a), LeastDraft::Short(b)) => {
            assert_eq!(a.face, b.face);
            assert!((mid(a.sine) - mid(b.sine)).abs() < 1e-6, "{a:?} {b:?}");
        }
        _ => panic!("the pull turned about answers otherwise: {up:?} and {down:?}"),
    }
    up
}

fn all<T: Lane>(body: &Body<T>) -> Vec<FaceKey> {
    body.face_views().map(|face| face.key()).collect()
}

#[track_caller]
fn held<T: Lane>(name: &str, body: &Body<T>, p: [f64; 3], asked: f64) {
    let said = both_ways(body, &all(body), p, asked);
    assert!(matches!(said, LeastDraft::Held), "{name}: {said:?}");
}

/// The face that falls behind, held to how far and how tall by hand:
/// `short` and `tall` are inside their bounds, and the bounds from below are
/// no less than `share` of them.
#[track_caller]
fn short<T: Lane>(
    name: &str,
    body: &Body<T>,
    p: [f64; 3],
    asked: f64,
    (short, tall, least): (f64, f64, f64),
    share: f64,
) -> ShortFace<T> {
    let said = both_ways(body, &all(body), p, asked);
    let LeastDraft::Short(found) = said else {
        panic!("{name}: {said:?}");
    };
    for (what, bounds, is) in [("short", found.short, short), ("tall", found.tall, tall)] {
        let (below, above) = (mid(bounds.below), mid(bounds.above));
        let round = 1e-9 * (1.0 + is);
        assert!(
            below <= is + round && is <= above + round && below >= share * is - round,
            "{name}, {what}: {is} in {below} to {above}"
        );
    }
    assert!(mid(found.least) <= least + 1e-9, "{name}: {found:?}");
    let sine = mid(found.sine);
    assert!(
        sine >= least - 1e-9 && sine < asked.sin(),
        "{name}: {found:?}"
    );
    found
}

const Y: [f64; 3] = [0.0, 1.0, 0.0];

fn planes<T: Lane>() {
    let asked = 3.0 * PI / 180.0;
    let cube = prism::<T>(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)], 1.0);
    let found = short(
        "a box",
        &cube,
        Y,
        asked,
        (2.0 * asked.tan(), 2.0, 0.0),
        0.99,
    );
    assert!(mid(found.sine) < 1e-12);
    held("a box, asked for none", &cube, Y, 0.0);

    // Two walls at four degrees, and two upright ends.
    let steep = 4.0 * PI / 180.0;
    let by = 2.0 * steep.tan();
    let wedge = prism::<T>(
        &[(-1.0, -1.0), (1.0, -1.0), (1.0 - by, 1.0), (-1.0 + by, 1.0)],
        1.0,
    );
    let leaning: Vec<FaceKey> = wedge
        .face_views()
        .filter(|face| {
            let plane = topo::face_normal::face_plane(&wedge, face.key()).unwrap();
            mid(plane.normal.z).abs() < 0.5
        })
        .map(|face| face.key())
        .collect();
    assert_eq!(leaning.len(), 4);
    for (at, holds) in [(0.5, true), (1.0, true), (1.001, false)] {
        let said = both_ways(&wedge, &leaning, Y, steep * at);
        assert_eq!(
            matches!(said, LeastDraft::Held),
            holds,
            "walls at 4 degrees, asked {at} of it: {said:?}"
        );
        assert_eq!(matches!(said, LeastDraft::Short(_)), !holds, "{said:?}");
    }
    // Whichever is asked first, the upright end is the shorter.
    let ends: Vec<FaceKey> = all(&wedge)
        .into_iter()
        .filter(|face| !leaning.contains(face))
        .collect();
    let slanted = leaning.iter().copied().find(|&face| {
        matches!(
            both_ways(&wedge, &[face], Y, 1.5 * steep),
            LeastDraft::Short(_)
        )
    });
    let slanted = slanted.expect("a wall at 4 degrees is short of 6");
    for pair in [[ends[0], slanted], [slanted, ends[0]]] {
        let said = both_ways(&wedge, &pair, Y, 1.5 * steep);
        assert!(
            matches!(said, LeastDraft::Short(found) if found.face == ends[0]),
            "{said:?}"
        );
    }
    let none = both_ways(&wedge, &[], Y, steep);
    assert!(matches!(none, LeastDraft::Held));

    // Behind by a third of ε, and by three of it, over its two metres.
    for (behind, holds) in [(0.3, true), (3.0, false)] {
        let asked = (steep.tan() + behind * band().zero() / 2.0).atan();
        let said = both_ways(&wedge, &leaning, Y, asked);
        assert_eq!(
            matches!(said, LeastDraft::Held),
            holds,
            "{behind}: {said:?}"
        );
        assert_eq!(
            matches!(
                said,
                LeastDraft::NotDecided {
                    why: DraftUndecided::Unsettled(_),
                    ..
                }
            ),
            !holds,
            "{behind}: {said:?}"
        );
    }
}

fn round<T: Lane>() {
    let asked: f64 = 5.0 * PI / 180.0;
    let at = Vec3::new(T::zero(), T::zero(), T::zero());
    let ball = ball_poled_y(T::one(), at, tol());
    let behind = 2.0 * (1.0 - asked.cos()) / asked.cos();
    let tall = 2.0 * asked.sin();
    for p in [Y, [1.0, 0.0, 0.0], [1.0, 2.0, 3.0]] {
        let found = short("a ball", &ball, p, asked, (behind, tall, 0.0), 0.3);
        assert!(mid(found.sine) < 1e-6, "upright at its equator: {found:?}");
        assert!(mid(found.tall.above) <= tall + 1e-9, "{found:?}");
    }

    // Its wall at a slope of a half, all the way up.
    let lean = 0.5_f64.atan();
    let cone = lathed::<T>(&[(0.0, -1.0), (1.0, -1.0), (0.0, 1.0)]);
    held("a cone at its own angle", &cone, Y, lean);
    held("a cone under its own angle", &cone, Y, 0.9 * lean);
    let more: f64 = 1.1 * lean;
    short(
        "a cone past its own angle",
        &cone,
        Y,
        more,
        (2.0 * (more.tan() - 0.5), 2.0, lean.sin()),
        0.4,
    );

    let rod = lathed::<T>(&[(0.0, -1.0), (0.5, -1.0), (0.5, 1.0), (0.0, 1.0)]);
    short("a rod", &rod, Y, asked, (2.0 * asked.tan(), 2.0, 0.0), 0.9);
    // Lying across, its ends are upright and a metre tall, and its wall turns
    // over at both sides.
    short(
        "a rod across",
        &rod,
        [1.0, 0.0, 0.0],
        asked,
        (asked.tan(), 1.0, 0.0),
        0.9,
    );
    let wall: Vec<FaceKey> = rod
        .face_views()
        .filter(|face| face.surface().unwrap().kind() == geom::SurfaceKind::Cylinder)
        .map(|face| face.key())
        .collect();
    let said = both_ways(&rod, &wall, [1.0, 0.0, 0.0], asked);
    let LeastDraft::Short(found) = said else {
        panic!("a rod's wall across: {said:?}");
    };
    let is = 2.0 * 0.5 * asked.sin();
    assert!(
        mid(found.tall.below) > 0.99 * is && mid(found.tall.above) < is + 1e-9,
        "{found:?}"
    );

    // Its tube turns over inside and out.
    let ring = torus::<T>();
    let found = short(
        "a ring",
        &ring,
        Y,
        asked,
        (0.5 * behind, 0.5 * tall, 0.0),
        0.01,
    );
    assert!(mid(found.tall.above) <= 0.5 * tall + 1e-9, "{found:?}");
}

#[test]
fn plane_faces_have_the_draft_they_lean_by_f64() {
    planes::<f64>();
}

#[test]
fn plane_faces_have_the_draft_they_lean_by_interval() {
    planes::<Interval>();
}

#[test]
fn a_round_face_is_short_where_it_turns_over_f64() {
    round::<f64>();
}

#[test]
fn a_round_face_is_short_where_it_turns_over_interval() {
    round::<Interval>();
}

#[test]
fn an_angle_no_face_can_have_is_no_question() {
    let cube = prism::<f64>(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)], 1.0);
    for asked in [-0.1, 0.5 * PI, 2.0, f64::NAN, f64::INFINITY] {
        let said = least_draft(
            &cube,
            &all(&cube),
            UnitVec3::exact_y(),
            Angle::radians(asked),
            band(),
        );
        assert!(said.is_err(), "{asked}: {said:?}");
    }
}
