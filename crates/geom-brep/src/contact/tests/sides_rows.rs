//! Which way two faces leave their edge ([`decide_side`]), over pieces made by
//! hand.

use super::super::{
    Along, Bern, CoverPoint, Directions, Indeterminate, Leaving, ParamMap, Piece, Regular, Sides,
    decide_side,
};
use super::band;
use geom_core::test_support::fixture_lever;
use std::rc::Rc;

/// A first cut, the `piece`th, whose two charts' normals point one way or
/// opposite ways.
fn piece(piece: u32, held: bool, one_way: bool) -> Sides<f64> {
    let up = |z: f64| ([0.0, 0.0, z].map(Bern::constant), Some(Bern::constant(1.0)));
    Sides {
        from: CoverPoint {
            piece,
            num: 0,
            depth: 0,
        },
        held,
        run: Bern::constant(1.0),
        normals: [up(1.0), up(if one_way { 1.0 } else { -1.0 })],
        undivided: None,
    }
}

/// **A piece the edge may not hold shows no turn**: beside a piece that reads
/// the other way, one that the edge holds is a turn, and one that it may not
/// hold leaves the edge undecided.
#[test]
fn a_piece_the_edge_may_not_hold_shows_no_turn() {
    let read = |held| {
        let pieces = vec![piece(0, true, true), piece(1, held, false)];
        decide_side(pieces, fixture_lever(1.0), band())
    };
    let turned = read(true);
    assert!(matches!(turned, Ok(Leaving::Turns { .. })), "{turned:?}");
    let open = read(false);
    assert!(open.is_err(), "{open:?}");
}

/// The one piece of a chart that leaves an edge along x by `(1, y, 0)`, `y`
/// linear from `at_start` to 1, the edge's speed linear from `speed` to 1 and
/// each of its two rows' weights from `weight` to 1.
fn beside_a_plane(speed: f64, weight: f64, at_start: f64) -> Result<Sides<f64>, Indeterminate> {
    let zero = || Bern::constant(0.0);
    let run = Bern::of(vec![speed, 1.0]);
    let weight = Bern::of(vec![weight, 1.0]);
    let square = weight.times(&weight).unwrap();
    let normal = run
        .times(&Bern::of(vec![at_start, 1.0]))
        .and_then(|n| n.times(&square))
        .unwrap();
    let flat = || Bern::of(vec![0.0; 5]);
    let mut piece = Piece::first(
        0,
        ParamMap::Affine(0.0, 1.0),
        zero(),
        (Vec::new(), Vec::new()),
        Regular::ByConstruction,
    );
    piece.directions = Some(Rc::new(Directions {
        sine: zero(),
        tangent: [run, zero(), zero()],
        normals: [
            Along::Plane([0.0, 0.0, 1.0]),
            Along::chart(&[flat(), flat(), normal], [weight, square], 1.0, false),
        ],
    }));
    Sides::first(&piece, [true, true], band())
}

/// **What an end's normal is taken for zero at is a distance there**, whatever
/// the edge's speed and the chart's weight are at that end: a chart that leaves
/// the edge by a quarter keeps its end, one that comes to it is divided, and an
/// end where the edge has no speed has no distance and is undecided.
#[test]
fn an_end_is_zero_by_its_distance_there() {
    let degree = |got: Result<Sides<f64>, Indeterminate>| got.map(|s| s.normals[1].0[2].degree());
    for speed in [1.0, 1e-3, 1e-6, 1e-9, 1e-12] {
        for weight in [1.0, 1e-3, 1e-6] {
            let away = degree(beside_a_plane(speed, weight, -0.25));
            assert_eq!(away.unwrap(), 4, "speed {speed}, weight {weight}");
            let pole = degree(beside_a_plane(speed, weight, 0.0));
            assert_eq!(pole.unwrap(), 3, "speed {speed}, weight {weight}");
        }
    }
    let still = beside_a_plane(0.0, 1.0, -0.25);
    assert!(still.is_err(), "it has a normal there");
}

/// **How far a chart lies from the edge is bounded from below**: over a piece
/// where the edge's speed and the weights both grow, the bound is no more than the
/// distance where they are greatest.
#[test]
fn the_distance_from_the_edge_is_bounded_from_below() {
    let mut read = piece(0, true, true);
    read.run = Bern::of(vec![1.0, 4.0]);
    let zero = || Bern::constant(0.0);
    // At the far end `4 / (√4 · 4)`; at the start 4.
    let chart = || {
        (
            [zero(), zero(), Bern::constant(4.0)],
            Some(Bern::of(vec![1.0, 4.0])),
        )
    };
    read.normals = [chart(), chart()];
    let (leaves, _) = read.bounds().unwrap();
    assert!(0.0 < leaves && leaves <= 0.5, "{leaves}");
}
