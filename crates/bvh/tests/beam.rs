//! **A beam prunes only what no member reaches**: [`Beam::slab_enter`]
//! against rays drawn from its brackets, and [`Bvh::along`] against the
//! per-item test.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/bvh/src/",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/linalg/",
];

use bvh::test_support::{boxed, ray};
use bvh::{Aabb, Beam, Bvh};
use geom_core::{Interval, Point3, Vec3};
use test_utils::fuzz::{self, Rng};

const SITE: geom_core::k_stats::QuerySite =
    geom_core::k_stats::QuerySite::new("bvh_test", "the test's query");

/// A bracket about `x`, `w` wide.
fn about(x: f64, w: f64) -> (f64, f64) {
    (x - w / 2.0, x + w / 2.0)
}

fn beam(o: [(f64, f64); 3], d: [(f64, f64); 3], from: f64) -> Beam {
    let iv = |(lo, hi)| Interval::from_bounds(lo, hi);
    Beam::of(
        Point3::from_array(o.map(iv)),
        Vec3::from_array(d.map(iv)),
        Interval::from_bounds(from, from),
    )
}

fn arb_box(rng: &mut Rng) -> Aabb {
    let c = [(); 3].map(|()| rng.range(-4.0, 4.0));
    let r = [(); 3].map(|()| rng.range(0.0, 1.5));
    boxed(
        [c[0] - r[0], c[1] - r[1], c[2] - r[2]],
        [c[0] + r[0], c[1] + r[1], c[2] + r[2]],
    )
}

/// Every point of a member that lies in a box is at a parameter no less
/// than the beam's entry to it, and a box with such a point is reached.
/// Members are drawn through a point of the box, so each draw is one.
#[test]
fn a_box_a_member_reaches_is_reached_by_the_beam() {
    let mut rng = fuzz::start("beam_reaches");
    for _ in 0..fuzz::scaled(4000) {
        let b = arb_box(&mut rng);
        let at = [
            rng.range(b.min_x, b.max_x),
            rng.range(b.min_y, b.max_y),
            rng.range(b.min_z, b.max_z),
        ];
        // A direction component is zero one time in six.
        let d = [(); 3].map(|()| {
            if rng.below(6) == 0 {
                0.0
            } else {
                rng.range(-1.0, 1.0)
            }
        });
        let from = if rng.below(2) == 0 { 0.0 } else { -8.0 };
        let t = rng.range(from, 8.0);
        // The member's origin, and a beam holding the member anywhere in
        // its brackets.
        let o = [0, 1, 2].map(|k| at[k] - d[k] * t);
        let width = [0.0, 1e-9, 0.3][rng.below(3)];
        // A direction with no width leaves each zero component exact.
        let (wo, wd) = (width, if rng.below(3) == 0 { 0.0 } else { width * 0.5 });
        let shift = |rng: &mut Rng, w: f64| rng.range(-w / 2.0, w / 2.0);
        let os = o.map(|x| about(x + shift(&mut rng, wo), wo));
        let ds = d.map(|x| about(x + shift(&mut rng, wd), wd));
        let entry = beam(os, ds, from).slab_enter(&b);
        // The member's own rounding: it passes within `slack` of `at`.
        let slack = 1e-12;
        let entry = entry.or_else(|| beam(os, ds, from).slab_enter(&b.padded(slack)));
        assert!(
            entry.is_some_and(|e| e <= t + 1e-9),
            "member {o:?} + t{d:?} is in {b:?} at t = {t}, and the beam {os:?} + t{ds:?} from \
             {from} enters it at {entry:?}\n{}",
            fuzz::replay()
        );
    }
}

/// A beam whose brackets are points and that starts at its origin is the
/// ray, entry for entry.
#[test]
fn a_beam_of_points_is_its_ray() {
    let mut rng = fuzz::start("beam_of_points");
    for _ in 0..fuzz::scaled(2000) {
        let b = arb_box(&mut rng);
        let o = [(); 3].map(|()| rng.range(-6.0, 6.0));
        let d = [(); 3].map(|()| rng.range(-1.0, 1.0));
        let of = Beam::of(Point3::from_array(o), Vec3::from_array(d), 0.0);
        assert_eq!(
            of.slab_enter(&b),
            ray(o, d).slab_enter(&b),
            "{o:?} {d:?} {b:?}"
        );
    }
}

/// A beam narrower than its distance from a box does not reach it, on
/// either side or behind its start; one that starts behind the box does.
#[test]
fn a_beam_misses_what_no_member_reaches() {
    let b = boxed([4.0, -1.0, -1.0], [5.0, 1.0, 1.0]);
    let along_x = [(1.0, 1.0), (-0.1, 0.1), (0.0, 0.0)];
    let at = |y: f64| [about(0.0, 0.2), about(y, 0.2), about(0.0, 0.2)];
    assert!(beam(at(0.0), along_x, 0.0).slab_enter(&b).is_some());
    assert!(
        beam(at(3.0), [(1.0, 1.0), (0.1, 0.2), (0.0, 0.0)], 0.0)
            .slab_enter(&b)
            .is_none(),
        "the beam rises away from the box"
    );
    let back = [(-1.0, -1.0), (0.0, 0.0), (0.0, 0.0)];
    assert!(
        beam(at(0.0), back, 0.0).slab_enter(&b).is_none(),
        "behind the start"
    );
    assert_eq!(
        beam(at(0.0), back, -10.0).slab_enter(&b).map(|t| t < -3.0),
        Some(true),
        "ahead of a start behind the box"
    );
}

/// **A beam along an axis, wide across it, reaches a box that either of
/// its sides does**, and none that neither does.
#[test]
fn a_wide_beam_along_an_axis_reaches_by_either_side() {
    let b = boxed([4.0, -1.0, -1.0], [5.0, 1.0, 1.0]);
    let along_x = [(1.0, 1.0), (0.0, 0.0), (0.0, 0.0)];
    let at = |y| [(0.0, 0.0), y, (0.0, 0.0)];
    for (y, reached) in [
        ((0.5, 1.5), true),
        ((-1.5, -0.5), true),
        ((-1.5, 1.5), true),
        ((1.1, 1.5), false),
        ((-1.5, -1.1), false),
    ] {
        let entry = beam(at(y), along_x, 0.0).slab_enter(&b);
        assert_eq!(entry.is_some(), reached, "{y:?}");
    }
}

/// A poison beam reaches every box, and a poison box is reached by every
/// beam.
#[test]
fn poison_is_reached() {
    let far = boxed([50.0, 50.0, 50.0], [51.0, 51.0, 51.0]);
    let point = [(0.0, 0.0); 3];
    let x = [(1.0, 1.0), (0.0, 0.0), (0.0, 0.0)];
    let nan = Beam::of(
        Point3::new(f64::NAN, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        0.0,
    );
    assert!(
        beam(point, x, 0.0).slab_enter(&far).is_none(),
        "the premise"
    );
    assert!(nan.slab_enter(&far).is_some());
    assert!(beam(point, x, 0.0).slab_enter(&Aabb::poison()).is_some());
}

/// The tree hands on the items whose own boxes the beam reaches, in input
/// order.
#[test]
fn along_is_the_per_item_test_in_input_order() {
    let mut rng = fuzz::start("beam_along");
    for _ in 0..fuzz::scaled(60) {
        let boxes: Vec<Aabb> = (0..120).map(|_| arb_box(&mut rng)).collect();
        let tree = Bvh::build(&boxes);
        let o = [(); 3].map(|()| about(rng.range(-6.0, 6.0), 0.1));
        let d = [(); 3].map(|()| about(rng.range(-1.0, 1.0), 0.05));
        let of = beam(o, d, 0.0);
        let want: Vec<usize> = (0..boxes.len())
            .filter(|&i| of.slab_enter(&boxes[i]).is_some())
            .collect();
        assert_eq!(tree.along(SITE, &of), want, "{}", fuzz::replay());
    }
}
