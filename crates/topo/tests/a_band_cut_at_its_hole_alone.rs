//! **A wall with no seam, crossed at a hole alone, keeps its outer loop on
//! its own side.** The seamless drum's wall is one face, the bottom rim
//! its outer loop and the top rim a ring. A pocket through it, cut across
//! by a plane between the rims, gives the wall two crossings, both on the
//! pocket's mouth: the section goes round the wall from the mouth to the
//! mouth, and divides a ring. Which piece holds the bottom rim is read.
//!
//! Red with one sense of the plane's normal, where the split gives the
//! outer loop to whichever piece its order leaves it on.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, Point3, Tol, Vec3};
use topo::test_support::{brick, finished, seamless_drum, split_plane};
use topo::{AtRestPolicy, SplitPart};

fn tol() -> Tol {
    Tol::witness()
}

/// The drum of radius 1 and height 2 less a pocket through its wall about
/// `z = 1`, and a second one opposite where `two`.
fn pocketed<T: AtRestPolicy + geom_core::Bounds>(two: bool) -> T::Finished {
    let bar = |x: (f64, f64)| {
        let b = brick::<T>(x, (-0.2, 0.2), (0.7, 1.3), tol());
        finished("a bar", b, tol())
    };
    let cut = |from: &T::Finished, by: &T::Finished| {
        topo::subtract(from, by, tol())
            .unwrap_or_else(|e| panic!("the pocket: {e:?}"))
            .body()
            .expect("the drum holds material")
            .body
            .clone()
    };
    let drum = finished("the drum", seamless_drum::<T>(1.0, 2.0, tol()), tol());
    let one = cut(&drum, &bar((0.5, 2.0)));
    if two {
        cut(&one, &bar((-2.0, -0.5)))
    } else {
        one
    }
}

/// The two halves of the drum hold half of it each (it is its own mirror
/// image in `z = 1`, and in the point `(0, 0, 1)` where its pockets are
/// two), at rest, whichever way the plane faces. A tilted plane's halves
/// hold the whole.
#[test]
fn a_seamless_wall_crossed_at_its_pocket_alone_splits_either_way_up() {
    let at = topo::test_support::pinned_resolution(tol());
    let origin = Point3::new(0.0, 0.0, 1.0);
    for two in [false, true] {
        let body = pocketed::<f64>(two);
        let volume = |b: &topo::AtRestBody<f64>| {
            let m = topo::mass_properties(b, tol(), at).unwrap();
            m.enclosure.volume
        };
        let whole = volume(&body);
        for up in [1.0, -1.0] {
            for (tilt, even) in [
                (Vec3::new(0.0, 0.0, 1.0), true),
                (Vec3::new(0.05, 0.1, 1.0), two),
            ] {
                let label = format!("two pockets {two}, normal {up:+}·{tilt:?}");
                let plane = split_plane(origin, tilt.normalize() * up, tol());
                let r = topo::split(&body, &plane, tol()).unwrap_or_else(|e| {
                    panic!("{label}: {}", e.render(geom_brep::recourse::Reading::Build))
                });
                let held = [&r.above, &r.below].map(|part: &SplitPart<f64>| {
                    let half = part.body().expect("both sides hold material");
                    assert_eq!(
                        topo::validate_geometric(half, tol()),
                        Ok(()),
                        "{label}: at rest"
                    );
                    volume(half)
                });
                assert!(
                    (held[0] + held[1] - whole).abs() < 1e-9,
                    "{label}: {held:?} of {whole}"
                );
                assert!(
                    !even || (held[0] - held[1]).abs() < 1e-9,
                    "{label}: {held:?}"
                );
            }
        }
    }
    let boxed = pocketed::<Interval>(false);
    for up in [1.0, -1.0] {
        let plane = split_plane(
            origin.map(geom_core::Real::from_f64),
            Vec3::new(0.0, 0.0, up).map(geom_core::Real::from_f64),
            tol(),
        );
        let r = topo::split(&boxed, &plane, tol())
            .unwrap_or_else(|e| panic!("at Interval, normal {up:+}: {e:?}"));
        assert!(r.above.body().is_some() && r.below.body().is_some());
    }
}

/// **A side the reading leaves undecided refuses, and none is picked**:
/// the drum turned about `(1, 2, 3)` splits at `f64`, and at `Interval`,
/// where the path from the wall's outer loop to the section turns by no
/// decided sign
/// (`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`),
/// the join escalates on that reading.
#[test]
fn an_undecided_side_of_a_divided_ring_escalates() {
    fn turned<T: AtRestPolicy + geom_core::Bounds>()
    -> Result<topo::SplitResult<T>, topo::SplitError> {
        let k = <T as geom_core::Real>::from_f64;
        let band = geom_core::Band::linear(tol()).unwrap();
        let axis = geom_core::UnitVec3::new(
            Vec3::new(1.0, 2.0, 3.0).map(k),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let motion = geom_core::RigidMotion::rotation(axis, k(0.7)).unwrap();
        let body = topo::transform_rigid(&pocketed::<T>(false), &motion).unwrap();
        let body = finished("the turned drum", body, tol());
        let plane = split_plane(
            motion.transform_point(Point3::new(0.0, 0.0, 1.0).map(k)),
            motion.transform_vec(Vec3::new(0.0, 0.0, 1.0).map(k)),
            tol(),
        );
        topo::split(&body, &plane, tol())
    }
    assert!(turned::<f64>().is_ok(), "f64 decides the side");
    match turned::<Interval>() {
        Err(topo::SplitError::Join(topo::JoinError::Escalated { diag, .. })) => assert_eq!(
            diag.predicate,
            Some(topo::RingPathRead::Turn.erased()),
            "{diag:?}"
        ),
        Err(e) => panic!("the join escalates on the side, got {e:?}"),
        Ok(_) => panic!("the side is undecided at Interval, and one was picked"),
    }
}
