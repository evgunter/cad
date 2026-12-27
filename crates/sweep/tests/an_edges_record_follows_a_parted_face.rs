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
//! to one body in every turn of its own join's list, both ways, and of each
//! earlier step's.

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

/// `op` with its join's list turned by `by`, and run back where `back`.
fn turned(op: BooleanOp, (a, b): (&Solid, &Solid), (by, back): (usize, bool)) -> Solid {
    let n = segments(op, (a, b));
    let mut order: Vec<usize> = (0..n).map(|i| (i + by) % n).collect();
    if back {
        order.reverse();
    }
    join_segments_in_order(Some(order));
    let built = try_op(op, a, b);
    join_segments_in_order(None);
    built
        .unwrap_or_else(|e| panic!("turned by {by}, back {back}: {e}"))
        .body
}

/// How many segments `op`'s join has.
fn segments(op: BooleanOp, (a, b): (&Solid, &Solid)) -> usize {
    let sites = fixtures::boolean_segment_sites(op, a, b, tol()).unwrap();
    sites.map_or(0, |(_, sites)| sites.len())
}

fn volume(body: &Solid) -> f64 {
    fixtures::pinned_volume("the solid", body, tol()).volume
}

/// `op` is one body in every turn of its list, both ways; how many segments
/// its list has.
fn one_body(op: BooleanOp, pair: (&Solid, &Solid)) -> usize {
    let first = shape(&try_op(op, pair.0, pair.1).unwrap());
    let n = segments(op, pair);
    for by in 0..n {
        for back in [false, true] {
            let mut order: Vec<usize> = (0..n).map(|i| (i + by) % n).collect();
            if back {
                order.reverse();
            }
            join_segments_in_order(Some(order));
            let built = try_op(op, pair.0, pair.1);
            join_segments_in_order(None);
            let built = built.unwrap_or_else(|e| panic!("turned by {by}, back {back}: {e}"));
            assert_eq!(shape(&built), first, "{op:?} turned by {by}, back {back}");
        }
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
    /// The plate, the join of cut `step.0` turned by `step.1`.
    fn cut(&self, step: Option<(usize, usize)>) -> Solid {
        let mut plate = upright((&square(self.at, self.side), 0.0), self.z);
        for (i, &hole) in self.holes.iter().enumerate() {
            let tool = upright(hole, (-2.0, 5.0));
            let by = step.filter(|&(at, _)| at == i).map_or(0, |(_, by)| by);
            plate = turned(BooleanOp::Subtract, (&plate, &tool), (by, false));
        }
        plate
    }

    /// Each cut, and each turn of its join's list.
    fn steps(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut plate = upright((&square(self.at, self.side), 0.0), self.z);
        for (i, &hole) in self.holes.iter().enumerate() {
            let tool = upright(hole, (-2.0, 5.0));
            let n = segments(BooleanOp::Subtract, (&plate, &tool));
            out.extend((1..n).map(|by| (i, by)));
            plate = turned(BooleanOp::Subtract, (&plate, &tool), (0, false));
        }
        out
    }
}

/// The common part of two plates adds up, and is one body in every turn of its
/// own join and of each plate's cuts.
fn meet(a: &Plate<'_>, b: &Plate<'_>) {
    let (first, second) = (a.cut(None), b.cut(None));
    adds_up(&first, &second, "the plates");
    let ways = |a: &Solid, b: &Solid, what: &str| {
        [(a, b), (b, a)].map(|(a, b)| {
            let built = try_op(BooleanOp::Intersect, a, b);
            shape(&built.unwrap_or_else(|e| panic!("{what}: {e}")))
        })
    };
    let drawn = ways(&first, &second, "as drawn");
    for pair in [(&first, &second), (&second, &first)] {
        assert!(one_body(BooleanOp::Intersect, pair) > 1, "nothing to turn");
    }
    for step in a.steps() {
        let what = format!("a's cut {step:?}");
        assert_eq!(ways(&a.cut(Some(step)), &second, &what), drawn, "{what}");
    }
    for step in b.steps() {
        let what = format!("b's cut {step:?}");
        assert_eq!(ways(&first, &b.cut(Some(step)), &what), drawn, "{what}");
    }
}

/// **A hole that touches a plate's side at two corners**: one plate's side is
/// the line `y = 1`, and the other's hole has two corners on it and a third
/// past it, so of their common part's edges two lie in that side.
///
/// Red where the second edge is read by the record it had before the first
/// parting: `EdgeInFace`, in the turns that leave the key on the other half.
#[test]
fn two_edges_in_one_side_are_parted_in_every_order() {
    let hole = [(1.5, 1.0), (2.0, 0.75), (2.5, 1.0), (1.5, 2.0)];
    let a = Plate {
        at: (0.0, 1.0),
        side: 4.0,
        z: (0.0, 1.0),
        holes: &[],
    };
    let b = Plate {
        at: (1.0, 0.0),
        side: 3.0,
        z: (0.5, 1.5),
        holes: &[(&hole, 0.0)],
    };
    meet(&a, &b);
    let common = try_op(BooleanOp::Intersect, &a.cut(None), &b.cut(None)).unwrap();
    // Three by two, less the triangle past the side, half a unit high.
    assert!((volume(&common.body) - 2.75).abs() < 1e-9);
}

/// **The review's plates that refused in one order**, `holes` 139, 210, 759 and
/// 5015 of its generator, untilted.
#[test]
fn plates_with_holes_on_one_grid_meet_in_every_order() {
    let documents = [
        (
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
        ),
        (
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
        ),
        (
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
        ),
        (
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
        ),
    ];
    for (a, b) in &documents {
        meet(a, b);
    }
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
