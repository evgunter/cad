//! **Which side of a division a ring that it does not cross lies on, a box
//! against its members** ([`crate::loop_side::side_of_a_loop_the_division_does_not_cross`]),
//! by both its readers' readings of a vertex: in the loop of a run, and in the
//! face that a cut made.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Tol};

use crate::loop_side::side_of_a_loop_the_division_does_not_cross;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism_z};
use crate::{Body, FaceKey, VertexKey};

/// How far each of a ring's vertices stands off the division, and where along
/// it.
type Ring = Vec<(f64, Off)>;

/// The side of a ring whose vertices stand at `at`, each read by `rung`.
fn side<T: Decide, E>(
    name: impl geom_core::decision::Names,
    at: impl Iterator<Item = Point3<T>>,
    mut rung: impl FnMut(Point3<T>) -> geom_core::ladder::Rung<Result<bool, E>, E>,
) -> Option<Option<bool>> {
    let mut keys = slotmap::SlotMap::<VertexKey, Point3<T>>::with_key();
    let ring: Vec<_> = at.map(|p| keys.insert(p)).collect();
    side_of_a_loop_the_division_does_not_cross(name, ring, |v| rung(keys[v])).ok()
}

/// Rings to one side of the division, as `read` finds them over a box and at
/// its members.
fn run(
    site: &str,
    seed: u64,
    over: impl Fn(Interval, &Ring) -> Option<Option<bool>>,
    point: impl Fn(f64, &Ring) -> Option<Option<bool>>,
) -> Tally {
    let tol = Tol::witness();
    let mut draw = Draw(seed);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..3_000 {
        // None reaches past the zero to the other side: the ring does not cross
        // the division.
        let eps = tol.eps();
        let sign = draw.pick(&[-1.0, 1.0]);
        let ring: Ring = (0..draw.pick(&[1usize, 2, 3]))
            .map(|_| {
                let by = [0.0, 0.5, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0].map(|n| n * eps);
                let near = draw.pick(&by);
                let by = draw.pick(&[near, near, near, 0.2]);
                let along = draw.pick(&[0.3, 0.5, 0.8]);
                (along, (0.0, sign * by, draw.pick(&[0.0, 1.0, -1.0])))
            })
            .collect();
        let half = draw.pick(&[0.01, 0.1, 0.3]) * eps;
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = over(p, &ring);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| point(p, &ring),
            || format!("{ring:?} ±{half:e}"),
        );
    }
    eprintln!("{site}: {said:?} {tally:?}");
    tally
}

fn block<T: AtRestPolicy>() -> (Body<T>, FaceKey) {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let block = prism_z::<T>(&square, 0.0, 1.0, Tol::witness());
    (block.body, block.top_face)
}

/// The points of `ring` by the block's side `y = 0`, inside its top where they
/// stand off it upward.
fn by_the_side<T: Decide>(p: T, ring: &Ring) -> impl Iterator<Item = Point3<T>> {
    (ring.iter()).map(move |&(along, by)| Point3::new(T::from_f64(along), off(p, by), T::one()))
}

#[test]
fn a_rings_side_of_a_run_records_what_every_member_records() {
    fn read<T: AtRestPolicy>(
        (body, top): &(Body<T>, FaceKey),
        p: T,
        ring: &Ring,
    ) -> Option<Option<bool>> {
        let run = body.get_face(*top).unwrap().outer;
        let plane = geom::Frame::new(
            Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        );
        let band = members::band(Tol::witness());
        side(crate::ChordJoinRead::RingSide, by_the_side(p, ring), |q| {
            crate::chord_join::side_rung(crate::containment::point_in_loop(
                body, run, plane, q, band,
            ))
        })
    }
    let (over, point) = (block::<Interval>(), block::<f64>());
    let tally = run(
        "a run",
        0x1125_4002,
        |p, ring| read(&over, p, ring),
        |p, ring| read(&point, p, ring),
    );
    tally.holds("ring_side", 800);
}

#[test]
fn a_rings_side_of_a_cut_records_what_every_member_records() {
    fn read<T: AtRestPolicy>(
        (body, new): &(Body<T>, FaceKey),
        ring: impl Iterator<Item = Point3<T>>,
    ) -> Option<Option<bool>> {
        let band = members::band(Tol::witness());
        side(crate::FateRead::RingSide, ring, |q| {
            super::ring_vertex_rung(body, *new, q, band)
        })
    }
    let (over, point) = (block::<Interval>(), block::<f64>());
    let tally = run(
        "a cut in a plane",
        0x1125_4003,
        |p, ring| read(&over, by_the_side(p, ring)),
        |p, ring| read(&point, by_the_side(p, ring)),
    );
    tally.holds("rehome, on a plane", 800);
    fn wall<T: AtRestPolicy>() -> (Body<T>, FaceKey) {
        let mut body = Body::<T>::new();
        let frame = CylFrame::canonical(1.0);
        let face = cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
        (body, face)
    }
    // By the wall's rim `z = 0`.
    fn by_the_rim<T: Decide>(p: T, ring: &Ring) -> impl Iterator<Item = Point3<T>> {
        (ring.iter()).map(move |&(along, by)| {
            let (sin, cos) = T::from_f64(along).sin_cos();
            Point3::new(cos, sin, off(p, by))
        })
    }
    let (over, point) = (wall::<Interval>(), wall::<f64>());
    let tally = run(
        "a cut in a wall",
        0x1125_4004,
        |p, ring| read(&over, by_the_rim(p, ring)),
        |p, ring| read(&point, by_the_rim(p, ring)),
    );
    tally.holds("rehome, on a wall", 800);
}

/// Review: rings clear of the division, or about it, whose vertices also stand
/// off the plane or the wall by places about the band. Counts, and claims
/// nothing: whether a ring's vertex can stand there is the callers' premise.
#[test]
#[ignore = "a measurement"]
fn review_a_ring_off_its_carrier() {
    type Lifted = Vec<(f64, f64, Off)>;
    fn draws(
        site: &str,
        over: impl Fn(Interval, &Lifted) -> Option<Option<bool>>,
        point: impl Fn(f64, &Lifted) -> Option<Option<bool>>,
    ) {
        let tol = Tol::witness();
        let mut draw = Draw(0x4_0001);
        let mut tally = Tally::default();
        for _ in 0..3_000 {
            let eps = tol.eps();
            let ring: Lifted = (0..draw.pick(&[2usize, 3]))
                .map(|_| {
                    let by = [0.0, 0.5, 0.97, 1.03, 5.0, 8.0, 9.95].map(|n| n * eps);
                    let k = draw.pick(&[0.0, 1.0, -1.0]);
                    (draw.pick(&[0.3, 0.5, 0.8]), 0.2, (0.0, draw.pick(&by), k))
                })
                .collect();
            let half = draw.pick(&[0.1, 0.3, 3.0, 12.0]) * eps;
            trial(
                &mut tally,
                (half, tol),
                |p| over(p, &ring),
                |p| {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| point(p, &ring)))
                        .unwrap_or(None)
                },
                || format!("{ring:?} ±{half:e}"),
            );
        }
        eprintln!("REVIEW {site}: {tally:#?}");
    }
    fn on<T: AtRestPolicy>(p: T, ring: &Lifted) -> impl Iterator<Item = Point3<T>> {
        ring.iter().map(move |&(along, by, lift)| {
            Point3::new(T::from_f64(along), T::from_f64(by), T::one() + off(p, lift))
        })
    }
    fn run_of<T: AtRestPolicy>(
        (body, top): &(Body<T>, FaceKey),
        p: T,
        ring: &Lifted,
    ) -> Option<Option<bool>> {
        let run = body.get_face(*top).unwrap().outer;
        let plane = geom::Frame::new(
            Point3::new(T::zero(), T::zero(), T::one()),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        );
        let band = members::band(Tol::witness());
        side(crate::ChordJoinRead::RingSide, on(p, ring), |q| {
            crate::chord_join::side_rung(crate::containment::point_in_loop(
                body, run, plane, q, band,
            ))
        })
    }
    fn cut_of<T: AtRestPolicy>(
        (body, top): &(Body<T>, FaceKey),
        p: T,
        ring: &Lifted,
    ) -> Option<Option<bool>> {
        let band = members::band(Tol::witness());
        side(crate::FateRead::RingSide, on(p, ring), |q| {
            super::ring_vertex_rung(body, *top, q, band)
        })
    }
    let (over, point) = (block::<Interval>(), block::<f64>());
    draws("a run", |p, r| run_of(&over, p, r), |p, r| run_of(&point, p, r));
    draws("a cut", |p, r| cut_of(&over, p, r), |p, r| cut_of(&point, p, r));
    fn wall<T: AtRestPolicy>() -> (Body<T>, FaceKey) {
        let mut body = Body::<T>::new();
        let frame = CylFrame::canonical(1.0);
        let face = cyl_wall_sheet(&mut body, frame, (0.0, 1.5), (0.0, 1.0), Tol::witness());
        (body, face)
    }
    fn wall_of<T: AtRestPolicy>(
        (body, face): &(Body<T>, FaceKey),
        p: T,
        ring: &Lifted,
    ) -> Option<Option<bool>> {
        let band = members::band(Tol::witness());
        let at = ring.iter().map(move |&(along, by, lift)| {
            let (sin, cos) = T::from_f64(along).sin_cos();
            let r = T::one() + off(p, lift);
            Point3::new(cos * r, sin * r, T::from_f64(by))
        });
        side(crate::FateRead::RingSide, at, |q| {
            super::ring_vertex_rung(body, *face, q, band)
        })
    }
    let (over, point) = (wall::<Interval>(), wall::<f64>());
    draws("a wall", |p, r| wall_of(&over, p, r), |p, r| wall_of(&point, p, r));
}
