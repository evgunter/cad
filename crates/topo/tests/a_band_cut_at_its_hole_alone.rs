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
/// Pinned red since SECTARMS's PR 12090, the join picking a side the row reads as undecided (unjudged, so the row is P1): `work/sectarms/a-divided-rings-undecided-side-is-picked-at-interval-since-pr-12090.md`.
#[test]
fn an_undecided_side_of_a_divided_ring_escalates_at_interval() {
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::every_row(),
        "an_undecided_side_of_a_divided_ring_escalates_at_interval",
        &["normal +1: the side is undecided, and one was picked"],
        an_undecided_side_of_a_divided_ring_escalates_at_interval_row,
    );
}

fn an_undecided_side_of_a_divided_ring_escalates_at_interval_row() {
    for up in [1.0, -1.0] {
        let r = at_interval(Toward::Y, up).unwrap_or_else(|e| panic!("normal {up:+}: {e:?}"));
        assert!(r.above.body().is_some() && r.below.body().is_some());
        match at_interval(Toward::X, up) {
            Err(topo::SplitError::Join(topo::JoinError::Escalated { diag, .. })) => assert_eq!(
                diag.predicate,
                topo::RingPathRead::Turn.erased(),
                "normal {up:+}: {diag:?}"
            ),
            Err(e) => panic!("normal {up:+}: the join escalates on the side, got {e:?}"),
            Ok(_) => panic!("normal {up:+}: the side is undecided, and one was picked"),
        }
    }
}

/// `body` less `bar`.
fn less(body: &topo::AtRestBody<f64>, bar: topo::Body<f64>) -> topo::AtRestBody<f64> {
    topo::subtract(body, &finished("a bar", bar, tol()), tol())
        .unwrap_or_else(|e| panic!("the pocket: {e:?}"))
        .body()
        .expect("the body holds material")
        .body
        .clone()
}

/// A bar over `x` and `y`, its floor on the plane `z + lean·y` and its roof
/// 0.4 over it, its four other faces upright.
fn leaning_bar(x: (f64, f64), y: (f64, f64), z: f64, lean: f64) -> topo::Body<f64> {
    let [near, far] = [y.0, y.1].map(|y| (y, z + lean * y));
    let profile = [near, far, (far.0, far.1 + 0.4), (near.0, near.1 + 0.4)];
    let bar = topo::test_support::prism_z::<f64>(&profile, x.0, x.1, tol()).body;
    // Carries `x`, `y` and `z` to `y`, `z` and `x`.
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::new(1.0, 1.0, 1.0),
        core::f64::consts::TAU / 3.0,
    );
    topo::transform_rigid(&bar, &geom_core::test_support::rigid(&turn, tol())).unwrap()
}

/// **A cut level with a pocket's floor or its roof runs round the wall, not
/// along the arc of the pocket's mouth that lies in it.** One pocket at its
/// floor and its roof; a comb of three bars at its base; a pocket's floor
/// in a drum with two pockets more, whose one mouth the plane crosses
/// besides; and a leaning pocket at its floor, where the arcs are an
/// ellipse's, in the drum and in the wall of a cavity of the drum's shape.
/// Each way up, each half at rest, and the side with no pocket in it the
/// uncut shape's own slice.
///
/// Red where any arc in the plane stands in for the section
/// (`edge_is_paired_section` without its direction).
#[test]
fn a_cut_level_with_a_pockets_floor_runs_round_the_wall() {
    let pi = core::f64::consts::PI;
    let drum = finished("the drum", seamless_drum::<f64>(1.0, 2.0, tol()), tol());
    let bars = |bars: &[[(f64, f64); 3]]| {
        bars.iter().fold(drum.clone(), |body, &[x, y, z]| {
            less(&body, brick::<f64>(x, y, z, tol()))
        })
    };
    let (across, out, lean) = ((-0.2, 0.2), (-3.0, -0.5), 0.25);
    let pocket = bars(&[[across, out, (0.7, 1.3)]]);
    let comb = bars(&[
        [(-0.6, 0.6), out, (0.5, 0.7)],
        [(0.2, 0.6), out, (0.5, 1.26)],
        [(-0.6, -0.2), out, (0.5, 1.21)],
    ]);
    let three = bars(&[
        [(-0.184, 0.203), (-3.0, -0.446), (0.974, 1.471)],
        [(0.516, 3.0), (-0.239, 0.241), (0.891, 1.269)],
        [(-3.0, -0.418), (0.13, 0.367), (0.974, 1.471)],
    ]);
    let leaning = |body: &topo::AtRestBody<f64>| less(body, leaning_bar(across, out, 0.8, lean));
    let side = (-3.5, 3.5);
    let block = finished(
        "the block",
        brick::<f64>(side, side, (-0.5, 2.5), tol()),
        tol(),
    );
    let hollow = less(&block, seamless_drum::<f64>(1.0, 2.0, tol()));

    let at = topo::test_support::pinned_resolution(tol());
    let volume = |b: &topo::AtRestBody<f64>| {
        let m = topo::mass_properties(b, tol(), at).unwrap();
        (m.enclosure.volume, m.enclosure.volume_pad + 1e-12)
    };
    // The cut's height on the axis and its lean, and the volume of the side
    // with no pocket in it, which is the one above where the cut is at a roof.
    for (label, body, z, lean, above_is_whole, want) in [
        ("a pocket's floor", &pocket, 0.7, 0.0, false, pi * 0.7),
        ("a pocket's roof", &pocket, 1.3, 0.0, true, pi * 0.7),
        ("a comb's base", &comb, 0.5, 0.0, false, pi * 0.5),
        ("one floor of three", &three, 0.891, 0.0, false, pi * 0.891),
        (
            "a leaning floor",
            &leaning(&drum),
            0.8,
            lean,
            false,
            pi * 0.8,
        ),
        (
            "a leaning floor in a cavity's wall",
            &leaning(&hollow),
            0.8,
            lean,
            false,
            49.0 * 1.3 - pi * 0.8,
        ),
    ] {
        let whole = volume(body);
        let normal = Vec3::new(0.0, -lean, 1.0).normalize();
        for up in [1.0, -1.0] {
            let plane = split_plane(Point3::new(0.0, 0.0, z), normal * up, tol());
            let r = topo::split(body, &plane, tol()).unwrap_or_else(|e| {
                panic!(
                    "{label}, {up:+}: {}",
                    e.render(geom_brep::recourse::Reading::Build)
                )
            });
            let held = [&r.above, &r.below].map(|part: &SplitPart<f64>| {
                let half = part.body().expect("both sides hold material");
                assert_eq!(
                    topo::validate_geometric(half, tol()),
                    Ok(()),
                    "{label}, {up:+}"
                );
                volume(half)
            });
            let sum = held[0].0 + held[1].0;
            assert!(
                (sum - whole.0).abs() <= held[0].1 + held[1].1 + whole.1,
                "{label}, {up:+}: {held:?} of {whole:?}"
            );
            let slice = held[usize::from(above_is_whole != (up > 0.0))];
            assert!(
                (slice.0 - want).abs() <= slice.1,
                "{label}, {up:+}: the slice {slice:?}, not {want}"
            );
        }
    }
}
