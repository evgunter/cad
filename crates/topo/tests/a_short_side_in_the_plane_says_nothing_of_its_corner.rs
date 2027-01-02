//! **A short side in the plane says nothing of its corner's farther points.**
//! A side a tenth of a metre long lies in the plane at its own length whichever
//! way it runs, where the face beside it reaches tens of metres and stands well
//! off. So how such a corner turns says what it passes between its sides, and not
//! which way the short one runs.
//!
//! Each prism is split through a corner of its top by a plane that tilts by a few
//! of the band's zeros a metre, under either normal, and the volume over the plane
//! is the one that the corners' heights span, or the split names the side. A box over
//! the lean that closes has its members' own records.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Recorded;
use geom_core::{Decide, Interval, Point3, Tol, Vec3};
use topo::splitting::{SplitError, SplitPart, SplitReduceError};
use topo::test_support as fx;
use topo::{AtRestPolicy, Body};

/// The prism over `corners`, `height` high.
fn prism<T: Decide + AtRestPolicy>(corners: &[[T; 2]], height: f64) -> T::Finished {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let names: Vec<(f64, f64)> = (0..corners.len()).map(|i| (i as f64, 0.0)).collect();
    let mut body = Body::<T>::new();
    let map = |i: f64, _: f64, z: f64| {
        let [x, y] = corners[i as usize];
        Point3::new(x, y, k(z))
    };
    let faces = fx::FaceGeometry::Certified;
    fx::prism_ops(&mut body, &names, (0.0, height), map, faces, tol);
    fx::describe_as_intersections(&mut body, tol);
    fx::finished("a prism", body, tol)
}

/// The prism 1 m high over `corners`, and the plane through the top's first
/// corner that its top stands `lean · (x, y)` over.
fn posed<T: Decide + AtRestPolicy>(
    corners: &[[T; 2]],
    lean: [T; 2],
    sign: f64,
) -> (T::Finished, topo::SplitPlane<T>) {
    let (tol, k) = (Tol::witness(), T::from_f64);
    let [x, y] = corners[0];
    let normal = Vec3::new(lean[0], lean[1], k(1.0)) * k(sign);
    let plane = fx::split_plane(Point3::new(x, y, k(1.0)), normal, tol);
    (prism(corners, 1.0), plane)
}

/// The volume over the plane of a top whose corners stand at `heights`: the
/// integral of the height over the part of the polygon where it is not negative.
fn over(corners: &[[f64; 2]], lean: [f64; 2]) -> f64 {
    let height = |[x, y]: [f64; 2]| lean[0] * x + lean[1] * y;
    let mut kept = Vec::new();
    for (i, &a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % corners.len()];
        let (p, q) = (height(a), height(b));
        if p >= 0.0 {
            kept.push(a);
        }
        if p * q < 0.0 {
            let t = p / (p - q);
            kept.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
    (1..kept.len().saturating_sub(1))
        .map(|i| {
            let [a, b, c] = [kept[0], kept[i], kept[i + 1]];
            let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            twice / 6.0 * (height(a) + height(b) + height(c))
        })
        .sum()
}

/// The top's corners, the plane's lean in the band's zeros a metre, and whether the
/// split answers under the normal and under its reverse.
type Pose = (&'static str, &'static [[f64; 2]], [f64; 2], [bool; 2]);

/// The short side's far end is the last corner or the second, 0.3 of the zero off
/// the plane or less.
const POSES: [Pose; 5] = [
    (
        "the side leaves the line at 79°, and the top is wholly under the plane",
        &[[0.0, 0.0], [-20.0, -4.0], [-8.0, -18.0], [-0.02, -0.1]],
        [0.0, 3.0],
        [true, true],
    ),
    (
        "the side's line runs over the plane, and the top but for its end under it",
        &[[0.0, 0.0], [0.1, -0.3], [24.0, -15.0]],
        [-2.4737, -1.6246],
        [true, true],
    ),
    (
        "the side's line runs over the plane, and so does the top past its end",
        &[[0.0, 0.0], [0.04, -0.37], [15.0, -24.0], [26.0, 34.5]],
        // An edge in the plane between two sides of it goes under. By the reversed
        // normal that cuts the wall under the short side at one of its two ends.
        [0.3824, -0.8235],
        [true, false],
    ),
    (
        "both sides are short, and the plane goes between them across the top",
        &[[0.0, 0.0], [0.1, 0.0], [20.0, 1.0], [1.0, 20.0], [0.0, 0.1]],
        [3.0, -3.0],
        [false, true],
    ),
    (
        "both sides at an inner corner are short, and the plane goes on past it both ways",
        &[
            [0.0, 0.0],
            [0.1, 0.0],
            [20.0, -1.0],
            [20.0, 30.0],
            [-20.0, 20.0],
            [-30.0, -20.0],
            [1.0, -20.0],
            [0.0, -0.1],
        ],
        [-3.0, 3.0],
        [true, true],
    ),
];

#[test]
fn a_short_side_in_the_plane_says_nothing_of_its_corner() {
    let tol = Tol::witness();
    for (name, corners, lean, answers) in POSES {
        let lean = lean.map(|l| l * tol.eps());
        let area = area(corners);
        for (sign, answered) in [1.0, -1.0].into_iter().zip(answers) {
            let (body, plane) = posed::<f64>(corners, lean, sign);
            let split = topo::split(&body, &plane, tol);
            if !answered {
                let sliver =
                    |e: &_| matches!(e, SplitError::Reduce(SplitReduceError::SliverSector { .. }));
                assert!(split.as_ref().is_err_and(sliver), "{name}: {split:?}");
                continue;
            }
            let split = split.unwrap_or_else(|e| panic!("{name}, {sign}: {e:?}"));
            let (up, down) = if sign > 0.0 {
                (&split.above, &split.below)
            } else {
                (&split.below, &split.above)
            };
            let (up, down, want) = (volume(up), volume(down), over(corners, lean));
            // The side taken for a line in the plane is worth less than its own
            // height over the whole top.
            let slack = area * 0.35 * tol.eps() + 1e-12 * area;
            assert!(
                (up - want).abs() <= slack,
                "{name}, {sign}: {up:e} over, for {want:e}"
            );
            assert!(
                (down - (area - want)).abs() <= slack,
                "{name}, {sign}: {down} under"
            );
        }
    }
}

/// The volume of a side of a split.
fn volume(part: &SplitPart<f64>) -> f64 {
    part.body().map_or(0.0, |body| {
        let read = topo::mass_properties_structural(body, Tol::witness());
        read.expect("a side of a prism").volume
    })
}

fn area(corners: &[[f64; 2]]) -> f64 {
    let n = corners.len();
    let twice = |i: usize| {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        a[0] * b[1] - a[1] * b[0]
    };
    (0..n).map(twice).sum::<f64>() / 2.0
}

/// **The same cut as the first of a chain and as its second.** The other cut is
/// upright, from the corner to the middle of the side across, so that the one half
/// of the top keeps the short side at half the corner and the other has none.
#[test]
fn a_short_side_reads_alike_on_either_side_of_another_cut() {
    let tol = Tol::witness();
    for (name, corners, lean, _) in &POSES[..2] {
        let lean = lean.map(|l| l * tol.eps());
        let far = [corners[1], corners[2]];
        let middle = [0, 1].map(|k| (far[0][k] + far[1][k]) / 2.0);
        let halves = [
            vec![corners[0], corners[1], middle],
            [&[corners[0], middle], &corners[2..]].concat(),
        ];
        let upright = fx::split_plane(
            Point3::new(0.0, 0.0, 1.0),
            Vec3::new(middle[1], -middle[0], 0.0).normalize(),
            tol,
        );
        for sign in [1.0, -1.0] {
            let (body, plane) = posed::<f64>(corners, lean, sign);
            let sides = |split: &topo::splitting::SplitResult<f64>| {
                let read = [volume(&split.above), volume(&split.below)];
                if sign > 0.0 { read } else { [read[1], read[0]] }
            };
            // The first half is on the upright plane's positive side.
            let cut = topo::split(&body, &upright, tol).unwrap();
            for (half, part) in halves.iter().zip([&cut.above, &cut.below]) {
                let part = part.body().unwrap();
                let split = topo::split(part, &plane, tol);
                let split = split.unwrap_or_else(|e| panic!("{name}, second, {sign}: {e:?}"));
                let ([up, down], want) = (sides(&split), over(half, lean));
                let slack = area(half) * 0.35 * tol.eps() + 1e-12 * area(half);
                assert!(
                    (up - want).abs() <= slack && (down - (area(half) - want)).abs() <= slack,
                    "{name}, second, {sign}: {up:e} over for {want:e}, and {down} under"
                );
            }
            let first = topo::split(&body, &plane, tol).unwrap();
            let under = if sign > 0.0 {
                &first.below
            } else {
                &first.above
            };
            let cut = topo::split(under.body().unwrap(), &upright, tol);
            let cut = cut.unwrap_or_else(|e| panic!("{name}, first, {sign}: {e:?}"));
            for (half, part) in halves.iter().zip([&cut.above, &cut.below]) {
                let (got, want) = (volume(part), area(half) - over(half, lean));
                let slack = area(half) * 0.35 * tol.eps() + 1e-12 * area(half);
                assert!(
                    (got - want).abs() <= slack,
                    "{name}, first, {sign}: {got} for {want}"
                );
            }
        }
    }
}

/// **A short side that lies along the plane's own line is taken along it.** An L a
/// millimetre high whose inner corner has a side as short, cut by the plane of the wall there,
/// turned about the corner's upright edge by some of the band's zeros a metre: at
/// the top's reach the side's direction is well off the plane, and its end a
/// thousandth of that off the line that the plane cuts the top along.
#[test]
fn a_short_side_along_the_planes_line_is_taken_along_it() {
    let tol = Tol::witness();
    let corners = [
        [0.0, 0.0],
        [2.001, 0.0],
        [2.001, 3.0],
        [0.001, 3.0],
        [0.001, 1.0],
        [0.0, 1.0],
    ];
    let body = prism::<f64>(&corners, 1e-3);
    for turn in [-30.0, -9.0, 9.0, 30.0] {
        for sign in [1.0, -1.0] {
            let normal = Vec3::new(turn * tol.eps(), 1.0, 0.0).normalize() * sign;
            let plane = fx::split_plane(Point3::new(0.001, 1.0, 0.0), normal, tol);
            let split = topo::split(&body, &plane, tol);
            let split = split.unwrap_or_else(|e| panic!("turned {turn}, {sign}: {e:?}"));
            let (above, below) = (volume(&split.above), volume(&split.below));
            let want = if sign > 0.0 {
                [4e-3, 2.001e-3]
            } else {
                [2.001e-3, 4e-3]
            };
            assert!(
                (above - want[0]).abs() < 1e-6 && (below - want[1]).abs() < 1e-6,
                "turned {turn}, {sign}: {above} and {below}"
            );
        }
    }
}

/// **A side of an inner corner that a slanted plane all but holds builds as the plane
/// that holds it.** The L's inner side runs a metre from the corner, and its end
/// stands a part of the band's zero off a plane that leans across it. In the top that
/// end is farther from the plane's line than from the plane, by the slant. Red where
/// that distance is asked of a corner over half a turn.
#[test]
fn a_side_that_a_slanted_plane_all_but_holds_builds_as_one_that_it_holds() {
    let tol = Tol::witness();
    let corners = [
        [0.0, 0.0],
        [2.0, 0.0],
        [2.0, 1.0],
        [1.0, 1.0],
        [1.0, 2.0],
        [0.0, 2.0],
    ];
    let body = prism::<f64>(&corners, 1.0);
    for slant in [20.0_f64, 40.0, 130.0, 155.0] {
        let (across, up) = (slant.to_radians().sin(), slant.to_radians().cos());
        for sign in [1.0, -1.0] {
            let cut = |off: f64| {
                let normal = Vec3::new(across, off * tol.eps(), up) * sign;
                let plane = fx::split_plane(Point3::new(1.0, 1.0, 1.0), normal.normalize(), tol);
                let split = topo::split(&body, &plane, tol);
                let split = split.unwrap_or_else(|e| panic!("{slant}°, {sign}, {off}: {e:?}"));
                [volume(&split.above), volume(&split.below)]
            };
            let held = cut(0.0);
            assert!(
                held.iter().all(|&v| v > 0.1) && (held[0] + held[1] - 3.0).abs() < 1e-9,
                "{slant}°, {sign}: {held:?}"
            );
            for off in [0.3, 0.7, 0.95, -0.95] {
                let got = cut(off);
                assert!(
                    (got[0] - held[0]).abs() < 4.0 * tol.eps() + 1e-9,
                    "{slant}°, {sign}, {off} of the zero off: {got:?} for {held:?}"
                );
            }
        }
    }
}

/// What the split of `corners` under `lean` records, and whether it built.
fn recorded<T: Decide + AtRestPolicy>(corners: &[[T; 2]], lean: [T; 2]) -> (bool, Recorded) {
    let (body, plane) = posed(corners, lean, 1.0);
    let tol = Tol::witness();
    let (built, run) = geom_core::k_stats::detached(|| topo::split(&body, &plane, tol).is_ok());
    (built, run.recorded().clone())
}

/// Whether the record leaves nothing open.
fn shut(run: &Recorded) -> bool {
    let unread = |m: &geom_core::k_stats::Mark| m.candidate().is_some_and(|(c, _)| !c.answered());
    run.escalations.is_empty() && !run.marks.iter().any(unread)
}

/// `pose` over the box `[lo, hi]`: whether it closes. Where it does, each of
/// three members has the box's record.
fn closes(
    over: impl Fn(Interval) -> (bool, Recorded),
    member: impl Fn(f64) -> (bool, Recorded),
    [lo, hi]: [f64; 2],
) -> bool {
    let (built, record) = over(Interval::from_bounds(lo, hi));
    if !shut(&record) {
        return false;
    }
    for at in [lo, 0.5 * (lo + hi), hi] {
        let (one, own) = member(at);
        assert_eq!(one, built, "the member at {at:e} of {lo:e} to {hi:e}");
        assert!(
            own.verdicts == record.verdicts && own.marks == record.marks,
            "the member at {at:e} of {lo:e} to {hi:e} records {} and the box {}",
            own.verdicts.len(),
            record.verdicts.len()
        );
    }
    true
}

/// A lean under which the short side goes out of the plane inside the box, and
/// one under which it stays.
#[test]
fn a_box_over_which_a_short_side_leaves_the_plane_is_left_open() {
    fn at<T: Decide + AtRestPolicy>(lean: T) -> (bool, Recorded) {
        let corners = POSES[0].1.iter().map(|c| c.map(T::from_f64));
        recorded(&corners.collect::<Vec<_>>(), [T::zero(), lean])
    }
    let eps = Tol::witness().eps();
    let read = |from: f64, to: f64| closes(at::<Interval>, at::<f64>, [from * eps, to * eps]);
    assert!(read(3.0, 3.0), "one lean");
    assert!(!read(3.0, 200.0), "the side leaves it");
}

/// The slab of 2 `reach` a side whose top is the least of `faces`, each a height
/// `a + b x + c y` in the band's zeros, about half a metre up.
fn terrain(faces: &[[f64; 3]], reach: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let square = [
        [-reach, -reach],
        [reach, -reach],
        [reach, reach],
        [-reach, reach],
    ];
    faces.iter().fold(prism::<f64>(&square, 1.0), |body, face| {
        let [a, b, c] = face.map(|k| k * tol.eps());
        let normal = Vec3::new(-b, -c, 1.0).normalize();
        let plane = fx::split_plane(Point3::new(0.0, 0.0, 0.5 + a), normal, tol);
        match topo::split(&body, &plane, tol)
            .expect("the terrain's faces")
            .below
        {
            SplitPart::Body(body) => body,
            SplitPart::Empty => panic!("the slab is under the face"),
        }
    })
}

/// **A plane that crosses a side it holds between the side's two ends refuses, and
/// names an end.** A crease 0.1 long goes from 0.3 of the band's zero over the plane
/// to 0.3 under it, and every other edge of its upper end goes up, and of its lower
/// end down. So each end is on one side whole, and neither has the section's
/// crossing. On a roof the section's other crossings are left without a partner. On a
/// three-sided hill every crossing of the section is such a one, so nothing
/// cuts the body, and the finish finds vertices of both sides in one part. Red, as
/// `CellOffItsSide`, where the finish's refusal is not asked for its cause.
/// *Not yet*: the cut is well posed and should be made
/// (`work/pointlink/a-crossing-between-the-two-ends-of-an-edge-that-the-plane-holds-is-read-at-neither.md`).
#[test]
fn a_crossing_between_a_held_sides_two_ends_refuses_by_name() {
    let tol = Tol::witness();
    // The crease's fall a metre, and its two ends on the plane to the band.
    let fall = 6.0;
    let (up, down) = (0.5 * fall, 40.0 * fall);
    let roof = [
        [0.0, -fall, -1.5 * fall],
        [0.0, -fall, 1.5 * fall],
        [0.3 - 0.05 * up, -up, 0.0],
        [-0.3 + 0.05 * down, -down, 0.0],
    ];
    let way = |k: f64| (k * std::f64::consts::TAU / 3.0 + 0.2).sin_cos();
    let mut hill: Vec<[f64; 3]> = [0.5, 1.5, 2.5]
        .map(|k| {
            let (s, c) = way(k);
            [10.0 * fall, -2.0 * fall * c, -2.0 * fall * s]
        })
        .to_vec();
    for k in [0.0, 1.0, 2.0] {
        let (s, c) = way(k);
        hill.push([0.3 + 9.95 * up, -up * c, -up * s]);
        hill.push([-0.3 + 10.05 * down, -down * c, -down * s]);
    }
    for (what, faces, reach) in [("roof", &roof[..], 20.0), ("hill", &hill[..], 30.0)] {
        let body = terrain(faces, reach);
        let near = |p: Point3<f64>| (p.z - 0.5).abs() <= 0.5 * tol.eps();
        let held = body.vertex_points().filter(|&(_, p)| near(p)).count();
        assert_eq!(held, if what == "roof" { 2 } else { 6 }, "{what}: the ends");
        for sign in [1.0, -1.0] {
            let plane = fx::split_plane(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z() * sign, tol);
            match topo::split(&body, &plane, tol) {
                Err(SplitError::Reduce(SplitReduceError::SliverSector { vertex, .. })) => {
                    let at = body.vertex_points().find(|&(v, _)| v == vertex);
                    let (_, at) = at.expect("the refusal's vertex");
                    assert!(near(at), "{what}, {sign}: an end of a crease: {at:?}");
                }
                other => panic!("{what}, {sign}: {:?}", other.map(|_| ())),
            }
        }
    }
}
