//! **An edge lying in a face is parted whichever edge was parted before it.**
//! Where two edges of a result lie in one face, the first parting divides the
//! face, and one half keeps its key: which one, the order of the join's
//! segments decides. The second edge is read by the records that name it, so
//! they have to name the half that holds it (`topo`'s
//! `boolean::slit::over_parting`). And where an edge's end rests inside an edge
//! of the face's boundary, that edge can lie in another face itself, and its
//! record goes to the piece that lies there.
//!
//! Each result is held to a volume that adds up with the other operation's, and
//! to one body in every turn of its own join's list, and of each earlier
//! step's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{shape, tol};
use geom_core::{Point2, Vec3};
use sweep::test_support::{finished, prism_at};
use topo::test_support as fixtures;
use topo::{AtRestBody, BooleanOp, BooleanResult, join_segments_in_order};

type Solid = AtRestBody<f64>;
type At = (f64, f64);

/// Corners, with the bulge of the first side.
type Outline<'a> = (&'a [At], f64);

fn upright((corners, bulge): Outline<'_>, z: At) -> Solid {
    let sides = corners
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| (Point2::new(x, y), if i == 0 { bulge } else { 0.0 }))
        .collect();
    finished("a prism", prism_at(sides, z.0, z.1 - z.0, tol()), tol())
}

fn square((x, y): At, side: f64) -> [At; 4] {
    [(x, y), (x + side, y), (x + side, y + side), (x, y + side)]
}

fn try_op(op: BooleanOp, a: &Solid, b: &Solid) -> Result<topo::BooleanBody<f64>, String> {
    match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(built)) => Ok(built),
        other => Err(format!("{op:?}: {other:?}")),
    }
}

/// `op`, its join's list of `n` segments turned by `by`.
fn turned(
    op: BooleanOp,
    (a, b): (&Solid, &Solid),
    (n, by): (usize, usize),
) -> topo::BooleanBody<f64> {
    join_segments_in_order(Some((0..n).map(|i| (i + by) % n).collect()));
    let built = try_op(op, a, b);
    join_segments_in_order(None);
    built.unwrap_or_else(|e| panic!("turned by {by}: {e}"))
}

/// How many segments `op`'s join has.
fn segments(op: BooleanOp, (a, b): (&Solid, &Solid)) -> usize {
    let sites = fixtures::boolean_segment_sites(op, a, b, tol()).unwrap();
    sites.map_or(0, |(_, sites)| sites.len())
}

fn volume(body: &Solid) -> f64 {
    fixtures::pinned_volume("the solid", body, tol()).volume
}

/// `op` is one body in every turn of its list; how many segments its list has.
fn one_body(op: BooleanOp, pair: (&Solid, &Solid)) -> usize {
    let first = shape(&try_op(op, pair.0, pair.1).unwrap());
    let n = segments(op, pair);
    for by in 1..n {
        assert_eq!(shape(&turned(op, pair, (n, by))), first, "{op:?} by {by}");
    }
    n
}

/// `a ∩ b` builds either way round, and with `a ∖ b` makes up `a`.
fn adds_up(a: &Solid, b: &Solid, what: &str) {
    let part = |op, x: &Solid, y: &Solid| {
        volume(
            &try_op(op, x, y)
                .unwrap_or_else(|e| panic!("{what}: {e}"))
                .body,
        )
    };
    let (common, back) = (
        part(BooleanOp::Intersect, a, b),
        part(BooleanOp::Intersect, b, a),
    );
    let rest = part(BooleanOp::Subtract, a, b);
    assert!((common - back).abs() < 1e-9, "{what}: {common} and {back}");
    let whole = volume(a);
    assert!(
        (common + rest - whole).abs() < 1e-9,
        "{what}: {common} + {rest} is not {whole}"
    );
}

/// A square plate less upright holes, cut one at a time.
struct Plate<'a> {
    at: At,
    side: f64,
    z: At,
    holes: &'a [Outline<'a>],
}

impl Plate<'_> {
    /// The plate as drawn.
    fn cut(&self) -> Solid {
        let whole = upright((&square(self.at, self.side), 0.0), self.z);
        self.holes.iter().fold(whole, |plate, &hole| {
            let tool = upright(hole, (-2.0, 5.0));
            try_op(BooleanOp::Subtract, &plate, &tool).unwrap().body
        })
    }

    /// The plate as drawn, and once for each turn of each cut's join, the cuts
    /// after it as drawn.
    fn cut_every_way(&self) -> (Solid, Vec<Solid>) {
        let mut drawn = upright((&square(self.at, self.side), 0.0), self.z);
        let mut others = Vec::new();
        let less =
            |plate: &Solid, tool: &Solid| try_op(BooleanOp::Subtract, plate, tool).unwrap().body;
        for &hole in self.holes {
            let tool = upright(hole, (-2.0, 5.0));
            others = others.iter().map(|plate| less(plate, &tool)).collect();
            let pair = (&drawn, &tool);
            let n = segments(BooleanOp::Subtract, pair);
            others.extend((1..n).map(|by| turned(BooleanOp::Subtract, pair, (n, by)).body));
            drawn = less(&drawn, &tool);
        }
        (drawn, others)
    }
}

/// The common part of two plates adds up, and is one body in every turn of its
/// own join and of each plate's cuts.
fn meet(a: &Plate<'_>, b: &Plate<'_>) {
    let ((first, firsts), (second, seconds)) = (a.cut_every_way(), b.cut_every_way());
    adds_up(&first, &second, "the plates");
    for pair in [(&first, &second), (&second, &first)] {
        assert!(one_body(BooleanOp::Intersect, pair) > 1, "nothing to turn");
    }
    let common = |a: &Solid, b: &Solid| {
        [(a, b), (b, a)].map(|(a, b)| shape(&try_op(BooleanOp::Intersect, a, b).unwrap()))
    };
    let drawn = common(&first, &second);
    for other in &firsts {
        assert_eq!(common(other, &second), drawn, "a cut of the first turned");
    }
    for other in &seconds {
        assert_eq!(common(&first, other), drawn, "a cut of the second turned");
    }
}

/// **Two holes that touch a plate's side at a corner each**: a square, and a
/// wider plate around it whose two triangular holes stand on the square's side
/// `y = 0`. Their common part is the square less the holes, and two of its
/// edges lie in that side.
const TWO_HOLES: [Plate<'static>; 2] = [
    Plate {
        at: (0.0, 0.0),
        side: 4.0,
        z: (0.0, 1.0),
        holes: &[],
    },
    Plate {
        at: (-1.0, -1.0),
        side: 6.0,
        z: (0.0, 1.0),
        holes: &[
            (&[(1.0, 0.0), (1.5, 1.0), (0.5, 1.0)], 0.0),
            (&[(2.5, 0.0), (3.0, 1.0), (2.0, 1.0)], 0.0),
        ],
    },
];

/// The common part of [`TWO_HOLES`] builds from either end of the join's list,
/// either way round.
///
/// Red where the second edge is read by the record it had before the first
/// parting: `EdgeInFace`, where the key is left on the other half.
#[test]
fn two_holes_on_a_plates_side_are_cut_whichever_comes_first() {
    let [a, b] = TWO_HOLES.map(|plate| plate.cut());
    for pair in [(&a, &b), (&b, &a)] {
        let n = segments(BooleanOp::Intersect, pair);
        for by in [0, 1] {
            let common = turned(BooleanOp::Intersect, pair, (n, by)).body;
            assert!((volume(&common) - 15.0).abs() < 1e-9, "turned by {by}");
        }
    }
}

/// [`TWO_HOLES`] in every turn of each step's list.
#[test]
fn two_holes_on_a_plates_side_are_cut_in_every_order() {
    let [a, b] = &TWO_HOLES;
    meet(a, b);
}

/// **A block with two grooves from below, trimmed to the height of their
/// apexes**, is cut into three pieces of top, whichever corner its profile
/// starts at. Both apexes lie in the trim's face.
#[test]
fn a_block_with_two_grooves_is_trimmed_to_their_apexes() {
    let block = [
        (0.0, 0.0),
        (0.8, 0.0),
        (1.0, 1.0),
        (1.2, 0.0),
        (2.8, 0.0),
        (3.0, 1.0),
        (3.2, 0.0),
        (5.0, 0.0),
        (5.0, 1.5),
        (0.0, 1.5),
    ];
    let trim = upright(
        (&[(-2.0, 1.0), (8.0, 1.0), (8.0, 3.0), (-2.0, 3.0)], 0.0),
        (-1.0, 3.0),
    );
    for first in 0..block.len() {
        let mut drawn = block;
        drawn.rotate_left(first);
        let cut = try_op(
            BooleanOp::Subtract,
            &upright((&drawn, 0.0), (0.0, 2.0)),
            &trim,
        );
        let cut = cut
            .unwrap_or_else(|e| panic!("from corner {first}: {e}"))
            .body;
        // Five by two, one high, less two grooves of 0.2 by one.
        assert!((volume(&cut) - 9.2).abs() < 1e-9, "from corner {first}");
        let at_trim = |v| {
            let point = cut.get_vertex(v).unwrap().point;
            (cut.get_point(point).unwrap().y - 1.0).abs() < 1e-9
        };
        let tops = cut
            .faces()
            .filter(|(_, f)| cut.loop_vertices(f.outer).unwrap().into_iter().all(at_trim))
            .count();
        assert_eq!(tops, 3, "from corner {first}");
    }
}

// The review's plates that refused in one order, untilted, by their seeds in its
// generator's `holes`.

#[test]
fn plates_139_meet_in_every_order() {
    let (a, b) = (
        Plate {
            at: (0.0, 1.0),
            side: 4.0,
            z: (0.0, 1.0),
            holes: &[(&[(2.0, 3.25), (2.25, 3.5), (2.0, 3.75), (1.75, 3.5)], -0.1)],
        },
        Plate {
            at: (1.0, 0.0),
            side: 3.0,
            z: (0.5, 1.5),
            holes: &[(&[(1.5, 1.0), (2.5, 1.0), (1.5, 2.0)], -0.1)],
        },
    );
    meet(&a, &b);
}

#[test]
fn plates_210_meet_in_every_order() {
    let (a, b) = (
        Plate {
            at: (0.0, 0.5),
            side: 4.0,
            z: (0.0, 1.0),
            holes: &[
                (&[(0.5, 2.0), (1.5, 2.0), (1.5, 3.0), (0.5, 3.0)], 0.0),
                (&[(1.5, 1.0), (2.0, 1.25), (1.75, 1.5)], -0.1),
                (&[(2.5, 1.0), (3.0, 1.25), (2.75, 1.5)], 0.0),
            ],
        },
        Plate {
            at: (0.0, 1.0),
            side: 4.0,
            z: (0.5, 1.0),
            holes: &[
                (&[(2.0, 2.0), (3.0, 2.0), (3.0, 3.0), (2.0, 3.0)], 0.12),
                (&[(1.0, 2.0), (1.5, 2.0), (1.0, 2.5)], 0.0),
            ],
        },
    );
    meet(&a, &b);
}

#[test]
fn plates_759_meet_in_every_order() {
    let (a, b) = (
        Plate {
            at: (1.0, 1.0),
            side: 3.0,
            z: (0.0, 1.0),
            holes: &[
                (&[(2.5, 2.0), (3.0, 2.0), (2.5, 2.5)], -0.1),
                (&[(3.5, 2.0), (4.5, 2.0), (3.5, 3.0)], 0.0),
            ],
        },
        Plate {
            at: (1.0, 0.0),
            side: 4.0,
            z: (0.0, 2.0),
            holes: &[
                (&[(2.0, 1.0), (2.5, 1.0), (2.0, 1.5)], -0.1),
                (&[(1.5, 2.0), (2.0, 2.0), (2.0, 2.5), (1.5, 2.5)], 0.12),
            ],
        },
    );
    meet(&a, &b);
}

#[test]
fn plates_5015_meet_in_every_order() {
    let (a, b) = (
        Plate {
            at: (0.5, 0.5),
            side: 4.0,
            z: (0.0, 1.0),
            holes: &[
                (&[(2.0, 1.0), (3.0, 1.0), (2.0, 2.0)], -0.1),
                (&[(2.5, 1.5), (3.5, 2.0), (3.0, 2.5)], 0.12),
                (&[(2.5, 1.0), (3.0, 1.5), (2.5, 2.0), (2.0, 1.5)], -0.1),
            ],
        },
        Plate {
            at: (1.0, 1.0),
            side: 4.0,
            z: (0.0, 1.0),
            holes: &[(&[(3.5, 1.5), (4.5, 1.5), (4.5, 2.5), (3.5, 2.5)], -0.1)],
        },
    );
    meet(&a, &b);
}

/// **A plate cut by a hole that touches its side from within**, `corners` 171's:
/// the cut itself leaves two edges in the side.
#[test]
fn a_plate_cut_at_two_corners_on_its_side_is_one_body_in_every_order() {
    let plate = upright((&square((0.0, 0.0), 4.0), 0.0), (0.5, 1.5));
    let hole = upright((&[(0.0, 1.5), (0.0, 1.0), (1.0, 1.0)], -0.1), (-1.0, 4.0));
    assert!(one_body(BooleanOp::Subtract, (&plate, &hole)) > 1);
    adds_up(&plate, &hole, "the plate");
}

/// A slab eight by eight and `height` high, turned about `axis` by `angle` and
/// moved to stand on `at`.
fn tilted(height: f64, (axis, angle): (Vec3<f64>, f64), at: Vec3<f64>) -> Solid {
    let slab = fixtures::brick::<f64>((-4.0, 4.0), (-4.0, 4.0), (0.0, height), tol());
    let turn = geom_core::test_support::rigid(
        &geom_core::Affine3::rotation_about_axis(geom_core::Point3::origin(), axis, angle),
        tol(),
    );
    let there = geom_core::RigidMotion::translation(at).unwrap();
    let slab = topo::transform_rigid(&finished("a slab", slab, tol()), &turn).unwrap();
    let slab = topo::transform_rigid(&finished("a slab", slab, tol()), &there).unwrap();
    finished("a slab", slab, tol())
}

/// `slab ∖ lump` is one body in every turn of its list, and adds up.
fn slab_less(slab: &Solid, lump: &Solid) {
    assert!(one_body(BooleanOp::Subtract, (slab, lump)) > 1);
    adds_up(slab, lump, "the slab");
}

/// **An edge whose end rests on a boundary edge that lies in another face**: a
/// slab turned about a corner of the lump, whose face so holds an edge of the
/// lump, with another edge of it standing on that one's middle. The two of the
/// review's `tilt` 1067 and 5158.
///
/// Red where the boundary edge's own record is refused and not read on its two
/// pieces: `EdgeInFace`, `Unplaced`, in the turns that come to the standing edge
/// first.
#[test]
fn an_edge_standing_on_an_edge_that_lies_in_a_face_is_parted_in_every_order() {
    let prism = |corners: &[At], top| upright((corners, 0.0), (0.0, top));
    let unite = |a: &Solid, b: &Solid| try_op(BooleanOp::Union, a, b).unwrap().body;

    let wedge = prism(&[(2.0, 0.5), (1.5, 1.0), (1.5, 0.5)], 1.5);
    let block = prism(&[(1.0, 1.0), (2.0, 1.0), (2.0, 1.5), (1.0, 1.5)], 1.0);
    let quarter = core::f64::consts::FRAC_PI_4;
    let leaning = tilted(4.0, (Vec3::unit_x(), quarter), Vec3::new(1.0, 1.0, 1.0));
    let lump = unite(&unite(&wedge, &block), &leaning);
    let slab = tilted(
        0.3,
        (Vec3::unit_x(), 0.5_f64.atan()),
        Vec3::new(2.0, 1.5, 1.0),
    );
    slab_less(&slab, &lump);

    let lump = unite(
        &prism(&[(0.5, 0.5), (0.0, 1.5), (0.0, 0.5)], 1.5),
        &prism(&[(1.0, 0.0), (0.5, 1.0), (0.5, 0.0)], 1.5),
    );
    let slab = tilted(
        0.3,
        (Vec3::unit_y(), 0.5_f64.atan()),
        Vec3::new(0.5, 1.0, 0.0),
    );
    slab_less(&slab, &lump);
}
