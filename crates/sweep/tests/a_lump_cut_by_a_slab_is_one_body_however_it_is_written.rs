//! **A lump of wedges cut by a slab is one body, whichever wedge is united
//! first and whichever corner each profile starts at.** The slab's top is
//! coplanar with faces of the lump, and the copy of it that the result drops
//! is divided along the lump's edges (`topo::boolean::fate`). The wedges touch
//! along the line `y = 2, z = 1` and share few vertices on it, so a wedge's
//! corner can lie inside another's edge. The order of the cuts is that of the
//! lump's edges, which how it was written settles.
//!
//! Red where the cut asks a vertex it minted there which side of the new piece
//! it is on, and does not ask the chords that the vertex is for.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{prism, shape, tol};
use topo::{AtRestBody, BooleanResult};

/// A wedge: the triangle from the line to the points at two angles, in
/// degrees in the `(y, z)` plane, and distances, over a range of `x`.
type Wedge = ((f64, f64), (f64, f64), (f64, f64));

/// The lump's result less the slab, or common to both.
#[derive(Clone, Copy)]
enum Op {
    Less,
    Common,
}

fn united(wedges: &[Wedge], starts_at: usize) -> AtRestBody<f64> {
    let mut lump: Option<AtRestBody<f64>> = None;
    for &(a, b, x) in wedges {
        let at = |(angle, far): (f64, f64)| {
            let angle = angle.to_radians();
            (2.0 + far * angle.cos(), 1.0 + far * angle.sin())
        };
        let mut profile = [(2.0, 1.0), at(a), at(b)];
        profile.rotate_left(starts_at);
        let wedge = prism(&profile, x);
        lump = Some(match lump {
            None => wedge,
            Some(lump) => match topo::union(&lump, &wedge, tol()) {
                Ok(BooleanResult::Body(built)) => built.body,
                other => panic!("the pose: the wedges unite: {other:?}"),
            },
        });
    }
    lump.unwrap()
}

/// `wedges` cut by the slab however they are written, one body each time.
#[track_caller]
fn one_body(op: Op, wedges: &[Wedge]) {
    let slab = prism(
        &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
        (-1.0, 5.0),
    );
    let mut last_first = wedges.to_vec();
    last_first.reverse();
    let mut first = None;
    for (order, wedges) in [("in turn", wedges), ("last first", &last_first)] {
        for starts_at in 0..3 {
            let lump = united(wedges, starts_at);
            let built = match op {
                Op::Less => topo::subtract(&lump, &slab, tol()),
                Op::Common => topo::intersect(&lump, &slab, tol()),
            };
            let Ok(BooleanResult::Body(built)) = built else {
                panic!("{order}, from corner {starts_at}: {built:?}");
            };
            assert_eq!(
                topo::validate_pseudomanifold(&built.body, built.contacts(), tol()),
                Ok(()),
                "{order}, from corner {starts_at}"
            );
            let got = shape(&built);
            let first = first.get_or_insert_with(|| shape(&built));
            assert_eq!(&got, first, "{order}, from corner {starts_at}");
        }
    }
}

#[test]
fn four_wedges_less_a_slab_are_one_body_whatever_corner_they_start_at() {
    one_body(
        Op::Less,
        &[
            ((135.0, 0.587), (225.0, 0.298), (1.75, 2.625)),
            ((90.0, 0.518), (180.0, 0.267), (0.5, 1.875)),
            ((270.0, 0.395), (315.0, 0.703), (0.625, 0.75)),
            ((0.0, 0.397), (45.0, 0.815), (1.375, 2.875)),
        ],
    );
}

#[test]
fn three_wedges_common_with_a_slab_are_one_body_in_either_order() {
    one_body(
        Op::Common,
        &[
            ((180.0, 0.489), (225.0, 0.814), (0.625, 1.125)),
            ((270.0, 0.819), (0.0, 0.440), (0.75, 1.375)),
            ((0.0, 0.393), (90.0, 0.532), (0.25, 0.875)),
        ],
    );
}

#[test]
fn a_corner_inside_the_edge_of_a_wedge_cut_first_is_cut_from() {
    one_body(
        Op::Less,
        &[
            ((90.0, 0.821), (180.0, 0.431), (1.0, 1.875)),
            ((0.0, 0.348), (45.0, 0.390), (0.75, 1.5)),
            ((45.0, 0.398), (90.0, 0.378), (0.25, 0.875)),
            ((270.0, 0.507), (0.0, 0.383), (1.125, 2.0)),
        ],
    );
}

#[test]
fn five_wedges_less_a_slab_are_one_body_in_either_order() {
    one_body(
        Op::Less,
        &[
            ((0.0, 0.488), (45.0, 0.442), (0.0, 0.75)),
            ((180.0, 0.200), (270.0, 0.850), (2.0, 2.5)),
            ((315.0, 0.727), (45.0, 0.845), (1.5, 2.5)),
            ((45.0, 0.548), (90.0, 0.838), (1.5, 2.25)),
            ((135.0, 0.760), (180.0, 0.841), (0.25, 1.25)),
        ],
    );
}

/// **A plug with its corners inside the sides of a frame's hole is named
/// whole where a plate is taken from the two.** They touch the plate's top and
/// take nothing from it, so the result is the lump, whichever was united
/// first, and the plate's top is divided for the names alone: each of its
/// pieces under the plug and the frame is held by the face on it. The hole's
/// ring has every corner off the plug, and the plug every corner on the hole:
/// where the plug is a finished ring when the hole is cut, no chord is owed at
/// it and its own edges say its side.
///
/// Red where a ring's own edges are not asked: the two faces are then
/// [`topo::UncutFace`]s, and nothing names what holds them. Red too where a
/// ring goes to the other piece, whose point no piece or two then hold.
#[test]
fn a_plug_in_a_frames_hole_is_named_piece_by_piece() {
    let upright = |profile: &[(f64, f64)], z: (f64, f64)| {
        let body = topo::test_support::prism_z::<f64>(profile, z.0, z.1, tol()).body;
        sweep::test_support::finished("a prism", body, tol())
    };
    let square = |half: f64| [(half, 0.0), (0.0, half), (-half, 0.0), (0.0, -half)];
    let built = |of: Result<BooleanResult<f64>, _>| match of {
        Ok(BooleanResult::Body(built)) => built,
        other => panic!("{other:?}"),
    };
    let through = upright(&square(1.5), (0.0, 3.0));
    let frame = built(topo::subtract(
        &upright(&square(2.0), (1.0, 2.0)),
        &through,
        tol(),
    ))
    .body;
    let corner = 0.75;
    let plug = upright(
        &[
            (corner, corner),
            (-corner, corner),
            (-corner, -corner),
            (corner, -corner),
        ],
        (1.0, 2.0),
    );
    let plate = upright(
        &[(-3.0, -3.0), (3.0, -3.0), (3.0, 3.0), (-3.0, 3.0)],
        (0.0, 1.0),
    );
    let band = geom_core::Band::linear(tol()).unwrap();
    let mut first = None;
    for (which, a, b) in [
        ("the frame first", &frame, &plug),
        ("the plug first", &plug, &frame),
    ] {
        let lump = built(topo::union(a, b, tol())).body;
        let less = built(topo::subtract(&lump, &plate, tol()));
        assert_eq!(less.naming.uncut, [], "{which}");
        assert_eq!(less.naming.substituted.len(), 2, "{which}");
        // The plate as it was cut, which the lost pieces of its top stand in.
        let of_the_plate = |row: &&topo::DiscardRow| row.operand == topo::Operand::B;
        let cut = less
            .lost
            .of(less.naming.discards.iter().find(of_the_plate).unwrap());
        for (what, at) in [("plug", (0.0, 0.0)), ("frame", (0.9, 0.9))] {
            let at = geom_core::Point3::new(at.0, at.1, 1.0);
            let holds = |body: &topo::Body<f64>, face| {
                let read = topo::test_support::point_in_face(body, face, at, band);
                read.unwrap() == Some(true)
            };
            let pieces: Vec<_> = less
                .naming
                .substituted
                .iter()
                .filter(|row| holds(cut.body(), row.face))
                .collect();
            let [piece] = pieces[..] else {
                panic!("{which}: the piece under the {what}: {pieces:?}");
            };
            assert!(
                holds(&less.body, piece.by),
                "{which}: the {what}'s own face"
            );
        }
        let got = shape(&less);
        assert_eq!(&got, first.get_or_insert_with(|| shape(&less)), "{which}");
    }
}
