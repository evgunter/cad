//! **Which side of a solid a point is on is read off the faces near it
//! and near its rays** (`topo::solid_contain`, DESIGN
//! `[operations.local]`), by a selection that holds its faces' boxes.
//!
//! - Wherever the read of every face answers, the read of what is near
//!   answers the same, over the certification corpus at `f64` and at
//!   `Interval`: inside, outside, on a face, an edge and a vertex, and in
//!   band of each. A box short of its face would show here as another
//!   answer.
//! - What one question reads, and what a cut's questions read, does not
//!   grow with holes that are far away.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/face_boxes.rs",
    "crates/topo/src/solid_contain.rs",
    "crates/topo/src/solid_contain/",
    "crates/topo/src/side_reader.rs",
    "crates/topo/src/boxes.rs",
    "crates/topo/src/cover.rs",
    "crates/bvh/src/",
    "crates/sweep/tests/common/",
];

use geom_core::{Band, Bounds, Decide, Interval, Point2, Point3, Tol, UnitVec3, Vec3};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, ball_poled_z_at, extruded, sketch_at};
use test_utils::fuzz;
use topo::SolidContainment as C;
use topo::test_support::{
    point_in_solid_both_ways, point_in_solid_near, point_reads_during, rings_near,
};
use topo::{Body, BooleanResult, PointInSolidError, subtract};

use crate::common::cert_corpus;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The corpus, and what it does not hold: a ball (a closed sphere group),
/// a plate of many holes, and two bodies whose faces a ray can reach alone,
/// every neighbour of theirs left out: a spool with a bore, and a bowl.
fn bodies<T: topo::AtRestPolicy>() -> Vec<(String, Body<T>)> {
    let mut out = cert_corpus::corpus::<T>();
    let zero = Vec3::new(T::zero(), T::zero(), T::zero());
    out.push(("ball".into(), ball_poled_z_at(T::one(), zero, tol())));
    out.push(("plate".into(), plate(3, 3)));
    out.push(("spool".into(), spool()));
    out.push(("bowl".into(), sweep::test_support::bowl_at(tol())));
    out
}

/// A spool about the y axis, from 0 to 1 along it, with a bore of radius
/// 0.5 and a bulged rim.
fn spool<T: topo::AtRestPolicy>() -> Body<T> {
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y).map(T::from_f64), T::from_f64(b));
    sweep::test_support::revolved_about_y_at(
        vec![
            v(0.5, 0.0, 0.0),
            v(2.0, 0.0, 0.3),
            v(2.0, 1.0, 0.0),
            v(0.5, 1.0, 0.0),
        ],
        sweep::Revolution::Full,
        tol(),
    )
}

/// A plate of `ny` rows of `nx` holes of radius 0.2, a unit apart, 0.3
/// thick. Every row past the first stands half a unit along, so that a ray
/// across the rows from a hole of the first meets none of theirs.
fn plate<T: Decide + topo::AtRestPolicy>(nx: u32, ny: u32) -> Body<T> {
    plate_less(nx, ny, None)
}

/// [`plate`] without the hole at `skip`.
fn plate_less<T: Decide + topo::AtRestPolicy>(
    nx: u32,
    ny: u32,
    skip: Option<(u32, u32)>,
) -> Body<T> {
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y).map(T::from_f64), T::from_f64(b));
    let (w, h) = (f64::from(nx) + 0.5, f64::from(ny) + 0.5);
    let mut loops = vec![bulge_loop(vec![
        v(-0.5, -0.5, 0.0),
        v(w, -0.5, 0.0),
        v(w, h, 0.0),
        v(-0.5, h, 0.0),
    ])];
    for (i, j) in (0..nx).flat_map(|i| (0..ny).map(move |j| (i, j))) {
        if skip != Some((i, j)) {
            let along = if j == 0 { 0.0 } else { 0.5 };
            loops.push(disc(f64::from(i) + along, f64::from(j)));
        }
    }
    extruded(sketch_at(T::zero()), loops, T::from_f64(0.3), tol())
}

/// The circle of radius 0.2 about `(x, y)`, two half arcs.
fn disc<T: Decide>(x: f64, y: f64) -> ProfileLoop<T> {
    let v = |x: f64| (Point2::new(x, y).map(T::from_f64), T::one());
    bulge_loop(vec![v(x - 0.2), v(x + 0.2)])
}

/// A point to ask, and whether it lies within five of the band's zeros,
/// on each axis, of a point of the boundary: nearer than the band
/// escalates at, so no query may answer inside or outside, and farther
/// than a box padded too little reaches.
#[derive(Clone, Copy)]
struct Asked<T: Decide> {
    at: Point3<T>,
    in_band: bool,
}

/// Points to ask of `body`: about its vertices' box, and at and beside
/// its vertices, its edges' middles and the middles of pairs of vertices,
/// out to past the band.
fn asked<T: Decide>(
    body: &Body<T>,
    at: impl Fn(Point3<T>) -> Point3<f64>,
    n: usize,
    rng: &mut fuzz::Rng,
) -> Vec<Asked<f64>> {
    let vertices: Vec<Point3<f64>> = body
        .vertices()
        .map(|(_, v)| at(*body.get_point(v.point).unwrap()))
        .collect();
    let middles: Vec<Point3<f64>> = body
        .edges()
        .filter_map(|(e, _)| Some(at(body.stored_curve(e).ok()?.mid_point())))
        .collect();
    let reach = vertices.iter().chain(&middles).fold(1.0_f64, |r, p| {
        r.max(p.x.abs()).max(p.y.abs()).max(p.z.abs())
    });
    let e = band().zero();
    let mut out = Vec::new();
    for _ in 0..n {
        out.push(Asked {
            at: Point3::new(
                rng.range(-reach, reach) * 1.2,
                rng.range(-reach, reach) * 1.2,
                rng.range(-reach, reach) * 1.2,
            ),
            in_band: false,
        });
        let (on, on_edge) = match rng.below(3) {
            0 => (vertices[rng.below(vertices.len())], true),
            1 => (middles[rng.below(middles.len())], true),
            _ => {
                let (a, b) = (rng.below(vertices.len()), rng.below(vertices.len()));
                (vertices[a] + (vertices[b] - vertices[a]) * 0.5, false)
            }
        };
        let off = [0.0, 0.5, 5.0, 30.0, 1e6][rng.below(5)];
        let dir = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        out.push(Asked {
            at: on + dir * (off * e),
            in_band: on_edge && off <= 5.0,
        });
    }
    out
}

/// How many answers of each kind the two reads gave.
#[derive(Default, Debug)]
struct Tally {
    inside: usize,
    outside: usize,
    on: usize,
    /// Refused by both.
    refused: usize,
    /// Answered by the near read alone.
    more: usize,
    /// Answered by the full read alone, of a body turned inside out.
    inside_out: usize,
}

impl Tally {
    /// **Asks every point both ways and holds the near read to the
    /// other**: an answer of the full read is the near read's, the near
    /// read refuses only where the full one does, and it answers inside or
    /// outside where the full one refuses only for a point off the
    /// boundary.
    fn ask<T: Decide + Bounds + topo::AtRestPolicy>(
        &mut self,
        name: &str,
        body: &Body<T>,
        points: &[Asked<T>],
    ) {
        let far = Point3::new(1e3, 2e3, 3e3).map(T::from_f64);
        let at: Vec<_> = points.iter().map(|q| q.at).chain([far]).collect();
        let mut read = point_in_solid_both_ways(body, &at, band(), tol());
        // An inside-out body is refused by whichever ray first meets
        // nothing, and the full read can set that ray aside for a far face
        // and answer on another. No finished body is one.
        let (_, outside) = read.pop().unwrap();
        let inside_out = matches!(outside, Err(PointInSolidError::InsideOut));
        assert!(inside_out || outside == Ok(C::Out), "{name}: {outside:?}");
        for (q, (every, near)) in points.iter().zip(read) {
            match (&every, &near) {
                (Ok(a), Ok(b)) if a == b => match a {
                    C::In => self.inside += 1,
                    C::Out => self.outside += 1,
                    C::OnBoundary => self.on += 1,
                },
                (Err(_), Err(_)) => self.refused += 1,
                (Err(_), Ok(C::OnBoundary)) => self.more += 1,
                (Err(_), Ok(_)) if !q.in_band => self.more += 1,
                (Ok(_), Err(PointInSolidError::InsideOut)) if inside_out => self.inside_out += 1,
                _ => panic!(
                    "{name} at {:?}: every face reads {every:?}, the near ones {near:?}\n{}",
                    q.at,
                    fuzz::replay()
                ),
            }
        }
    }

    /// Every kind of answer was given, and a fair share of the points were
    /// answered.
    fn covers(&self) {
        let answered = self.inside + self.outside + self.on;
        assert!(
            self.inside.min(self.outside).min(self.on) > 0 && answered * 2 > self.refused,
            "{self:?}\n{}",
            fuzz::replay()
        );
        assert!(
            self.inside_out * 50 < answered,
            "{self:?}\n{}",
            fuzz::replay()
        );
    }
}

/// The two reads agree wherever the full one answers, at `f64`.
#[test]
fn the_near_read_answers_as_the_full_one() {
    let mut rng = fuzz::start("near_side_f64");
    let mut tally = Tally::default();
    for (name, body) in bodies::<f64>() {
        let points = asked(&body, |p| p, fuzz::scaled(12), &mut rng);
        tally.ask(&name, &body, &points);
    }
    tally.covers();
}

/// The two reads agree wherever the full one answers, at `Interval`, for
/// a point and for boxes of points up to a tenth across.
#[test]
fn the_near_read_answers_as_the_full_one_over_a_box() {
    let mut rng = fuzz::start("near_side_interval");
    let mut tally = Tally::default();
    for (name, body) in bodies::<Interval>() {
        let points: Vec<_> = asked(&body, |p| p.map(middle), fuzz::scaled(6), &mut rng)
            .into_iter()
            .enumerate()
            .map(|(i, q)| {
                // A wide box beside the boundary straddles it, and refuses.
                let widths = [[0.05, 0.0], [1e-2, 1e-4], [1e-4, 0.0]][i / 2 % 3];
                Asked {
                    at: about(q.at, [widths[i % 2]; 3]),
                    in_band: q.in_band,
                }
            })
            .collect();
        tally.ask(&name, &body, &points);
    }
    tally.covers();
}

fn middle(x: Interval) -> f64 {
    let (lo, hi) = x.ends().unwrap().pair();
    lo + (hi - lo) / 2.0
}

/// The box of points about `p`, of these half-widths.
fn about(p: Point3<f64>, half: [f64; 3]) -> Point3<Interval> {
    let at = |x: f64, w: f64| Interval::from_bounds(x - w, x + w);
    Point3::new(at(p.x, half[0]), at(p.y, half[1]), at(p.z, half[2]))
}

/// **A face whose neighbours are left out answers over a wide box as it
/// does where they are read**: from a spool's bore and from inside a bowl,
/// the first ray meets one face alone. Its edges are all clear of the ray,
/// which does not say that every point of the box crosses it on one side
/// of them, so its crossing is read by the in-face walk.
#[test]
fn a_wide_box_answers_where_a_rays_face_stands_alone() {
    let spool = spool::<Interval>();
    let mut answered = 0;
    for (x, y, wy) in [
        (-0.16, 0.4, 1e-6),
        (-0.12, 0.58, 1e-3),
        (-0.1, 0.5, 1e-3),
        (-0.2, 0.3, 0.0),
    ] {
        for w in [1e-3, 0.01, 0.03, 0.05] {
            let q = about(Point3::new(x, y, 0.0), [w, wy, 1e-3]);
            let (every, near) = point_in_solid_both_ways(&spool, &[q], band(), tol()).remove(0);
            assert!(
                every.is_err() || near == every,
                "{x} {w}: {every:?} {near:?}"
            );
            answered += usize::from(near == Ok(C::Out));
        }
    }
    assert!(answered >= 8, "{answered} of 16 answered");
    let bowl = sweep::test_support::bowl_at::<Interval>(tol());
    let q = Point3::new(
        -0.411_356_556_483_937_04,
        0.633_867_378_059_171_1,
        -0.822_713_161_379_398_8,
    );
    let read = point_in_solid_both_ways(&bowl, &[about(q, [1e-2; 3])], band(), tol()).remove(0);
    assert_eq!(read, (Ok(C::In), Ok(C::In)));
}

/// **A ring is walked by every point in band of it**, and by none past the
/// pad of its box: beside a hole's rim, on the side of each extreme.
#[test]
fn a_ring_in_band_of_the_point_is_walked() {
    let plate = plate::<f64>(3, 3);
    let rim = |f, z| rings_near(&plate, f, Point3::new(1.2, 0.0, z), band());
    let (top, z) = plate
        .faces()
        .flat_map(|(f, _)| [(f, 0.0), (f, 0.3)])
        .find(|&(f, z)| rim(f, z).is_some_and(|rings| !rings.is_empty()))
        .expect("a cap of nine holes");
    let at = |off: f64| {
        [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].map(|(x, y)| {
            let r = 0.2 + off;
            let p = Point3::new(1.0 + r * x, r * y, z);
            rings_near(&plate, top, p, band()).unwrap().len()
        })
    };
    assert_eq!(at(3.0 * band().zero()), [1; 4]);
    assert_eq!(at(30.0 * band().zero()), [0; 4]);
}

/// **The answers above are of every kind**, at known points: a ball's
/// faces are one closed group, read through one face of it wherever the
/// ray meets another, and a point in band of a face refuses both ways.
#[test]
fn each_kind_of_answer_at_a_known_point() {
    let ask = |body: &Body<f64>, p: [f64; 3]| {
        let (every, near) = point_in_solid_both_ways(body, &[Point3::from_array(p)], band(), tol())
            .pop()
            .unwrap();
        assert_eq!(every, near, "at {p:?}");
        near
    };
    let zero = Vec3::new(0.0, 0.0, 0.0);
    let ball = ball_poled_z_at(1.0, zero, tol());
    let mut halves = sweep::test_support::ball_poled_y(1.0, zero, tol());
    sweep::test_support::two_lunes(&mut halves, tol());
    assert_eq!(halves.faces().count(), 2, "a closed group of two");
    for (ball, turn) in [&ball, &halves]
        .into_iter()
        .flat_map(|b| (0..8).map(move |t| (b, t)))
    {
        let (s, c) = (f64::from(turn) + 0.3).sin_cos();
        for z in [-0.6, 0.6] {
            let at = |r: f64| [0.8 * r * c, 0.8 * r * s, z * r];
            assert_eq!(ask(ball, at(0.9)), Ok(C::In));
            assert_eq!(ask(ball, at(1.0)), Ok(C::OnBoundary));
            assert_eq!(ask(ball, at(1.1)), Ok(C::Out));
        }
    }
    let plate = plate::<f64>(3, 3);
    let in_band = band().zero() * 3.0;
    assert_eq!(ask(&plate, [0.5, 0.5, 0.15]), Ok(C::In));
    assert_eq!(ask(&plate, [1.5, 1.0, 0.15]), Ok(C::Out), "in a hole");
    assert_eq!(ask(&plate, [0.5, 0.5, 0.3]), Ok(C::OnBoundary));
    assert!(matches!(
        ask(&plate, [0.5, 0.5, 0.3 + in_band]),
        Err(PointInSolidError::Escalated { .. })
    ));
}

/// **A cut's questions of the plate read the faces about the new hole**,
/// however many holes stand far from it and off its rays: as many faces
/// and as many loops in a plate of one row of 10 as in one of four. A row the first ray runs
/// along is read whole.
#[test]
fn a_cut_reads_no_far_hole_to_place_its_sides() {
    let cut = |ny: u32| {
        let plate = at_rest(&plate_less::<f64>(10, ny, Some((0, 0))), tol());
        let drill = extruded(sketch_at(-0.1), vec![disc(0.0, 0.0)], 0.5, tol());
        let drill = at_rest(&drill, tol());
        let (faces, out) = point_reads_during(|| subtract(&plate, &drill, tol()));
        let BooleanResult::Body(out) = out.expect("the hole cuts") else {
            panic!("the plate is left");
        };
        assert_eq!(out.body.faces().count(), 6 + 20 * ny as usize);
        faces
    };
    let (few, many) = (cut(1), cut(4));
    assert!(few.faces > 0, "the questions ask the plate's boxes");
    assert_eq!(few, many, "faces read, at one row and at four");
}

/// **One question reads no far hole**, inside the plate, on its top beside
/// a hole's rim, and outside it: as many faces and rings with one row of
/// holes as with four.
#[test]
fn a_question_reads_no_far_hole() {
    let asked = |ny: u32| {
        let plate = at_rest(&plate::<f64>(10, ny), tol());
        [[0.5, 0.4, 0.15], [0.25, 0.0, 0.3], [0.0, 0.0, 0.1]].map(|p| {
            let ask = || point_in_solid_near(&plate, &[Point3::from_array(p)], band(), tol());
            let (read, mut side) = point_reads_during(ask);
            (read, side.pop().unwrap())
        })
    };
    let (few, many) = (asked(1), asked(4));
    assert_eq!(
        few.each_ref().map(|(_, side)| side.clone()),
        [Ok(C::In), Ok(C::OnBoundary), Ok(C::Out)]
    );
    assert!(
        few.iter().all(|(read, _)| read.faces > 0),
        "each reads: {few:?}"
    );
    assert_eq!(few, many, "with one row and with four");
}

/// **A face the ray test cannot read refuses only near it**: a slab with a
/// lemon, a face no ray crosses, hollowed out of one end. Asked at the other
/// end, the near read answers by rays that miss the lemon's box, where the
/// read of every face refuses for the lemon.
///
/// Where the lemon is another solid than the one asked about, a ball beside
/// it in either order, both reads answer: each solid is asked by itself, and
/// the point is past the lemon. Asked inside the lemon, both refuse.
#[test]
fn a_face_no_ray_crosses_refuses_only_near_it() {
    let lemon = topo::transform_rigid(
        &sweep::test_support::revolved_about_y(
            vec![(Point2::new(0.0, -1.0), 0.4), (Point2::new(0.0, 1.0), 0.0)],
            sweep::Revolution::Full,
            tol(),
        ),
        &geom_core::RigidMotion::translation(Vec3::new(6.0, 0.0, 0.0)).unwrap(),
    )
    .unwrap();
    let ball = ball_poled_z_at(1.0, Vec3::new(0.0, 0.0, 0.0), tol());
    let (ball, lemon) = (at_rest(&ball, tol()), at_rest(&lemon, tol()));
    for (first, second) in [(&ball, &lemon), (&lemon, &ball)] {
        let BooleanResult::Body(both) = topo::union(first, second, tol()).unwrap() else {
            panic!("two lumps");
        };
        for (p, want) in [
            ([0.1, 0.2, 0.3], C::In),
            ([-0.6, 0.5, -0.2], C::In),
            ([0.0, 0.0, 1.5], C::Out),
            ([-2.0, 0.3, 0.1], C::Out),
        ] {
            let q = Point3::from_array(p);
            let (every, near) = point_in_solid_both_ways(&both.body, &[q], band(), tol())
                .pop()
                .unwrap();
            assert_eq!(every, Ok(want), "every face, at {p:?}");
            assert_eq!(near, Ok(want), "at {p:?}");
        }
        let inside = Point3::new(6.0, 0.0, 0.1);
        let (every, near) = point_in_solid_both_ways(&both.body, &[inside], band(), tol())
            .pop()
            .unwrap();
        assert!(every.is_err() && near.is_err(), "{every:?} {near:?}");
    }
    let slab = topo::test_support::brick::<f64>((-9.0, 8.0), (-2.0, 2.0), (-2.0, 2.0), tol());
    let BooleanResult::Body(hollow) = subtract(&at_rest(&slab, tol()), &lemon, tol()).unwrap()
    else {
        panic!("the slab is left");
    };
    assert_eq!(hollow.body.solids().count(), 1, "one solid");
    let q = Point3::new(-7.0, 0.3, 0.1);
    let (every, near) = point_in_solid_both_ways(&hollow.body, &[q], band(), tol())
        .pop()
        .unwrap();
    assert!(
        matches!(every, Err(PointInSolidError::KindUnsupported { .. })),
        "the premise: {every:?}"
    );
    assert_eq!(near, Ok(C::In));
}

/// **A point past every face is outside though every ray from it meets a
/// face no ray crosses**: three slim lemons, each lying across one of the
/// planes of the axes, so that their boxes between them stand in the way
/// of every fixed direction, which none points wholly away from. Where
/// the rays refuse, the point's place past the hull of the faces answers.
#[test]
fn a_point_past_every_face_is_outside_where_every_ray_meets_a_lemon() {
    let half = 5.0;
    let lemon = sweep::test_support::revolved_about_y(
        vec![
            (Point2::new(0.0, -half), 0.04),
            (Point2::new(0.0, half), 0.0),
        ],
        sweep::Revolution::Full,
        tol(),
    );
    let turned = |axis, by| geom_core::RigidMotion::rotation(axis, by).unwrap();
    let eighth = std::f64::consts::FRAC_PI_4;
    let (x, y, z) = (
        UnitVec3::exact_x(),
        UnitVec3::exact_y(),
        UnitVec3::exact_z(),
    );
    let quarter = turned(z, 2.0 * eighth);
    let gap = 0.3;
    // Lemon by lemon, the ends round one way, so that they balance about
    // the direction the hull is read along.
    let lying = [
        ([1.0, 1.0, gap], turned(z, eighth)),
        ([gap, 1.7, 1.7], turned(x, 3.0 * eighth)),
        (
            [2.4, gap, 2.4],
            turned(y, -3.0 * eighth).compose(quarter).unwrap(),
        ),
    ]
    .map(|(at, turn)| {
        let pose = turn.translated(Vec3::from_array(at)).unwrap();
        topo::transform_rigid(&lemon, &pose).unwrap()
    });
    let mut three = lying[0].clone();
    topo::graft_disjoint(&mut three, &lying[1]).unwrap();
    topo::graft_disjoint(&mut three, &lying[2]).unwrap();
    let q = Point3::new(0.0, 0.0, 0.0);
    let read = point_in_solid_both_ways(&three, &[q], band(), tol()).remove(0);
    assert_eq!(read, (Ok(C::Out), Ok(C::Out)));
}
