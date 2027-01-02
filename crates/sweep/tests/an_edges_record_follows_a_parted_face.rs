//! **An edge lying in a face is parted whichever edge was parted before it.**
//! Where two edges of a result lie in one face, the first parting divides the
//! face, and one half keeps its key: which one, the order of the join's
//! segments decides. The second edge is read by the records that name it, so
//! they have to name the half that holds it (`topo`'s
//! `boolean::slit::over_parting`). And where an edge's end rests inside an edge
//! of the face's boundary, that edge can lie in another face itself, and its
//! record goes to the piece that lies there.
//!
//! Each result is held to its own records, by tier 3′, to a volume that adds up with the other
//! operation's, and to one body in every turn of its own join's list, and of
//! each earlier step's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::{contacts, shape, tol};
use geom_core::{Point2, Vec3};
use sweep::test_support::{extruded, finished, prism_at, sketch_from_axes};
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

/// The prism over `outline` of `(y, z)`, along `x` from `x.0` to `x.1`.
fn along_x(outline: &[At], x: At) -> Solid {
    let start = geom_core::Point3::new(x.0, 0.0, 0.0);
    let plane = sketch_from_axes(start, Vec3::unit_y(), Vec3::unit_z(), tol());
    let sides = outline.iter().map(|&(y, z)| (Point2::new(y, z), 0.0));
    let outline = profile::test_support::bulge_loop(sides.collect());
    let body = extruded(plane, vec![outline], x.1 - x.0, tol());
    finished("a prism along x", body, tol())
}

/// The prism [`along_x`] turned a quarter about `z`: along `y` over `outline` of
/// `(−x, z)`.
fn along_y(outline: &[At], y: At) -> Solid {
    let turn = geom_core::Affine3::rotation_about_axis(
        geom_core::Point3::origin(),
        Vec3::unit_z(),
        core::f64::consts::FRAC_PI_2,
    );
    let turn = geom_core::test_support::rigid(&turn, tol());
    let wedge = topo::transform_rigid(&along_x(outline, y), &turn).unwrap();
    finished("a prism along y", wedge, tol())
}

/// `op`, whose body's records name every contact it holds: tier 3′ finds none
/// without a record and no record without its contact. What it leaves open,
/// whether curved faces of two solids in reach of each other touch, is no
/// finding.
fn try_op(op: BooleanOp, a: &Solid, b: &Solid) -> Result<topo::BooleanBody<f64>, String> {
    match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(built)) => {
            let read = topo::validate_pseudomanifold(&built.body, built.contacts(), tol());
            let mut found = read.err().unwrap_or_default();
            found.retain(|e| !matches!(e, topo::ValidationError::CensusUndecidable { .. }));
            assert_eq!(found, [], "{op:?}: its own records");
            Ok(built)
        }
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

/// **Grooves whose apexes cross one edge of the trim's face are each parted**:
/// a block with two or three V-grooves from below, trimmed to the height of their
/// apexes over half its length. The step left at the end of the trim is one edge
/// that every apex crosses. Each apex is divided there and parts the face, so the
/// trimmed top is in one piece more than there are grooves, whichever is read
/// first.
///
/// Red where the second apex's record names the step's edge as it was before the
/// first divided it: `EdgeInFace`, `Unplaced`.
#[test]
fn grooves_across_the_end_of_a_trim_are_each_parted_in_every_order() {
    for grooves in [2_u8, 3] {
        let end = 2.0 * f64::from(grooves);
        let mut block = vec![(0.0, 0.0)];
        for at in (0..grooves).map(|k| 1.0 + 2.0 * f64::from(k)) {
            block.extend([(at - 0.2, 0.0), (at, 1.0), (at + 0.2, 0.0)]);
        }
        block.extend([(end, 0.0), (end, 1.5), (0.0, 1.5)]);
        let block = upright((&block, 0.0), (0.0, 2.0));
        let over = [(-2.0, 1.0), (8.0, 1.0), (8.0, 3.0), (-2.0, 3.0)];
        let trim = upright((&over, 0.0), (-1.0, 1.0));
        assert!(one_body(BooleanOp::Subtract, (&block, &trim)) > 1);

        let cut = try_op(BooleanOp::Subtract, &block, &trim).unwrap();
        // Two long and 1.5 high, less the grooves of 0.2 by one and the half
        // of the top half metre.
        let left = 3.0 * end - 0.4 * f64::from(grooves) - 0.5 * end;
        let body = &cut.body;
        assert!((volume(body) - left).abs() < 1e-9, "{grooves} grooves");
        assert_eq!(cut.contacts().edge_edge().count(), usize::from(grooves));
        let at_trim = |v| {
            let point = body.get_vertex(v).unwrap().point;
            (body.get_point(point).unwrap().y - 1.0).abs() < 1e-9
        };
        let tops = body
            .faces()
            .filter(|(_, f)| {
                body.loop_vertices(f.outer)
                    .unwrap()
                    .into_iter()
                    .all(at_trim)
            })
            .count();
        assert_eq!(tops, usize::from(grooves) + 1, "{grooves} grooves");
    }
}

// Drawn plates less drawn holes, each of which refused in one order of the join
// and built in another where a parting left the records as they were.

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
/// lump, with another edge of it standing on that one's middle.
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

/// **Three edges in one side that end at one point are each recorded**: a plate
/// less an upright prism that stands on its side at an edge, and a wedge along
/// `x` whose edge in that side ends in the middle of the prism's. The partings of
/// the first two put both ends of the third on the side's own loops, and drop the
/// records that placed them there as structure; the third is recorded by what
/// they cited (`boolean::slit`'s `Settled`). The body holds each of the three
/// parted edges beside its twin, and what is united with it next builds.
///
/// Red where the third edge is read as lying there with nothing decided: two
/// records, which tier 3′ refuses, and a union on the result that refuses. The
/// prism cut after the wedge loses one in the same way.
#[test]
fn three_edges_in_a_side_that_share_an_end_are_each_recorded() {
    let unite = |a: &Solid, b: &Solid| try_op(BooleanOp::Union, a, b).unwrap().body;
    let plate = upright((&square((0.0, 0.0), 4.0), 0.0), (0.0, 1.0));
    let prism = upright((&[(1.5, 0.0), (3.0, 0.5), (2.0, 1.5)], 0.0), (-1.0, 3.0));
    let wedge = along_x(&[(0.0, 0.5), (1.0, 0.25), (1.0, 0.75)], (0.5, 1.5));
    let tool = unite(&wedge, &prism);
    let pair = (&plate, &tool);
    assert!(one_body(BooleanOp::Subtract, pair) > 1);
    let cut = try_op(BooleanOp::Subtract, pair.0, pair.1).unwrap();
    assert_eq!(cut.contacts().edge_edge().count(), 3, "one of each edge");
    let on_top = upright((&square((1.0, 0.0), 1.0), 0.0), (1.0, 2.0));
    let both = unite(&cut.body, &on_top);
    assert!((volume(&both) - volume(&cut.body) - 1.0).abs() < 1e-9);
    // Cut in two steps, either way: the second cut's edges end on one that the
    // first cut parted.
    for (one, two) in [(&prism, &wedge), (&wedge, &prism)] {
        let first = try_op(BooleanOp::Subtract, &plate, one).unwrap().body;
        let steps = try_op(BooleanOp::Subtract, &first, two).unwrap();
        assert!((volume(&steps.body) - volume(&cut.body)).abs() < 1e-9);
    }
}

/// **A record of a vertex on a face that a parting divides goes to the piece it
/// lies on**: a plate less a groove from below whose apex runs along its top, and
/// a pyramid whose tip is a point of the top beside it. The groove's parting
/// divides the top, and the tip's record is read on both halves.
///
/// Red where a face a parting divides takes no record of another cell.
#[test]
fn a_tip_in_a_face_that_a_groove_divides_is_cut_in_every_order() {
    let plate = upright((&square((0.0, 0.0), 4.0), 0.0), (0.0, 1.0));
    let apex = |at: f64| [(at, 1.0), (at - 0.2, -0.5), (at + 0.2, -0.5)];
    let groove = along_x(&apex(2.0), (-1.0, 5.0));
    let across = along_y(&apex(-2.0), (-1.0, 5.0));
    let tip = try_op(
        BooleanOp::Intersect,
        &along_x(&apex(1.0), (-1.0, 5.0)),
        &across,
    );
    let tool = try_op(BooleanOp::Union, &groove, &tip.unwrap().body).unwrap();
    assert!(one_body(BooleanOp::Subtract, (&plate, &tool.body)) > 1);
    adds_up(&plate, &tool.body, "the plate");
}

/// **A contact of an edge's end goes to the end's copy too**: a plate less a
/// groove from below whose apex runs along its top, then less one across it. The
/// first leaves two vertices at the crossing and the second parts each, so four
/// corners of the top meet there. Every two of them are recorded: as a pair, or
/// as the ends of two edges that are.
///
/// Red where a parted edge's twins take none of its records: two opposite
/// corners meet and nothing says so, which tier 3′ does not ask for.
#[test]
fn four_corners_of_a_top_that_two_grooves_cut_are_recorded_in_every_order() {
    let plate = upright((&square((0.0, 0.0), 4.0), 0.0), (0.0, 1.0));
    let apex = |at: f64| [(at, 1.0), (at - 0.2, -0.5), (at + 0.2, -0.5)];
    let along = try_op(
        BooleanOp::Subtract,
        &plate,
        &along_x(&apex(1.0), (-1.0, 5.0)),
    );
    let (along, across) = (along.unwrap().body, along_y(&apex(-2.0), (-1.0, 5.0)));
    assert!(one_body(BooleanOp::Subtract, (&along, &across)) > 1);

    let cut = try_op(BooleanOp::Subtract, &along, &across).unwrap();
    let body = &cut.body;
    let crossing = geom_core::Point3::new(2.0, 1.0, 1.0);
    let corners: Vec<_> = body
        .vertices()
        .filter(|(_, v)| (*body.get_point(v.point).unwrap() - crossing).norm() < 1e-9)
        .map(|(v, _)| v)
        .collect();
    assert_eq!(corners.len(), 4, "a corner of each of the four pieces");
    let ends = |e| {
        let (from, to) = body.edge_vertices(e).unwrap();
        [from, to]
    };
    let met = |x, y| {
        let pair = |a, b| (a, b) == (x, y) || (b, a) == (x, y);
        cut.contacts().vertex_vertex().any(|(a, b)| pair(a, b))
            || cut
                .contacts()
                .edge_edge()
                .any(|(a, b)| ends(a).iter().any(|&a| ends(b).iter().any(|&b| pair(a, b))))
    };
    for (i, &x) in corners.iter().enumerate() {
        for &y in &corners[..i] {
            assert!(met(x, y), "{x:?} and {y:?} meet and nothing says so");
        }
    }
}

/// **An edge that ends inside a boundary edge that a parting made is refused by
/// name**: the plate less the upright prism and a wedge whose edge in the
/// plate's side ends in the middle of the prism's, the prism first in the
/// tool. Its record on the side is read on the side as the first parting left
/// it, and so names the boundary edge it ends in.
///
/// Red where the reading is not told which cells the parting put on the side's
/// boundary: `CarryRefused`, a record called stale that is not.
#[test]
fn an_edge_that_ends_in_a_parted_one_refuses_end_on_boundary_in_every_order() {
    let plate = upright((&square((0.0, 0.0), 4.0), 0.0), (0.0, 1.0));
    let prism = upright((&[(1.5, 0.0), (3.0, 0.5), (2.0, 1.5)], 0.0), (-1.0, 3.0));
    let wedge = along_x(&[(0.0, 0.75), (1.0, 0.5), (1.0, 1.0)], (0.0, 1.5));
    let tool = try_op(BooleanOp::Union, &prism, &wedge).unwrap().body;
    let pair = (&plate, &tool);
    let n = segments(BooleanOp::Subtract, pair);
    assert!(n > 1);
    for by in 0..n {
        join_segments_in_order(Some((0..n).map(|i| (i + by) % n).collect()));
        let refused = topo::subtract(&plate, &tool, tol());
        join_segments_in_order(None);
        assert!(
            matches!(
                refused,
                Err(topo::BooleanError::EdgeInFace {
                    gap: topo::EdgeInFaceGap::EndOnBoundary,
                    ..
                })
            ),
            "turned by {by}: {:?}",
            refused.map(drop)
        );
    }
}

/// **A record cites decisions of its own two edges, and none of another's**: a
/// plate with a pocket in its side, less a wedge along `x` whose edge lies in the
/// side and ends in the middle of an upright line there, then less a prism with
/// its edge on that line. The prism's edge is parted in two at the wedge's end, and each half's
/// pair cites what put that half there.
///
/// Red where an end that a parting puts on the side's loops is given every
/// decision that its edge cites, the other end's too: the half parted second
/// cites a crossing at the far end of the first, and which half that is
/// follows the order of the join.
#[test]
fn each_half_of_a_parted_edge_cites_its_own_decisions_in_every_order() {
    let plate = upright((&square((0.0, 0.0), 4.0), 0.0), (0.0, 1.0));
    let pocket = upright(
        (&[(2.0, -1.0), (3.0, -1.0), (3.0, 0.7), (2.0, 0.7)], 0.0),
        (0.25, 0.5),
    );
    let less = |a: &Solid, b: &Solid| try_op(BooleanOp::Subtract, a, b).unwrap().body;
    let wedge = along_x(&[(0.0, 0.5), (1.0, 0.3), (1.0, 0.7)], (0.0, 1.5));
    let prism = upright((&[(1.5, 0.0), (1.1, 1.5), (0.3, 0.5)], 0.0), (-1.0, 3.0));
    let first = less(&less(&plate, &pocket), &wedge);
    let pair = (&first, &prism);
    let n = one_body(BooleanOp::Subtract, pair);
    assert!(n > 1);
    let cited = contacts(&try_op(BooleanOp::Subtract, pair.0, pair.1).unwrap());
    for by in 1..n {
        let again = contacts(&turned(BooleanOp::Subtract, pair, (n, by)));
        assert_eq!(again, cited, "turned by {by}: what its records cite");
    }
}
