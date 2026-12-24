//! **A vertex on the axis, and a slit's two sides, a box against its
//! members** ([`super::meets_axis`], [`super::sides_turn`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{meets_axis, sides_turn};
use crate::Body;
use crate::entity::HalfEdgeKey;
use crate::props::AtRestPolicy;
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

#[test]
fn a_vertex_on_the_axis_records_what_every_member_records() {
    fn read<T: Decide>(p: T, levers: &[(f64, f64)]) -> Option<bool> {
        let levers: Vec<T> = levers
            .iter()
            .map(|&(c, k)| (T::from_f64(c) + T::from_f64(k) * p).abs())
            .collect();
        meets_axis(&levers, band()).ok()
    }
    let mut draw = Draw(0x1050_5001);
    let mut tally = Tally::default();
    for _ in 0..12_000 {
        let n = draw.pick(&[2usize, 3]);
        let levers: Vec<(f64, f64)> = (0..n)
            .map(|_| (draw.near(Tol::witness()), draw.pick(&[0.0, 0.0, 1.0, -1.0])))
            .collect();
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| read(p, &levers),
            |p| read(p, &levers),
            || format!("{levers:?} ±{half:e}"),
        );
    }
    eprintln!("meets_axis: {tally:?}");
    tally.holds("meets_axis", 1000);
}

/// A side: a rim of the drum, once round, or one of a body's straight edges
/// out and back.
#[derive(Clone, Copy, Debug)]
enum Side {
    Rim(usize),
    Strut(usize),
}

/// A body's rims, by one half-edge, and its straight edges along `z`, by
/// their two.
fn walks<T: Decide>(body: &Body<T>) -> (Vec<HalfEdgeKey>, Vec<[HalfEdgeKey; 2]>) {
    let mut rims = Vec::new();
    let mut strut = Vec::new();
    for (key, edge) in body.edges() {
        let live = body.proven_edge(key);
        let round = live
            .certified()
            .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Circle(_)));
        if round {
            rims.push(edge.he_plus);
        } else if along_z(body, edge) {
            strut.push([edge.he_plus, edge.he_minus]);
        }
    }
    (rims, strut)
}

fn along_z<T: Decide>(body: &Body<T>, edge: &crate::Edge) -> bool {
    let x_y = |he| {
        let start = body.get_half_edge(he).unwrap().start;
        let at = body
            .get_point(body.get_vertex(start).unwrap().point)
            .unwrap();
        [at.x, at.y].map(|c| c.lo())
    };
    x_y(edge.he_plus) == x_y(edge.he_minus)
}

fn read<T: Decide + AtRestPolicy>(
    p: T,
    body: &Body<T>,
    sides: [Side; 2],
    (lean, k): (f64, f64),
) -> Option<String> {
    let (rims, strut) = walks(body);
    let of = |side| match side {
        Side::Rim(k) => vec![rims[k]],
        Side::Strut(k) => strut[k].to_vec(),
    };
    let (one, two) = (of(sides[0]), of(sides[1]));
    // The axis stood off the drum's, by its radius on the strut.
    let at = T::from_f64(lean) + T::from_f64(k) * p;
    let chart = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(at, T::zero(), T::zero()),
            Vec3::unit_z().map(T::from_f64),
            Vec3::unit_x().map(T::from_f64),
        ),
        radius: geom::Radius::fixture(T::one(), Tol::witness()),
    };
    sides_turn(&chart, body, [&one, &two], band())
        .ok()
        .map(|turn| format!("{turn:?}"))
}

/// **A slit's turn and a group's nappe that change turn a
/// verdict** ([`geom_core::test_support::first_parting`]).
#[test]
fn a_change_of_answer_is_a_turn() {
    use super::Turn;
    use geom_core::test_support::first_parting;
    assert_eq!(
        first_parting(&[Turn::Once, Turn::Back, Turn::MeetsAxis]),
        None
    );
    assert_eq!(
        first_parting(&[crate::Nappe::Opening, crate::Nappe::Mirror]),
        None
    );
}

#[test]
fn a_slits_sides_record_what_every_member_records() {
    fn bodies<T: Decide + AtRestPolicy>() -> [Body<T>; 2] {
        let (tol, unit) = (Tol::witness(), (0.0, 1.0));
        [
            crate::test_support_fixtures::seamed_drum::<T>(1.0, 1.0, tol),
            crate::test_support_fixtures::brick::<T>(unit, unit, unit, tol),
        ]
    }
    let (f, i) = (bodies::<f64>(), bodies::<Interval>());
    let mut draw = Draw(0x1050_5002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..3_000 {
        // The drum's two rims and its strut, or two of a brick's four.
        let on = draw.pick(&[0usize, 1, 1]);
        let sides = [(); 2].map(|()| {
            if on == 0 {
                draw.pick(&[Side::Rim(0), Side::Rim(1), Side::Strut(0)])
            } else {
                Side::Strut(draw.pick(&[0, 1, 2, 3]))
            }
        });
        let lean = draw.pick(&[0.0, 0.5, 1.0, 1.0]) + draw.near(Tol::witness());
        let pose = (lean, draw.pick(&[0.0, 1.0, -1.0]));
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| {
                let got = read(p, &i[on], sides, pose);
                *said.entry(got.clone()).or_insert(0) += 1;
                got
            },
            |p| read(p, &f[on], sides, pose),
            || format!("{on} {sides:?} {pose:?} ±{half:e}"),
        );
    }
    eprintln!("sides_turn: {said:?} {tally:?}");
    tally.holds("sides_turn", 300);
}
