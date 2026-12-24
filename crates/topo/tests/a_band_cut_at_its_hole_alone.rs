//! **A wall with no seam, crossed at a hole alone, keeps its outer loop on
//! its own side.** The seamless drum's wall is one face, the bottom rim
//! its outer loop and the top rim a ring. A pocket through it, cut across
//! by a plane between the rims, gives the wall two crossings, both on the
//! pocket's mouth: the section goes round the wall from the mouth to the
//! mouth, and divides a ring. Which piece holds the bottom rim is read.
//!
//! Red with one sense of the plane's normal, where the split gives the
//! outer loop to whichever piece its order leaves it on; and red where
//! `IslandReading::of_closed_loop` hands `read` the loop's arcs without the
//! chord's, the one its paths arrive on, last.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, Point3, Tol, Vec3};
use topo::test_support::{brick, finished, seamless_drum, split_plane};
use topo::{AtRestPolicy, SplitPart};

fn tol() -> Tol {
    Tol::witness()
}

/// Which side of the drum its first pocket is on. The bottom rim's one
/// vertex is at `+x`, and its edge's middle at `-x`.
#[derive(Clone, Copy, Debug)]
enum Toward {
    X,
    Y,
}

/// The drum of radius 1 and height 2 less a pocket through its wall about
/// `z = 1`, and a second one opposite where `two`.
fn pocketed<T: AtRestPolicy + geom_core::Bounds>(toward: Toward, two: bool) -> T::Finished {
    let bar = |along: (f64, f64)| {
        let across = (-0.2, 0.2);
        let (x, y) = match toward {
            Toward::X => (along, across),
            Toward::Y => (across, along),
        };
        finished("a bar", brick::<T>(x, y, (0.7, 1.3), tol()), tol())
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
/// hold the whole. Volumes are held to their pads and 1e-12.
#[test]
fn a_seamless_wall_crossed_at_its_pocket_alone_splits_either_way_up() {
    let at = topo::test_support::pinned_resolution(tol());
    let origin = Point3::new(0.0, 0.0, 1.0);
    for (toward, two) in [(Toward::X, false), (Toward::Y, false), (Toward::X, true)] {
        let body = pocketed::<f64>(toward, two);
        let volume = |b: &topo::AtRestBody<f64>| {
            let m = topo::mass_properties(b, tol(), at).unwrap();
            (m.enclosure.volume, m.enclosure.volume_pad)
        };
        let whole = volume(&body);
        for up in [1.0, -1.0] {
            for (tilt, even) in [
                (Vec3::new(0.0, 0.0, 1.0), true),
                (Vec3::new(0.05, 0.1, 1.0), two),
            ] {
                let label = format!("toward {toward:?}, two pockets {two}, normal {up:+}·{tilt:?}");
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
                    (held[0].0 + held[1].0 - whole.0).abs()
                        <= held[0].1 + held[1].1 + whole.1 + 1e-12,
                    "{label}: {held:?} of {whole:?}"
                );
                assert!(
                    !even || (held[0].0 - held[1].0).abs() <= held[0].1 + held[1].1 + 1e-12,
                    "{label}: {held:?}"
                );
            }
        }
    }
}

/// The pocketed drum's split at `Interval`, level, facing `up`.
fn at_interval(toward: Toward, up: f64) -> Result<topo::SplitResult<Interval>, topo::SplitError> {
    let k = <Interval as geom_core::Real>::from_f64;
    let plane = split_plane(
        Point3::new(0.0, 0.0, 1.0).map(k),
        Vec3::new(0.0, 0.0, up).map(k),
        tol(),
    );
    topo::split(&pocketed::<Interval>(toward, false), &plane, tol())
}

/// **At `Interval` the side is read, and one left undecided is not
/// picked.** With the pocket at `+y` the path from the rim to the section
/// turns a quarter of the way round. With it at `+x` the section's far
/// point stands over the middle of the rim's one edge and half a turn from
/// its vertex, so no path's turn is decided, and the join escalates on it.
#[test]
fn an_undecided_side_of_a_divided_ring_escalates_at_interval() {
    for up in [1.0, -1.0] {
        let r = at_interval(Toward::Y, up).unwrap_or_else(|e| panic!("normal {up:+}: {e:?}"));
        assert!(r.above.body().is_some() && r.below.body().is_some());
        match at_interval(Toward::X, up) {
            Err(topo::SplitError::Join(topo::JoinError::Escalated { diag, .. })) => assert_eq!(
                diag.predicate,
                Some(topo::RingPathRead::Turn.erased()),
                "normal {up:+}: {diag:?}"
            ),
            Err(e) => panic!("normal {up:+}: the join escalates on the side, got {e:?}"),
            Ok(_) => panic!("normal {up:+}: the side is undecided, and one was picked"),
        }
    }
}
