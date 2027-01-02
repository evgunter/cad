//! **A Boolean of an assembly whose pieces overlap is the per-piece one**
//! (DESIGN `[operations.operators]`): `(p ⊔ q) − t` is `(p − t) ⊔ (q − t)`,
//! the same for `∩`, and a cut's tool is its material. Each row holds the
//! solids' count and the volume to the rule's answer, worked out over
//! bricks by the cells their planes cut ([`by_the_rule`]). The rows on
//! `boolean_by_solid` hold the rule whole; those on the pair Boolean, which
//! reads each operand in one run, that it is right or refuses.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/boolean/",
    "crates/topo/src/solid_contain.rs",
    "crates/topo/src/pieces.rs",
];

use crate::common;

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Interval, Tol};
use test_utils::fuzz::{self, Rng};
use topo::{
    AtRestBody, BooleanError, BooleanErrorKind, BooleanOp, BooleanResult, Built, Operand,
    SweepStrategy,
};

/// A brick by its spans.
type Brick = [(f64, f64); 3];

fn brick(b: &Brick) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let body = common::brick::<f64>(b[0], b[1], b[2], tol);
    topo::finish(Built::of(body), tol).expect("a brick finishes")
}

/// `⊔` of `pieces`.
fn assembled(pieces: &[AtRestBody<f64>]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let mut all = topo::Assembled::<f64>::new();
    for piece in pieces {
        all.graft_finished(piece, None, tol)
            .expect("a piece grafts");
    }
    topo::finish_assembled(all, tol)
        .unwrap_or_else(|e| panic!("the `⊔` finishes: {:?}", e.as_slice()))
        .body
}

/// `⊔` of bricks.
fn bricks(of: &[Brick]) -> AtRestBody<f64> {
    assembled(&of.iter().map(brick).collect::<Vec<_>>())
}

fn op(
    op: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) -> Result<BooleanResult<f64>, BooleanError> {
    topo::boolean_op_with(op, a, b, SweepStrategy::Realized, Tol::witness())
}

/// A result's solids, its shells, and its volume.
fn measured(result: &BooleanResult<f64>) -> (usize, usize, f64) {
    match result {
        BooleanResult::Empty => (0, 0, 0.0),
        BooleanResult::Body(out) => (
            out.body.solids().count(),
            out.body.solids().map(|(_, s)| s.shells.len()).sum(),
            common::pinned_volume("a result", &out.body, Tol::witness()).volume,
        ),
    }
}

fn holds(b: &Brick, p: [f64; 3]) -> bool {
    (0..3).all(|k| b[k].0 < p[k] && p[k] < b[k].1)
}

/// The face-connected parts of the cells `left`, of a grid.
fn connected(mut left: BTreeSet<[usize; 3]>) -> Vec<BTreeSet<[usize; 3]>> {
    let mut out = Vec::new();
    while let Some(at) = left.pop_first() {
        let (mut part, mut open) = (BTreeSet::from([at]), vec![at]);
        while let Some(at) = open.pop() {
            for axis in 0..3 {
                for step in [at[axis].wrapping_sub(1), at[axis] + 1] {
                    let mut next = at;
                    next[axis] = step;
                    if left.remove(&next) {
                        part.insert(next);
                        open.push(next);
                    }
                }
            }
        }
        out.push(part);
    }
    out
}

/// **The exact answer over bricks**: the volume of each face-connected
/// part of the cells `keep` holds, of the grid `all`'s planes cut, and its
/// shells, one for each part of what it leaves of the grid and a rim round it.
fn parts(all: &[Brick], keep: impl Fn([f64; 3]) -> bool) -> Vec<(f64, usize)> {
    let planes = [0, 1, 2].map(|k| {
        let mut v: Vec<f64> = all.iter().flat_map(|b| [b[k].0, b[k].1]).collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        v.insert(0, v[0] - 1.0);
        v.push(v[v.len() - 1] + 1.0);
        v
    });
    let span = |k: usize, i: usize| (planes[k][i], planes[k][i + 1]);
    let mut every = BTreeSet::new();
    for i in 0..planes[0].len() - 1 {
        for j in 0..planes[1].len() - 1 {
            every.extend((0..planes[2].len() - 1).map(|k| [i, j, k]));
        }
    }
    let mid = |at: &[usize; 3]| [0, 1, 2].map(|k| 0.5 * (span(k, at[k]).0 + span(k, at[k]).1));
    let held = every.iter().filter(|at| keep(mid(at))).copied().collect();
    connected(held)
        .into_iter()
        .map(|part| {
            let size = |at: &[usize; 3]| {
                (0..3)
                    .map(|k| span(k, at[k]).1 - span(k, at[k]).0)
                    .product::<f64>()
            };
            let volume = part.iter().map(size).sum();
            (
                volume,
                connected(every.difference(&part).copied().collect()).len(),
            )
        })
        .collect()
}

/// The rule's answer over bricks, a volume and the shells of each solid,
/// sorted.
fn by_the_rule(op: BooleanOp, a: &[Brick], b: &[Brick]) -> Vec<(f64, usize)> {
    let all: Vec<Brick> = a.iter().chain(b).copied().collect();
    let mut out = Vec::new();
    for p in a {
        match op {
            BooleanOp::Subtract => {
                out.extend(parts(&all, |x| {
                    holds(p, x) && !b.iter().any(|q| holds(q, x))
                }));
            }
            BooleanOp::Intersect => {
                for q in b {
                    out.extend(parts(&all, |x| holds(p, x) && holds(q, x)));
                }
            }
            BooleanOp::Union => unreachable!("not drawn"),
        }
    }
    out.sort_by(|x, y| x.0.total_cmp(&y.0));
    out
}

/// `result` is the rule's answer over the bricks `a` and `b`.
fn assert_by_the_rule(
    what: &str,
    verb: BooleanOp,
    (a, b): (&[Brick], &[Brick]),
    result: &BooleanResult<f64>,
) {
    let want = by_the_rule(verb, a, b);
    let (solids, shells, volume) = measured(result);
    let (volumes, holds): (Vec<f64>, Vec<usize>) = want.iter().copied().unzip();
    let (sum, all): (f64, usize) = (volumes.iter().sum(), holds.iter().sum());
    assert!(
        solids == want.len() && shells == all && (volume - sum).abs() < 1e-9,
        "{what}: {solids} solids of {shells} shells and {volume}, and the rule gives {} of \
         {all} and {sum}",
        want.len()
    );
}

/// The body of `out` and its naming agree on the one edge that each edge was
/// split from, read in the result's keys as a namer reads them.
fn one_parent_each(what: &str, out: &topo::BooleanBody<f64>) {
    let naming = &out.naming;
    let mut keys = BTreeMap::new();
    for &(from, to) in naming.graft_edges.iter().chain(&naming.graft_dead_edges) {
        let other = keys.insert(from, to);
        assert_eq!(other, None, "{what}: {from:?} has two keys in the result");
    }
    let mut parents = BTreeMap::new();
    let own = (out.body.edges()).filter_map(|(e, _)| Some((e, out.body.split_parent(e)?)));
    let killed = naming.killed_lineage.iter().map(|(&e, &up)| (e, up));
    let carved = (naming.carved_lineage[1].iter())
        .filter_map(|(e, up)| Some((*keys.get(e)?, *keys.get(up)?)));
    for (e, up) in own.chain(killed).chain(carved) {
        let held = *parents.entry(e).or_insert(up);
        assert_eq!(held, up, "{what}: {e:?} was split from two edges");
    }
}

/// **A cut's naming is in its tool's own cells** (`boolean::material`):
/// every operand-B row of `cut` that names an operand's cell names one of
/// `tool`, a discard's face read through the divisions.
fn names_the_tools_cells(what: &str, cut: &BooleanResult<f64>, tool: &AtRestBody<f64>) {
    let BooleanResult::Body(out) = cut else {
        return;
    };
    let naming = &out.naming;
    for row in naming
        .edge_classes
        .iter()
        .filter(|r| r.operand == Operand::B)
    {
        let names = match row.edge(naming) {
            topo::OperandEdge::Of(edge) => tool.get_edge(edge).is_some(),
            topo::OperandEdge::Seam { sides, .. } => sides
                .iter()
                .all(|side| !side.is_empty() && side.iter().all(|&f| tool.get_face(f).is_some())),
            // A seam and an edge of the tool that a join ran together.
            topo::OperandEdge::Unread => true,
        };
        assert!(
            names,
            "{what}: a classed piece lies on nothing of the tool: {row:?}"
        );
    }
    one_parent_each(what, out);
    let divided: BTreeMap<_, _> = naming.face_fragments_b.rows().iter().copied().collect();
    for row in naming.discards.iter().filter(|r| r.operand == Operand::B) {
        let mut face = row.face;
        while let Some(&from) = divided.get(&face) {
            face = from;
        }
        assert!(
            tool.get_face(face).is_some(),
            "{what}: a lost region is of no face of the tool: {row:?}"
        );
    }
    // Two regions that one face of the tool lost are read against each other
    // in one sense, whichever of the union and the cut lost each.
    let band = Band::linear(Tol::witness()).unwrap();
    let mut lost: BTreeMap<topo::FaceKey, Vec<topo::LostRegion<f64>>> = BTreeMap::new();
    for row in naming.discards.iter().filter(|r| r.operand == Operand::B) {
        let mut face = row.face;
        while let Some(&from) = divided.get(&face) {
            face = from;
        }
        lost.entry(face).or_default().push(out.lost.of(row));
    }
    for (face, regions) in &lost {
        for (i, x) in regions.iter().enumerate() {
            for y in &regions[..i] {
                let met = topo::region_meeting(x.region(), y.region(), band);
                assert!(
                    !matches!(met, Err(topo::OverlapRefusal::OppositeSenses)),
                    "{what}: two regions {face:?} lost face opposite ways"
                );
            }
        }
    }
    assert_eq!(
        naming.discards.len(),
        out.holdings.lost_rows().len(),
        "{what}: what each lost region held"
    );
}

/// `⊔ a` and `⊔ b` under `verb`, built and by the rule.
fn builds_by_the_rule(what: &str, verb: BooleanOp, a: &[Brick], b: &[Brick]) {
    let result =
        op(verb, &bricks(a), &bricks(b)).unwrap_or_else(|e| panic!("{what}: refused: {e:?}"));
    assert_by_the_rule(what, verb, (a, b), &result);
}

/// The right prism over `profile` from z = 0 to 1.
fn prism(profile: &[(f64, f64)]) -> AtRestBody<f64> {
    prism_over(profile, (0.0, 1.0))
}

/// The right prism over `profile` across `z`.
fn prism_over(profile: &[(f64, f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let body = common::prism_z::<f64>(profile, z.0, z.1, tol).body;
    topo::finish(Built::of(body), tol).expect("a prism finishes")
}

/// **A target inside one of two overlapping pieces is cut away whole, and
/// met whole**: `P1` a unit block and `P2` beside it, leaning over it by
/// `d` at y = 1, and a wedge in `P2` touching `P1` along one edge, or
/// touching nothing. Red where a point is asked of both pieces' faces at
/// once: a ray from the target that enters `P1` before it leaves `P2`
/// reads it outside, so the cut returns it whole and the meet is empty.
#[test]
fn a_target_inside_one_of_two_overlapping_pieces_is_cut_away_and_met_whole() {
    let eps = Band::linear(Tol::witness()).unwrap().zero();
    let p1 = prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    for (target, corner) in [("touching", (0.0, 0.0)), ("inside", (-0.1, 0.3))] {
        let b = prism(&[corner, (-0.2, 0.6), (-0.6, 0.2)]);
        let volume = common::pinned_volume("the target", &b, Tol::witness()).volume;
        for d in [20.0 * eps, 50.0 * eps, 0.5] {
            let p2 = prism(&[(0.0, 0.0), (d, 1.0), (-1.0, 1.0), (-1.0, 0.0)]);
            for pieces in [[&p1, &p2], [&p2, &p1]] {
                let what = format!("{target}, d = {d}");
                let a = assembled(&pieces.map(Clone::clone));
                let cut = op(BooleanOp::Subtract, &b, &a)
                    .unwrap_or_else(|e| panic!("{what}: the cut refused: {e:?}"));
                assert_eq!(
                    measured(&cut),
                    (0, 0, 0.0),
                    "{what}: the cut leaves nothing"
                );
                let met = op(BooleanOp::Intersect, &b, &a)
                    .unwrap_or_else(|e| panic!("{what}: the meet refused: {e:?}"));
                let (solids, _, held) = measured(&met);
                assert!(
                    solids == 1 && (held - volume).abs() < 1e-9,
                    "{what}: the meet holds the target: {solids} solids of {held}"
                );
            }
        }
    }
}

/// **A cut by pieces that cross inside the target leaves one cavity of
/// their material**: general position, faces flush with each other, a
/// piece nested in another, three pieces, and a piece crossing two that
/// touch along an edge. Red where the pieces are cut out as they stand.
#[test]
fn a_cut_by_overlapping_pieces_cuts_their_material_once() {
    let rows: [(&str, Brick, &[Brick]); 6] = [
        (
            "crossing in general position",
            [(0.93, 3.41), (0.60, 3.39), (0.99, 3.34)],
            &[
                [(1.06, 2.59), (1.68, 3.34), (1.37, 3.73)],
                [(1.16, 3.91), (0.32, 3.66), (1.75, 3.16)],
            ],
        ),
        (
            "both inside the target",
            [(0.0, 9.0), (0.0, 9.0), (0.0, 9.0)],
            &[
                [(1.0, 5.0), (2.0, 4.0), (2.0, 4.0)],
                [(2.0, 4.0), (1.0, 5.0), (2.5, 4.5)],
            ],
        ),
        (
            "one nested in the other",
            [(1.0, 3.0), (1.0, 9.0), (1.0, 3.0)],
            &[
                [(0.0, 4.0), (0.0, 4.0), (0.0, 4.0)],
                [(1.5, 2.5), (1.5, 2.5), (1.5, 2.5)],
            ],
        ),
        (
            "an edge of one through a face of the other",
            [(2.0, 3.0), (0.0, 3.0), (0.0, 3.0)],
            &[
                [(0.0, 4.0), (0.0, 3.0), (1.0, 3.0)],
                [(0.0, 2.0), (1.0, 3.0), (2.0, 4.0)],
            ],
        ),
        (
            "three meeting in one cell",
            [(0.0, 9.0), (0.0, 9.0), (0.0, 9.0)],
            &[
                [(1.0, 8.0), (3.0, 5.0), (3.0, 5.0)],
                [(3.1, 5.1), (1.0, 8.0), (3.1, 5.1)],
                [(3.2, 5.2), (3.2, 5.2), (1.0, 8.0)],
            ],
        ),
        (
            "one apart from two that cross",
            [(0.0, 9.0), (0.0, 9.0), (0.0, 9.0)],
            &[
                [(1.0, 5.0), (2.0, 4.0), (2.0, 4.0)],
                [(6.0, 7.0), (6.0, 7.0), (-1.0, 10.0)],
                [(2.0, 4.0), (1.0, 5.0), (2.5, 4.5)],
            ],
        ),
    ];
    for (what, target, tool) in rows {
        builds_by_the_rule(what, BooleanOp::Subtract, &[target], tool);
    }
}

/// `verb` of `a` and `b` refuses `SolidsOverlap`, naming the two solids of
/// `side` at `pair`.
fn refuses_the_overlap(
    what: &str,
    verb: BooleanOp,
    [a, b]: [&AtRestBody<f64>; 2],
    (side, pair): (Operand, [usize; 2]),
) {
    let of = if side == Operand::A { a } else { b };
    let solids: Vec<_> = of.solids().map(|(solid, _)| solid).collect();
    match op(verb, a, b) {
        Err(BooleanError::SolidsOverlap {
            operand,
            solids: named,
            unread: None,
        }) => assert_eq!((operand, named), (side, pair.map(|k| solids[k])), "{what}"),
        other => panic!(
            "{what}: refuses SolidsOverlap, got {:?}",
            other.map(|r| measured(&r))
        ),
    }
}

/// **One run is not begun where two pieces overlap within the other
/// operand's reach**: `(p ⊔ q) − t` is `(p − t) ⊔ (q − t)`, which holds a wall
/// of `t` inside both twice, and `(p ⊔ q) ∩ t` the same. Each names the two
/// pieces. The cuts are poses that one run built wrong: 31 for the rule's 30,
/// 22.98 for 22.41 in general position, 18.25 for 14.21, and a pocket kept once
/// of two in a piece with a cavity.
#[test]
fn a_cut_or_a_meet_of_pieces_that_overlap_in_reach_refuses_naming_them() {
    let cuts: [(&str, [Brick; 2], &[Brick]); 3] = [
        (
            "flush",
            [
                [(1.0, 2.0), (0.0, 3.0), (1.0, 5.0)],
                [(0.0, 3.0), (0.0, 3.0), (0.0, 4.0)],
            ],
            &[
                [(0.0, 3.0), (2.0, 3.0), (0.0, 5.0)],
                [(1.0, 2.0), (1.0, 3.0), (2.0, 3.0)],
            ],
        ),
        (
            "in general position",
            [
                [(1.36, 3.65), (0.95, 3.66), (0.58, 3.58)],
                [(0.17, 3.94), (1.04, 3.93), (0.42, 3.57)],
            ],
            &[
                [(0.46, 3.66), (1.7, 3.44), (0.1, 3.83)],
                [(0.92, 3.53), (1.6, 2.3), (0.96, 3.12)],
            ],
        ),
        (
            "a wall of the tool in both",
            [
                [(0.02, 3.73), (0.85, 3.06), (1.74, 3.42)],
                [(0.73, 3.03), (0.01, 3.83), (1.16, 3.59)],
            ],
            &[
                [(1.0, 2.75), (0.22, 2.76), (1.31, 3.24)],
                [(0.18, 3.76), (1.14, 2.49), (0.41, 3.5)],
            ],
        ),
    ];
    for (what, pieces, t) in cuts {
        // One brick of the tool alone, where the pieces are the meet's second.
        let (a, one, t) = (bricks(&pieces), brick(&t[0]), bricks(t));
        refuses_the_overlap(what, BooleanOp::Subtract, [&a, &t], (Operand::A, [0, 1]));
        refuses_the_overlap(what, BooleanOp::Intersect, [&a, &t], (Operand::A, [0, 1]));
        refuses_the_overlap(what, BooleanOp::Intersect, [&one, &a], (Operand::B, [0, 1]));
    }
    let core = brick(&[(2.0, 8.0), (2.0, 8.0), (2.0, 8.0)]);
    let BooleanResult::Body(hollow) = op(
        BooleanOp::Subtract,
        &brick(&[(0.0, 10.0), (0.0, 10.0), (0.0, 10.0)]),
        &core,
    )
    .unwrap() else {
        panic!("a hollow block");
    };
    let bar = brick(&[(7.0, 9.0), (4.0, 6.0), (4.0, 6.0)]);
    let a = assembled(&[hollow.body, bar]);
    let t = brick(&[(8.2, 8.8), (4.5, 5.5), (4.5, 5.5)]);
    refuses_the_overlap(
        "in a hollow's wall",
        BooleanOp::Subtract,
        [&a, &t],
        (Operand::A, [0, 1]),
    );
}

/// **An overlap out of the other operand's reach is nothing to a meet**: the
/// tool is in one piece alone, or meets the overlap on a face and no deeper.
#[test]
fn a_meet_clear_of_two_pieces_overlap_builds() {
    let pieces = [
        [(0.0, 4.0), (0.0, 4.0), (0.0, 4.0)],
        [(2.0, 6.0), (0.5, 3.5), (0.6, 3.4)],
    ];
    for (what, x) in [("in the first", (0.5, 1.5)), ("in the second", (4.5, 5.5))] {
        let alone = [[x, (1.0, 2.0), (1.0, 2.0)]];
        builds_by_the_rule(what, BooleanOp::Intersect, &pieces, &alone);
        builds_by_the_rule(what, BooleanOp::Intersect, &alone, &pieces);
    }
    let pieces = [
        [(0.0, 2.0), (1.0, 2.0), (0.0, 1.0)],
        [(0.0, 1.0), (0.0, 2.0), (0.0, 1.0)],
    ];
    let below = [[(0.0, 2.0), (0.0, 1.0), (0.0, 1.0)]];
    builds_by_the_rule(
        "on the overlap's face",
        BooleanOp::Intersect,
        &pieces,
        &below,
    );
}

/// Every order of `of`.
fn orders(of: &[Brick]) -> Vec<Vec<Brick>> {
    if of.len() < 2 {
        return vec![of.to_vec()];
    }
    (0..of.len())
        .flat_map(|k| {
            let mut rest = of.to_vec();
            let first = rest.remove(k);
            orders(&rest).into_iter().map(move |mut order| {
                order.insert(0, first);
                order
            })
        })
        .collect()
}

/// **A cut does not turn on the order of its tool's pieces**: an overlap
/// beside a seat, in every order. In the first, the two that overlap do so only
/// outside the target, and one group by the seat between them. In the others a
/// union divides an edge that a third piece touches, so the touch is read again
/// on what they became. In the next a record names an edge that the union
/// divides and whose key a piece keeps, and in the last two a flush union
/// leaves a face the key of a brick and the area of another.
#[test]
fn a_cut_by_pieces_that_overlap_and_rest_builds_in_every_order() {
    let rows: [(&str, Brick, [Brick; 3]); 5] = [
        (
            "an overlap out of reach, a seat in it",
            [(0.0, 10.0), (0.0, 10.0), (0.0, 10.0)],
            [
                [(0.0, 4.0), (-3.0, -1.0), (1.0, 3.0)],
                [(1.0, 3.0), (-1.0, 2.0), (1.0, 3.0)],
                [(2.0, 3.5), (-2.0, 1.0), (1.0, 3.0)],
            ],
        ),
        (
            "a third on an edge the union divides",
            [(2.0, 4.0), (1.0, 4.0), (0.0, 1.0)],
            [
                [(1.0, 2.0), (2.0, 3.0), (0.0, 2.0)],
                [(0.0, 2.0), (0.0, 3.0), (0.0, 1.0)],
                [(2.0, 3.0), (3.0, 5.0), (0.0, 1.0)],
            ],
        ),
        (
            "a third over the one the union makes",
            [(2.0, 4.0), (1.0, 4.0), (1.0, 3.0)],
            [
                [(2.0, 4.0), (3.0, 4.0), (3.0, 4.0)],
                [(1.0, 2.0), (2.0, 3.0), (2.0, 4.0)],
                [(1.0, 2.0), (1.0, 3.0), (3.0, 4.0)],
            ],
        ),
        (
            "an edge divided under its key",
            [(1.0, 5.0), (1.0, 6.0), (2.0, 4.0)],
            [
                [(2.0, 3.0), (0.0, 4.0), (0.0, 2.0)],
                [(2.0, 4.0), (3.0, 4.0), (0.0, 2.0)],
                [(3.0, 5.0), (0.0, 3.0), (2.0, 3.0)],
            ],
        ),
        (
            "a face kept by its key alone",
            [(2.0, 4.0), (0.0, 2.0), (0.0, 1.0)],
            [
                [(1.0, 2.0), (2.0, 3.0), (0.0, 4.0)],
                [(0.0, 2.0), (0.0, 3.0), (1.0, 2.0)],
                [(1.0, 4.0), (2.0, 3.0), (1.0, 3.0)],
            ],
        ),
    ];
    // Two pieces that a record holds apart in one place and that overlap in
    // another: a brick, and a hollow one whose hollow it fills in part.
    let hollow = op(
        BooleanOp::Subtract,
        &brick(&[(2.0, 6.0), (2.0, 5.0), (1.0, 6.0)]),
        &brick(&[(4.0, 5.0), (3.0, 4.0), (4.0, 5.0)]),
    );
    let Ok(BooleanResult::Body(hollow)) = hollow else {
        panic!("a hollow brick");
    };
    let filling = brick(&[(1.0, 5.0), (2.0, 6.0), (3.0, 5.0)]);
    let target = brick(&[(0.0, 5.0), (1.0, 6.0), (0.0, 5.0)]);
    for tool in [
        [filling.clone(), hollow.body.clone()],
        [hollow.body, filling],
    ] {
        let tool = assembled(&tool);
        assert!(topo::FinishedBody::records(&tool).face_face().count() > 0);
        let cut = op(BooleanOp::Subtract, &target, &tool).expect("the cut builds");
        assert_eq!(measured(&cut), (1, 1, 75.0));
    }
    for (what, target, tool) in rows {
        for tool in orders(&tool) {
            builds_by_the_rule(
                &format!("{what}, {tool:?}"),
                BooleanOp::Subtract,
                &[target],
                &tool,
            );
        }
    }
}

/// **A cut does not turn on the order of its tool's pieces where they only
/// rest on each other**: `b` stands on `a`, and `c` closes the gap from `b` to
/// `d`, so `b`'s underside goes on as `c`'s, flush across their seat. In each
/// order the cut is the rule's, with as many faces as the cut by the pieces'
/// union.
///
/// Mutant: `tool_parts` (`boolean/nary.rs`) going on to the next pair once it
/// has handed over a seat's record, without the verdicts of the two pieces' own
/// union on the walls beside it. The step that joins `b` to `a` and `c`, which
/// do not touch, then leaves a face inside out in five of the orders, and in
/// seven with the low `d`.
#[test]
fn a_cut_by_four_pieces_at_rest_builds_in_every_order() {
    let a = [(3.0, 4.0), (1.0, 3.0), (1.0, 3.0)];
    let b = [(0.0, 4.0), (1.0, 2.0), (3.0, 4.0)];
    let c = [(0.0, 1.0), (2.0, 3.0), (3.0, 4.0)];
    let target = [(-1.0, 5.0), (0.0, 5.0), (0.0, 5.0)];
    let faces = |cut: &BooleanResult<f64>| match cut {
        BooleanResult::Body(out) => out.body.faces().count(),
        BooleanResult::Empty => 0,
    };
    for (d, foot) in [("a tall d", 1.0), ("a low d", 3.0)] {
        let pieces = [a, b, c, [(0.0, 2.0), (3.0, 4.0), (foot, 4.0)]];
        let united = pieces[1..].iter().fold(brick(&pieces[0]), |acc, next| {
            match op(BooleanOp::Union, &acc, &brick(next)).expect("the pieces unite") {
                BooleanResult::Body(out) => out.body,
                BooleanResult::Empty => unreachable!("a union of bricks holds each"),
            }
        });
        let by_union = op(BooleanOp::Subtract, &brick(&target), &united).expect("the cut builds");
        for tool in orders(&pieces) {
            let what = format!("{d}, {tool:?}");
            let cut = op(BooleanOp::Subtract, &brick(&target), &bricks(&tool))
                .unwrap_or_else(|e| panic!("{what}: refused: {e:?}"));
            assert_by_the_rule(&what, BooleanOp::Subtract, (&[target], &tool), &cut);
            assert_eq!(faces(&cut), faces(&by_union), "{what}: its faces");
        }
    }
}

/// **A touch whose cell a union divided is still the tool's**: two bricks that
/// overlap, inside a block, and a wedge whose corner lies on an edge of one that
/// their union divides. The cavity they leave and the wedge's touch at that
/// corner, and the record of it cites the tool's. Red where the touch is not
/// read again on what the union made: the result says nothing of it.
#[test]
fn a_touch_on_an_edge_that_a_union_divides_is_carried_into_the_cut() {
    let pieces = [
        brick(&[(-3.0, 0.0), (-3.0, 3.0), (1.0, 3.0)]),
        brick(&[(-1.0, 1.0), (1.0, 2.0), (0.5, 1.5)]),
        prism(&[(0.0, 0.0), (2.0, -1.0), (2.0, 1.0)]),
    ];
    let target = brick(&[(-5.0, 5.0), (-5.0, 5.0), (-5.0, 5.0)]);
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [2, 0, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 1, 0],
    ] {
        let tool = assembled(&order.map(|k| pieces[k].clone()));
        assert_eq!(topo::FinishedBody::records(&tool).rows().len(), 1);
        let cut = op(BooleanOp::Subtract, &target, &tool);
        let cut = cut.unwrap_or_else(|e| panic!("{order:?}: refused {e:?}"));
        // 36, 2, less the 0.5 in both, and the wedge's 2.
        assert_eq!(measured(&cut), (1, 3, 1000.0 - 39.5), "{order:?}");
        let BooleanResult::Body(cut) = cut else {
            panic!("a body");
        };
        let cites: Vec<_> = cut.contacts().cites().flat_map(topo::Cites::iter).collect();
        let touch = topo::Backing::Carried {
            input: 1,
            record: 0,
        };
        assert_eq!(cites, [touch], "{order:?}");
    }
}

/// **A touch on a face that a union divides is on the piece that it is on**: a
/// brick whose face another brick cuts through the middle, and a wedge whose
/// edge lies on the one side of that face or the other. Red where the record is
/// kept on the piece that kept the face's key.
#[test]
fn a_touch_on_a_face_that_a_union_divides_is_carried_into_the_cut() {
    let target = brick(&[(-5.0, 5.0), (-5.0, 5.0), (-5.0, 5.0)]);
    for at in [2.0, -2.0] {
        let tool = assembled(&[
            brick(&[(-3.0, 0.0), (-3.0, 3.0), (-1.0, 3.0)]),
            brick(&[(-1.0, 1.0), (-0.5, 0.5), (-1.5, 3.5)]),
            prism(&[(0.0, at), (2.0, at - 1.0), (2.0, at + 1.0)]),
        ]);
        // The wedge's edge, and its two ends.
        assert_eq!(topo::FinishedBody::records(&tool).rows().len(), 3);
        let cut = op(BooleanOp::Subtract, &target, &tool);
        let cut = cut.unwrap_or_else(|e| panic!("{at}: refused {e:?}"));
        // 72, 10, less the 4 in both, and the wedge's 2.
        let (solids, shells, volume) = measured(&cut);
        // The two cavities are one shell, its walls parted along the wedge's
        // edge.
        assert_eq!((solids, shells), (1, 2), "{at}");
        assert!((volume - (1000.0 - 80.0)).abs() < 1e-9, "{at}: {volume}");
        let BooleanResult::Body(cut) = cut else {
            panic!("a body");
        };
        let cites: Vec<_> = cut.contacts().cites().flat_map(topo::Cites::iter).collect();
        let touches = [0, 1, 2].map(|record| topo::Backing::Carried { input: 1, record });
        for touch in touches {
            assert!(cites.contains(&touch), "{at}: {touch:?} of {cites:?}");
        }
    }
}

/// **A pair of the tool's pieces is asked nothing where it does not meet in
/// the target**: two bricks outside it, four ε apart, which no reading tells
/// apart, or twelve ε into each other, an overlap that their union refuses to
/// build. A cut of a target that holds the two refuses.
#[test]
fn a_pair_that_meets_outside_the_target_is_neither_read_nor_united() {
    for gap in [4.0, -12.0].map(|k| k * Tol::witness().eps()) {
        let tool = bricks(&[
            [(0.0, 1.0), (0.0, 1.0), (-2.0, 1.0)],
            [(1.0 + gap, 2.0), (0.0, 1.0), (-2.0, -1.0)],
        ]);
        let from = |z: f64| brick(&[(-1.0, 3.0), (-1.0, 2.0), (z, 2.0)]);
        let cut = op(BooleanOp::Subtract, &from(0.0), &tool).expect("the cut builds");
        let (solids, shells, volume) = measured(&cut);
        assert_eq!((solids, shells), (1, 1), "{gap}");
        assert!((volume - 23.0).abs() < 1e-9, "{gap}: {volume}");
        let holding = op(BooleanOp::Subtract, &from(-3.0), &tool);
        assert!(
            holding.is_err(),
            "{gap}: {:?}",
            holding.map(|r| measured(&r))
        );
    }
}

/// **Where no reading decides whether two pieces overlap, nothing is built on
/// it**: two bricks four ε into each other. A cut or a meet of the two, and a
/// cut by them, refuse naming the two and what did not read, wherever the
/// other operand reaches where they meet.
#[test]
fn a_pair_that_no_reading_decides_refuses_and_says_so() {
    let past = 4.0 * Tol::witness().eps();
    let pair = bricks(&[
        [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
        [(1.0 - past, 2.0), (0.0, 1.0), (0.0, 1.0)],
    ]);
    let named: Vec<_> = pair.solids().map(|(solid, _)| solid).collect();
    let across = brick(&[(0.5, 1.5), (-1.0, 0.5), (-1.0, 0.5)]);
    for (verb, a, b, side) in [
        (BooleanOp::Subtract, &pair, &across, Operand::A),
        (BooleanOp::Intersect, &pair, &across, Operand::A),
        (BooleanOp::Intersect, &across, &pair, Operand::B),
    ] {
        match op(verb, a, b) {
            Err(BooleanError::SolidsOverlap {
                operand,
                solids,
                unread: Some(_),
            }) => assert_eq!((operand, &solids[..]), (side, &named[..]), "{verb:?}"),
            other => panic!("{verb:?} {side:?}: {:?}", other.map(|r| measured(&r))),
        }
    }
    match op(BooleanOp::Subtract, &across, &pair) {
        Err(BooleanError::ToolFuseRefused { why }) => match *why {
            topo::ToolFuseRefusal::Unread { solids, .. } => assert_eq!(solids[..], named[..]),
            why => panic!("the pair's reading refuses, got {why:?}"),
        },
        other => panic!("a cut by the two: {:?}", other.map(|r| measured(&r))),
    }
}

/// **A record between two pieces does not say that they overlap nowhere**: a
/// bridge with one foot sunk into a slab and the other resting on it, the rest
/// recorded. A cut through the sunk foot refuses naming the two, and a cut by
/// them cuts their material.
#[test]
fn a_piece_that_rests_and_sinks_in_another_overlaps_it() {
    let bridge: [Brick; 3] = [
        [(0.0, 1.0), (0.0, 1.0), (0.0, 2.0)],
        [(3.0, 4.0), (0.0, 1.0), (-0.5, 2.0)],
        [(0.0, 4.0), (0.0, 1.0), (1.5, 2.0)],
    ];
    let slab: Brick = [(-1.0, 5.0), (-1.0, 2.0), (-1.0, 0.0)];
    let mut one = brick(&bridge[0]);
    for foot in [bridge[2], bridge[1]] {
        let BooleanResult::Body(joined) = op(BooleanOp::Union, &one, &brick(&foot)).unwrap() else {
            panic!("a bridge");
        };
        one = joined.body;
    }
    let bare = assembled(&[one, brick(&slab)]);
    let on_the_slab = |up: bool| {
        let faces = bare.faces().map(|(f, _)| f).filter(|&f| {
            let pose = topo::readback::face_pose(&bare, f).expect("a planar face");
            let normal = pose.axis.z * if pose.sense.same_sense() { 1.0 } else { -1.0 };
            pose.origin.z.abs() < 1e-12 && normal * if up { 1.0 } else { -1.0 } > 0.5
        });
        faces.collect::<Vec<_>>()
    };
    let ([top], [sole]) = (&on_the_slab(true)[..], &on_the_slab(false)[..]) else {
        panic!("the slab's top and the resting foot's sole");
    };
    let rest = topo::Contact::new(&bare, topo::Cell::Face(*top), topo::Cell::Face(*sole));
    let records = [topo::Cited::new(rest.unwrap(), topo::Cites::decided(0))];
    let both = topo::test_support::unconfirmed::holding(&bare, records.into_iter().collect());
    let post = brick(&[(3.2, 3.8), (0.2, 0.8), (-2.0, 3.0)]);
    refuses_the_overlap(
        "a post through the sunk foot",
        BooleanOp::Subtract,
        [&both, &post],
        (Operand::A, [0, 1]),
    );
    let block: Brick = [(-2.0, 6.0), (-2.0, 3.0), (-2.0, 3.0)];
    let cut = op(BooleanOp::Subtract, &brick(&block), &both).expect("the cut builds");
    let (solids, shells, volume) = measured(&cut);
    // The slab's 18, the resting foot's 1.5, the sunk foot's 1.5 past the slab,
    // and the deck's 2.
    assert_eq!((solids, shells), (1, 2));
    assert!((volume - (200.0 - 23.0)).abs() < 1e-9, "{volume}");
}

/// Every end of a union of `bodies`, by the n-ary door, in every order.
fn unions<'b>(bodies: &[&'b AtRestBody<f64>]) -> Vec<topo::NaryEnd> {
    let mut orders: Vec<Vec<&'b AtRestBody<f64>>> = vec![Vec::new()];
    for &body in bodies {
        let with = |of: Vec<_>| {
            (0..=of.len()).map(move |k| {
                let mut of = of.clone();
                of.insert(k, body);
                of
            })
        };
        orders = orders.into_iter().flat_map(with).collect();
    }
    let end = |order: Vec<&AtRestBody<f64>>| {
        let members: Vec<topo::NaryMember<'_, f64>> = (0..)
            .zip(order)
            .map(|(rank, body)| topo::NaryMember { body, rank })
            .collect();
        let (op, sweep) = (topo::NaryOp::Union, SweepStrategy::Realized);
        topo::nary_boolean(op, &members, sweep, Tol::witness()).end
    };
    orders.into_iter().map(end).collect()
}

/// **A union makes one solid of no two pieces that overlap**: an L that meets
/// each of two crossed bars at its far end, away from where they cross, and a
/// block about one bar's whole length that the other runs through, which
/// leaves no face of the one, or one that is the block's too. Each refuses naming the bars, whichever operand
/// they are and in every order of an n-ary union. A block at one bar's end is joined to
/// that bar, and one that meets neither stands by itself: the bars' overlap
/// is still theirs.
#[test]
fn a_union_that_joins_two_overlapping_pieces_refuses_naming_them() {
    let bars: [Brick; 2] = [
        [(0.0, 6.0), (2.0, 3.0), (2.0, 3.0)],
        [(2.0, 3.0), (0.0, 6.0), (2.0, 3.0)],
    ];
    let body = bricks(&bars);
    let named: Vec<_> = body.solids().map(|(solid, _)| solid).collect();
    let ends: [Brick; 2] = [
        [(5.0, 7.0), (1.0, 7.0), (1.0, 4.0)],
        [(1.0, 7.0), (5.0, 7.0), (1.0, 4.0)],
    ];
    let BooleanResult::Body(angle) =
        op(BooleanOp::Union, &brick(&ends[0]), &brick(&ends[1])).unwrap()
    else {
        panic!("an L");
    };
    for (what, t) in [
        ("an L at the far ends", angle.body),
        (
            "a block about one",
            brick(&[(-1.0, 7.0), (1.0, 4.0), (1.0, 4.0)]),
        ),
    ] {
        for (a, b, side) in [(&body, &t, Operand::A), (&t, &body, Operand::B)] {
            match op(BooleanOp::Union, a, b) {
                Err(BooleanError::SolidsOverlap {
                    operand,
                    solids,
                    unread: None,
                }) => assert_eq!((operand, &solids[..]), (side, &named[..]), "{what}"),
                other => panic!("{what}, {side:?}: {:?}", other.map(|r| measured(&r))),
            }
        }
        for end in unions(&[&body, &t]) {
            assert!(!matches!(end, topo::NaryEnd::Built), "{what}: built");
        }
    }
    // A piece that the other operand holds all but a face of, flush with its own.
    let flush = bricks(&[
        [(1.0, 3.0), (1.0, 3.0), (2.0, 4.0)],
        [(2.0, 6.0), (1.2, 1.8), (3.0, 3.5)],
    ]);
    let block = brick(&[(0.0, 4.0), (0.0, 4.0), (0.0, 4.0)]);
    for (a, b) in [(&flush, &block), (&block, &flush)] {
        let end = op(BooleanOp::Union, a, b);
        assert!(
            matches!(end, Err(BooleanError::SolidsOverlap { unread: None, .. })),
            "a piece swallowed flush: {:?}",
            end.map(|r| measured(&r))
        );
    }
    // Two blocks that a third member's bars join: no step has the L whole.
    let [x, y] = ends.map(|end| brick(&end));
    for end in unions(&[&body, &x, &y]) {
        assert!(
            !matches!(end, topo::NaryEnd::Built),
            "the L's two arms: built"
        );
    }
    // A bar's 6, and the block's 8 less the 1 of the bar's end in it.
    for (what, t, want) in [
        (
            "at one bar's end",
            [(5.0, 7.0), (1.0, 3.0), (1.0, 3.0)],
            [6.0, 13.0],
        ),
        (
            "clear of both",
            [(8.0, 9.0), (8.0, 9.0), (8.0, 10.0)],
            [6.0, 8.0],
        ),
    ] {
        let t = brick(&t);
        for (a, b) in [(&body, &t), (&t, &body)] {
            let out = op(BooleanOp::Union, a, b).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let (solids, _, volume) = measured(&out);
            let solids_want = if want[1] == 13.0 { 2 } else { 3 };
            assert_eq!(solids, solids_want, "{what}");
            assert!(
                (volume - want[0] - want[1]).abs() < 1e-9,
                "{what}: {volume}"
            );
        }
    }
}

/// **A union that takes in one piece refuses where no reading decides whether
/// it overlaps the piece that the union joins it to**: two bricks four ε into
/// each other, and a block that holds the second.
#[test]
fn a_union_that_joins_two_pieces_no_reading_parts_refuses_and_says_so() {
    let past = 4.0 * Tol::witness().eps();
    let pieces = bricks(&[
        [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
        [(1.0 - past, 2.0), (0.0, 1.0), (0.0, 1.0)],
    ]);
    let block = brick(&[(0.5, 2.5), (-1.0, 2.0), (-1.0, 2.0)]);
    for (a, b, side) in [(&pieces, &block, Operand::A), (&block, &pieces, Operand::B)] {
        for end in [
            op(BooleanOp::Union, a, b).map(drop),
            by_solid(BooleanOp::Union, a, b).map(drop),
        ] {
            match end {
                Err(BooleanError::SolidsOverlap {
                    operand,
                    unread: Some(_),
                    ..
                }) => assert_eq!(operand, side),
                other => panic!("{side:?}: {other:?}"),
            }
        }
    }
}

/// **A pair of the tool's pieces with a seat, that touch besides, refuses the
/// touch whatever else its pieces do**: a slab, a piece that stands on it with
/// an arm along its top edge, and a block sunk in the slab's far end. The
/// verdict that the fold is given of the first two is the seat's alone.
#[test]
fn a_touch_beside_a_seat_refuses_beside_an_overlap_too() {
    let mut stand = brick(&[(0.0, 1.0), (0.0, 1.0), (1.0, 3.0)]);
    for part in [
        [(0.0, 4.0), (0.0, 2.0), (2.5, 3.0)],
        [(3.0, 4.0), (1.0, 2.0), (1.0, 3.0)],
    ] {
        let BooleanResult::Body(joined) = op(BooleanOp::Union, &stand, &brick(&part)).unwrap()
        else {
            panic!("a stand");
        };
        stand = joined.body;
    }
    let slab = brick(&[(0.0, 6.0), (0.0, 1.0), (0.0, 1.0)]);
    let sunk = brick(&[(5.0, 7.0), (0.2, 0.8), (0.5, 2.0)]);
    let tool = assembled(&[slab, stand, sunk]);
    let target = brick(&[(-1.0, 8.0), (-1.0, 3.0), (-1.0, 4.0)]);
    match op(BooleanOp::Subtract, &target, &tool) {
        Err(BooleanError::ToolSeatUnread { cells, .. }) => {
            assert!(
                cells.iter().any(|c| !matches!(c, topo::Cell::Face(_))),
                "{cells:?}"
            );
        }
        other => panic!("refuses the touch, got {:?}", other.map(|r| measured(&r))),
    }
}

/// **A union that joins two pieces that both rest on each other and overlap
/// refuses for the overlap**: a bridge with one foot sunk in a slab and the
/// other on it, and a block through the edge of the rest. To unite the
/// two first, as a refusal of the rest advises, would decide the overlap away.
#[test]
fn a_union_that_joins_two_pieces_that_rest_and_overlap_refuses_the_overlap() {
    let mut bridge = brick(&[(0.0, 1.0), (0.0, 1.0), (0.0, 2.0)]);
    for foot in [
        [(0.0, 4.0), (0.0, 1.0), (1.5, 2.0)],
        [(3.0, 4.0), (0.0, 1.0), (-0.5, 2.0)],
    ] {
        let BooleanResult::Body(joined) = op(BooleanOp::Union, &bridge, &brick(&foot)).unwrap()
        else {
            panic!("a bridge");
        };
        bridge = joined.body;
    }
    let both = assembled(&[bridge, brick(&[(-1.0, 7.0), (-1.0, 2.0), (-1.0, 0.0)])]);
    assert_eq!(topo::FinishedBody::records(&both).face_face().count(), 1);
    let t = brick(&[(-0.5, 0.5), (0.2, 0.8), (-0.5, 1.0)]);
    for (a, b, side) in [(&both, &t, Operand::A), (&t, &both, Operand::B)] {
        match op(BooleanOp::Union, a, b) {
            Err(BooleanError::SolidsOverlap {
                operand,
                unread: None,
                ..
            }) => assert_eq!(operand, side),
            other => panic!("{side:?}: {:?}", other.map(|r| measured(&r))),
        }
    }
}

/// **Pieces that overlap at one place and touch at another cut as one
/// material that touches itself**: the bridge's one foot is sunk in a slab,
/// and the other meets the slab at a corner alone.
#[test]
fn a_cut_by_pieces_whose_material_touches_itself_keeps_the_touch() {
    let mut bridge = brick(&[(0.0, 1.0), (0.0, 1.0), (0.0, 2.0)]);
    for foot in [
        [(0.0, 4.0), (0.0, 2.0), (1.5, 2.0)],
        [(3.0, 4.0), (1.0, 2.0), (-0.5, 2.0)],
    ] {
        let BooleanResult::Body(joined) = op(BooleanOp::Union, &bridge, &brick(&foot)).unwrap()
        else {
            panic!("a bridge");
        };
        bridge = joined.body;
    }
    let slab = brick(&[(1.0, 5.0), (1.0, 3.0), (-1.0, 0.0)]);
    let block = brick(&[(-2.0, 8.0), (-2.0, 6.0), (-2.0, 4.0)]);
    for pieces in [[bridge.clone(), slab.clone()], [slab, bridge]] {
        let cut = op(BooleanOp::Subtract, &block, &assembled(&pieces)).expect("the cut builds");
        // The bridge's 7.5 and the slab's 8, less the half of the foot in both.
        assert_eq!(measured(&cut), (1, 2, 480.0 - 15.0));
        let BooleanResult::Body(cut) = cut else {
            panic!("a body");
        };
        assert_eq!(cut.contacts().rows().len(), 1, "{:?}", cut.contacts());
    }
}

/// **A cut by several tools reads each as it stands**, so one whose pieces
/// overlap where the target reaches them refuses, naming them: by the pair
/// Boolean each such tool is one material.
#[test]
fn a_cut_by_several_tools_refuses_one_whose_pieces_overlap() {
    let tol = Tol::witness();
    let block = brick(&[(0.0, 9.0), (0.0, 9.0), (0.0, 9.0)]);
    let crossing = bricks(&[
        [(1.0, 5.0), (2.0, 4.0), (2.0, 4.0)],
        [(2.0, 4.0), (1.0, 5.0), (2.5, 4.5)],
    ]);
    let post = brick(&[(6.0, 7.0), (6.0, 7.0), (-1.0, 10.0)]);
    let named: Vec<_> = crossing.solids().map(|(solid, _)| solid).collect();
    let bodies = [&block, &post, &crossing];
    let members: Vec<topo::NaryMember<'_, f64>> = (0..)
        .zip(bodies)
        .map(|(rank, body)| topo::NaryMember { body, rank })
        .collect();
    let end = |op, members: &[topo::NaryMember<'_, f64>]| {
        topo::nary_boolean(op, members, SweepStrategy::Realized, tol).end
    };
    match end(topo::NaryOp::Subtract, &members) {
        topo::NaryEnd::Refused(topo::NaryRefusal::Judgement { a: 0, b: 2, error }) => {
            match *error {
                BooleanError::SolidsOverlap {
                    operand: Operand::B,
                    solids,
                    unread: None,
                } => assert_eq!(solids[..], named[..]),
                other => panic!("{other:?}"),
            }
        }
        other => panic!("refuses the third member's overlap, got {other:?}"),
    }
    match end(
        topo::NaryOp::Intersect,
        &[members[2].clone(), members[0].clone()],
    ) {
        topo::NaryEnd::Refused(topo::NaryRefusal::Judgement { a: 0, b: 1, error }) => {
            assert!(
                matches!(*error, BooleanError::SolidsOverlap { .. }),
                "{error:?}"
            );
        }
        other => panic!("refuses the first member's overlap, got {other:?}"),
    }
    let alone = end(topo::NaryOp::Subtract, &members[..2]);
    assert!(matches!(alone, topo::NaryEnd::Built), "{alone:?}");
}

/// Whether `lost` has area in common with `of`, a region on its carrier.
fn shares_area(
    lost: &topo::LostRegion<f64>,
    of: topo::CarrierRegion<'_, f64>,
) -> Result<bool, topo::OverlapRefusal> {
    let band = Band::linear(Tol::witness()).unwrap();
    topo::region_meeting(lost.region(), of, band)?.at_least(topo::RegionMeets::Area)
}

/// **What each step of the union lost is on the cut's record**: three bricks
/// in a chain, the middle one across both others. The first two are one before
/// the third joins, and faces of the first and of the third alike have a region
/// that the union lost.
#[test]
fn a_cut_by_a_chain_records_what_each_union_lost() {
    let chain = [
        [(0.0, 3.0), (1.0, 2.0), (1.0, 2.0)],
        [(2.0, 6.0), (1.2, 2.2), (1.2, 2.2)],
        [(5.0, 8.0), (1.0, 2.0), (1.0, 2.0)],
    ];
    let target = [[(-1.0, 9.0), (0.0, 1.6), (0.0, 3.0)]];
    let tool = bricks(&chain);
    let cut = op(BooleanOp::Subtract, &bricks(&target), &tool).expect("the cut builds");
    assert_by_the_rule("a cut", BooleanOp::Subtract, (&target, &chain), &cut);
    names_the_tools_cells("a cut", &cut, &tool);
    let BooleanResult::Body(out) = &cut else {
        panic!("the target is left");
    };
    let [fold] = out.lost.fused() else {
        panic!("one group: {:?}", out.lost.fused());
    };
    let faces = |held: &topo::Holdings, row| -> Vec<topo::FaceKey> {
        let held = held.lost(row).and_then(|h| h.faces());
        let held = held.expect("the record says what was lost of which face");
        held.iter().map(|&(_, face)| face).collect()
    };
    let mut of = BTreeSet::new();
    for step in &fold.steps {
        for (row, lost) in step.naming.discards.iter().enumerate() {
            let lost = step.lost.of(lost);
            for face in faces(&step.holdings, row) {
                of.insert(tool.solid_of_face(face));
                // In the sense that the cut holds the face in.
                let whole =
                    |turned| topo::CarrierRegion::new(&tool, topo::RegionCell::Face(face), turned);
                assert!(shares_area(&lost, whole(true)).unwrap(), "{face:?}");
                assert!(
                    shares_area(&lost, whole(false)).is_err(),
                    "{face:?} unturned"
                );
                // The cut's own discards tell of none of it.
                for (own, d) in out.naming.discards.iter().enumerate() {
                    if d.operand == Operand::B && faces(&out.holdings, own).contains(&face) {
                        let cuts = out.lost.of(d);
                        assert!(
                            !shares_area(&lost, cuts.region()).unwrap(),
                            "{face:?} twice"
                        );
                    }
                }
            }
        }
    }
    assert_eq!(of.len(), 3, "each piece lost a region: {of:?}");
}

/// **The same at `Interval`**: a cut by crossing pieces, and a target in
/// one piece alone cut away whole.
#[test]
fn a_cut_by_overlapping_pieces_builds_at_interval() {
    let tol = Tol::witness();
    let brick = |b: &Brick| {
        let body = common::brick::<Interval>(b[0], b[1], b[2], tol);
        topo::finish(Built::of(body), tol).expect("a brick finishes")
    };
    let mut tool = topo::Assembled::<Interval>::new();
    for piece in [
        [(1.0, 5.0), (2.0, 4.0), (2.0, 4.0)],
        [(2.0, 4.0), (1.0, 5.0), (2.5, 4.5)],
    ] {
        tool.graft_finished(&brick(&piece), None, tol)
            .expect("a piece grafts");
    }
    let tool = topo::finish_assembled(tool, tol)
        .expect("the `⊔` finishes")
        .body;
    let cut = |target: Brick| {
        let target = brick(&target);
        topo::boolean_op_with(
            BooleanOp::Subtract,
            &target,
            &tool,
            SweepStrategy::Realized,
            tol,
        )
        .expect("the cut builds")
    };
    let BooleanResult::Body(hollow) = cut([(0.0, 9.0), (0.0, 9.0), (0.0, 9.0)]) else {
        panic!("a block about the tool is not cut away");
    };
    let shells: Vec<usize> = hollow.body.solids().map(|(_, s)| s.shells.len()).collect();
    assert_eq!(shells, [2], "one solid with one cavity");
    assert!(
        matches!(
            cut([(2.5, 3.5), (4.2, 4.8), (2.7, 3.8)]),
            BooleanResult::Empty
        ),
        "a target in one piece alone is cut away whole"
    );
    // The two pieces cut and met by a block in both, solid by solid.
    let core = brick(&[(2.2, 3.8), (2.2, 3.8), (2.7, 3.8)]);
    for (verb, shells) in [
        (BooleanOp::Subtract, [2, 2]),
        (BooleanOp::Intersect, [1, 1]),
    ] {
        let runs = topo::boolean_by_solid(verb, &tool, &core, SweepStrategy::Realized, tol)
            .expect("each piece's run builds");
        assert_eq!(runs.runs.len(), 2, "{verb:?}: a run a piece");
        let all = runs.assembled.expect("a body");
        let left: Vec<usize> = all.solids().map(|(_, s)| s.shells.len()).collect();
        assert_eq!(left, shells, "{verb:?}");
    }
    // A block that touches the first piece along an edge and joins neither.
    let along = brick(&[(5.0, 6.0), (4.0, 5.0), (2.5, 3.5)]);
    let runs = topo::boolean_by_solid(
        BooleanOp::Union,
        &tool,
        &along,
        SweepStrategy::Realized,
        tol,
    )
    .expect("nothing is joined");
    let all = runs.assembled.expect("a body");
    assert_eq!(all.solids().count(), 3);
    let records = topo::FinishedBody::records(&all);
    assert_eq!(records.edge_edge().count(), 1, "{records:?}");
    assert!(runs.unread.is_empty(), "{:?}", runs.unread);
}

/// **Copies of a body whose solids overlap are not apart where a solid of
/// one lies inside a solid of the other alone**: two overlapping blocks and
/// a small one far off, and the copy that puts the small one in the second
/// block, clear of every face. Red where the point asked of the copy is
/// asked of both blocks' faces at once.
#[test]
fn a_copy_buried_in_one_of_two_overlapping_solids_is_not_apart() {
    for flipped in [false, true] {
        let mut blocks = [
            [(0.0, 10.0), (0.0, 10.0), (0.0, 10.0)],
            [(5.0, 15.0), (1.0, 9.0), (1.0, 9.0)],
        ];
        if flipped {
            blocks.reverse();
        }
        // Inside each block alone, and inside neither.
        for (x, buried) in [(12.0, true), (2.0, true), (17.0, false)] {
            let small = [(100.0 + x, 101.0 + x), (4.0, 5.0), (4.0, 5.0)];
            let body = bricks(&[blocks[0], blocks[1], small]);
            let separation = topo::Separation::of(&body, Tol::witness()).unwrap();
            let at = |x: f64| {
                geom_core::RigidMotion::translation(geom_core::Vec3::new(x, 0.0, 0.0)).unwrap()
            };
            let apart = separation.apart(&[at(0.0), at(-100.0)]);
            let want = if buried { vec![] } else { vec![(0, 1)] };
            assert_eq!(apart, want, "x = {x}, flipped {flipped}");
        }
    }
}

/// `⊔ a` and `⊔ b` under `verb`, solid by solid.
fn by_solid(
    verb: BooleanOp,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) -> Result<topo::SolidRuns<f64>, BooleanError> {
    topo::boolean_by_solid(verb, a, b, SweepStrategy::Realized, Tol::witness())
}

/// The volume of one solid with planar faces and straight edges, by the
/// divergence theorem over its loops.
fn solid_volume(body: &topo::Body<f64>, solid: topo::SolidKey) -> f64 {
    let at = |he| {
        let start = body.get_half_edge(he).expect("a half-edge").start;
        let p = topo::readback::vertex_point(body, start).expect("a vertex");
        [p.x, p.y, p.z]
    };
    let mut six = 0.0;
    for face in body.faces_of_solid(solid).expect("a solid") {
        for (_, l, _) in body.face(face).expect("a face").loops() {
            let topo::LoopBoundary::Cycle { first } = l.boundary else {
                continue;
            };
            let ring: Vec<_> = body
                .loop_cycle(first)
                .expect("a loop")
                .into_iter()
                .map(at)
                .collect();
            for w in ring[1..].windows(2) {
                let ([ax, ay, az], [bx, by, bz], [cx, cy, cz]) = (ring[0], w[0], w[1]);
                six +=
                    ax * (by * cz - bz * cy) - ay * (bx * cz - bz * cx) + az * (bx * cy - by * cx);
            }
        }
    }
    six / 6.0
}

/// Every solid of `body`'s volume and shells, sorted by volume.
fn volumes(body: &AtRestBody<f64>) -> Vec<(f64, usize)> {
    let mut out: Vec<_> = body
        .solids()
        .map(|(key, solid)| (solid_volume(body, key), solid.shells.len()))
        .collect();
    out.sort_by(|x, y| x.0.total_cmp(&y.0));
    out
}

/// Whether two lists of [`volumes`] are one: the shells of solids of one
/// volume in any order.
fn same(x: &[(f64, usize)], y: &[(f64, usize)]) -> bool {
    let shells = |of: &[(f64, usize)]| of.iter().map(|x| x.1).sum::<usize>();
    x.len() == y.len()
        && shells(x) == shells(y)
        && x.iter().zip(y).all(|(x, y)| (x.0 - y.0).abs() < 1e-9)
}

/// **Every record of `runs`' assembly names what it cites**: a record of an
/// operand, or a coincidence of a run or of the assembly, in the order
/// [`topo::SolidRuns::assembled`] numbers them.
fn cites_what_it_holds(what: &str, runs: &topo::SolidRuns<f64>, of: [&AtRestBody<f64>; 2]) {
    let Some(all) = &runs.assembled else {
        return;
    };
    let decided: usize = runs.runs.iter().map(|run| run.rows().len()).sum();
    let decided = decided + runs.rows.len();
    let held = of.map(|body| topo::FinishedBody::records(body).rows().len());
    for backing in topo::FinishedBody::records(all)
        .cites()
        .flat_map(topo::Cites::iter)
    {
        match backing {
            topo::Backing::Decided(k) => assert!((k as usize) < decided, "{what}: row {k}"),
            topo::Backing::Carried { input, record } => assert!(
                (record as usize) < held[input as usize],
                "{what}: operand {input}'s record {record}"
            ),
        }
    }
}

/// A cell of a body with straight edges, by its kind, its solid's place in the
/// body, and its corners, in no key.
type Told = (u8, usize, Vec<[i64; 3]>);

/// The corners of `cell`.
fn corners(body: &topo::Body<f64>, cell: topo::Cell) -> Vec<[f64; 3]> {
    let start = |h| body.get_half_edge(h).expect("a half-edge").start;
    let vertices = match cell {
        topo::Cell::Vertex(v) => vec![v],
        topo::Cell::Edge(e) => {
            let (from, to) = body.edge_vertices(e).expect("an edge");
            vec![from, to]
        }
        topo::Cell::Face(f) => (body.face(f).expect("a face").loops())
            .filter_map(|(_, l, _)| match l.boundary {
                topo::LoopBoundary::Cycle { first } => Some(first),
                topo::LoopBoundary::Empty { .. } => None,
            })
            .flat_map(|first| body.loop_cycle(first).expect("a loop"))
            .map(start)
            .collect(),
    };
    let at = |v| topo::readback::vertex_point(body, v).expect("a vertex");
    (vertices.into_iter().map(at))
        .map(|p| [p.x, p.y, p.z])
        .collect()
}

/// The solid of `body` that `cell` is of.
fn solid_of(body: &topo::Body<f64>, cell: topo::Cell) -> topo::SolidKey {
    let face = match cell {
        topo::Cell::Vertex(v) => body.faces_of_vertex(v).expect("a vertex")[0],
        topo::Cell::Edge(e) => {
            let edge = body.get_edge(e).expect("an edge");
            body.face_of_half_edge(edge.he_plus).expect("its face")
        }
        topo::Cell::Face(f) => f,
    };
    body.solid_of_face(face).expect("its solid")
}

/// How many ways `cell` extends.
fn kind(cell: topo::Cell) -> u8 {
    match cell {
        topo::Cell::Vertex(_) => 0,
        topo::Cell::Edge(_) => 1,
        topo::Cell::Face(_) => 2,
    }
}

fn told(body: &topo::Body<f64>, cell: topo::Cell) -> Told {
    let of = solid_of(body, cell);
    let mut at: Vec<_> = (corners(body, cell).into_iter())
        .map(|p| p.map(|x| (x * 1e6).round() as i64))
        .collect();
    at.sort_unstable();
    let solid = body.solids().position(|(k, _)| k == of);
    (kind(cell), solid.expect("a solid"), at)
}

/// What each record of `body` cites, by its two cells, each pair of cells on
/// record once. A solid pinched at a point has two vertices there, which
/// [`Told`] does not tell apart.
fn told_records(body: &AtRestBody<f64>) -> BTreeMap<[Told; 2], Vec<topo::Cites>> {
    let mut out: BTreeMap<_, Vec<_>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for row in topo::FinishedBody::records(body).rows() {
        let mut cells = row.record.cells();
        cells.sort();
        assert!(seen.insert(cells), "{cells:?} is on record twice");
        let mut pair = cells.map(|c| told(body, c));
        pair.sort();
        out.entry(pair).or_default().push(row.cites.clone());
    }
    out
}

/// **Every touch between the solids that `runs` left is on record, once, or
/// said unread of the same two solids, and each record cites what decided
/// it.** The touches are those
/// that the `⊔` of the runs' own bodies finds, whose census decides each
/// afresh; the operands hold straight edges and flat faces alone.
///
/// A decision of a run is about cells of that run's result, one of the
/// assembly's rows about the record's own two cells, and a record of an
/// operand about cells that hold a part of the record's.
fn records_what_the_runs_do(what: &str, runs: &topo::SolidRuns<f64>, of: [&AtRestBody<f64>; 2]) {
    let Some(all) = &runs.assembled else {
        return;
    };
    let bodies: Vec<_> = runs.runs.iter().map(|r| r.left.body().clone()).collect();
    let (held, afresh) = (told_records(all), told_records(&assembled(&bodies)));
    let of_run = |[x, y]: &[Told; 2]| {
        let ends = runs.runs.iter().scan(0, |end, run| {
            *end += run.left.body().solids().count();
            Some(*end)
        });
        let ends: Vec<_> = ends.collect();
        let run = |solid: usize| ends.iter().position(|&end| solid < end);
        [run(x.1), run(y.1)]
    };
    let on_record = |pair: &[Told; 2]| held.get(pair).map_or(0, Vec::len);
    let lost = afresh
        .iter()
        .filter(|(pair, of)| on_record(pair) < of.len());
    let place = |solid| all.solids().position(|(k, _)| k == solid);
    let unread = runs.unread.iter().map(|finding| {
        let (x, y) = topo::census_finding_solids(all, finding).expect("a finding of two solids");
        BTreeSet::from([place(x), place(y)])
    });
    let unread: BTreeSet<_> = unread.collect();
    for (pair, _) in lost {
        assert!(
            unread.contains(&pair.each_ref().map(|x| Some(x.1)).into()),
            "{what}: {pair:?} touch, on no record, and nothing is said unread of the two"
        );
    }
    let before: Vec<usize> = (0..=runs.runs.len())
        .map(|k| runs.runs[..k].iter().map(|run| run.rows().len()).sum())
        .collect();
    // Whether a cell of the operand and `x` share a part as wide as the
    // narrower of the two: `x` is a piece of it, or what it went into. By
    // their boxes.
    let holds_part = |(kind, held): &(u8, Vec<[f64; 3]>), x: &Told| {
        let across = (0..3).filter_map(|k| {
            let held = held.iter().map(|q| (q[k] * 1e6).round() as i64);
            let own = x.2.iter().map(|p| p[k]);
            let lo = held.clone().min().max(own.clone().min());
            let hi = held.max().min(own.max());
            (lo <= hi).then_some(lo < hi)
        });
        let across: Vec<bool> = across.collect();
        across.len() == 3
            && across.iter().filter(|wide| **wide).count() >= usize::from(x.0.min(*kind))
    };
    for (pair, cites) in &held {
        for backing in cites.iter().flat_map(topo::Cites::iter) {
            match backing {
                topo::Backing::Decided(k) => {
                    let k = k as usize;
                    let Some(row) = k.checked_sub(before[runs.runs.len()]) else {
                        let run = before.windows(2).position(|w| w[0] <= k && k < w[1]);
                        assert_eq!(of_run(pair), [run, run], "{what}: {pair:?} cites row {k}");
                        continue;
                    };
                    let row = &runs.rows[row];
                    let mut cells: Vec<_> = (row.cells.iter())
                        .chain(row.more.iter().flatten())
                        .map(|&c| told(all, c))
                        .collect();
                    cells.sort();
                    let mine = pair.iter().all(|x| cells.contains(x));
                    assert!(mine, "{what}: {pair:?} cites {cells:?}");
                }
                topo::Backing::Carried { input, record } => {
                    let body = of[input as usize];
                    let row = &topo::FinishedBody::records(body).rows()[record as usize];
                    let [x, y] = row.record.cells().map(|c| (kind(c), corners(body, c)));
                    let [p, q] = pair;
                    assert!(
                        holds_part(&x, p) && holds_part(&y, q)
                            || holds_part(&x, q) && holds_part(&y, p),
                        "{what}: {pair:?} cites operand {input}'s record {record} of {x:?} \
                         and {y:?}"
                    );
                }
            }
        }
    }
}

/// `runs` is the rule's answer over the bricks `a` and `b`, solid by solid:
/// the whole, and what each solid of `a` left by itself.
fn assert_runs_by_the_rule(
    what: &str,
    verb: BooleanOp,
    (a, b): (&[Brick], &[Brick]),
    (body_a, body_b): (&AtRestBody<f64>, &AtRestBody<f64>),
    runs: &topo::SolidRuns<f64>,
) {
    let want = by_the_rule(verb, a, b);
    let got = runs.assembled.as_ref().map_or_else(Vec::new, volumes);
    assert!(
        same(&got, &want),
        "{what}: {got:?}, and the rule gives {want:?}"
    );
    let left: usize = runs
        .runs
        .iter()
        .map(|r| r.left.body().solids().count())
        .sum();
    assert_eq!(
        left,
        want.len(),
        "{what}: the runs' solids are the assembly's"
    );
    cites_what_it_holds(what, runs, [body_a, body_b]);
    records_what_the_runs_do(what, runs, [body_a, body_b]);
    let [solids_a, solids_b] =
        [body_a, body_b].map(|body| body.solids().map(|(s, _)| s).collect::<Vec<_>>());
    for (solid, _) in runs.assembled.iter().flat_map(|all| all.solids()) {
        let run = runs.run_of(solid);
        let run = run.unwrap_or_else(|| panic!("{what}: {solid:?} is of no run"));
        let from = runs.from.each_ref().map(|from| &from[&solid]);
        for (s, from) in from.iter().enumerate() {
            assert!(from.undecided.is_empty(), "{what}: {from:?}");
            assert!(
                from.solids.iter().all(|k| run.solids[s].contains(k)),
                "{what}: {from:?}"
            );
        }
        // Within the one solid of A that it says it comes of, and in a meet the
        // one of B.
        let one = |solids: &[topo::SolidKey], bricks: &[Brick], from: &topo::SolidFrom| {
            let from: Vec<_> = from.solids.iter().collect();
            let [own] = from[..] else {
                panic!("{what}: {solid:?} is a part of one solid, not of {from:?}");
            };
            bricks[solids.iter().position(|k| k == own).expect("its solid")]
        };
        let own = one(&solids_a, a, from[0]);
        let own = match verb {
            BooleanOp::Intersect => {
                let other = one(&solids_b, b, from[1]);
                [0, 1, 2].map(|k| (own[k].0.max(other[k].0), own[k].1.min(other[k].1)))
            }
            _ => own,
        };
        let all: &topo::Body<f64> = runs.assembled.as_ref().expect("it holds the solid");
        for face in all.faces_of_solid(solid).expect("a solid") {
            for (_, l, _) in all.face(face).expect("a face").loops() {
                let topo::LoopBoundary::Cycle { first } = l.boundary else {
                    continue;
                };
                for he in all.loop_cycle(first).expect("a loop") {
                    let start = all.get_half_edge(he).expect("a half-edge").start;
                    let p = topo::readback::vertex_point(all, start).expect("a vertex");
                    let within = [p.x, p.y, p.z].into_iter().zip(own);
                    let mut within = within.map(|(x, (lo, hi))| lo - 1e-9 < x && x < hi + 1e-9);
                    assert!(within.all(|x| x), "{what}: {solid:?} is not of {own:?}");
                }
            }
        }
    }
    for run in &runs.runs {
        let of = |solids: &[topo::SolidKey], named: &[topo::SolidKey], bricks: &[Brick]| {
            named
                .iter()
                .map(|s| {
                    bricks[solids
                        .iter()
                        .position(|k| k == s)
                        .expect("an operand's solid")]
                })
                .collect::<Vec<Brick>>()
        };
        let [read_a, read_b] = &run.solids;
        let (a, b) = (of(&solids_a, read_a, a), of(&solids_b, read_b, b));
        let want = by_the_rule(verb, &a, &b);
        let got = volumes(run.left.body());
        assert!(
            same(&got, &want),
            "{what}: the run of {read_a:?} and {read_b:?} left {got:?}, and the rule gives \
             {want:?}"
        );
        // Its naming is about the operands as they were handed in.
        if let topo::RunLeft::Made(out) = &run.left {
            let held = out.holdings.faces().filter_map(|(_, held)| held.faces());
            for &(place, face) in held.flatten() {
                assert!(
                    [body_a, body_b][place].get_face(face).is_some(),
                    "{what}: a run names operand {place}'s {face:?}"
                );
            }
        }
    }
}

/// **A cut and a meet of overlapping pieces, piece by piece**: a wall of the
/// tool inside both pieces is left once with each, a piece the tool does not
/// reach stands as it is, and a meet of two pairs is four meets. Each refuses
/// or cannot be stated in one run.
#[test]
fn a_boolean_by_solid_leaves_each_piece_its_own() {
    let crossed: [Brick; 2] = [
        [(-3.0, 3.0), (-0.5, 0.5), (0.0, 1.0)],
        [(-0.5, 0.5), (-3.0, 3.0), (0.25, 1.25)],
    ];
    let rows: [(&str, &[Brick], &[Brick]); 6] = [
        (
            "a post through both",
            &crossed,
            &[[(-0.2, 0.2), (-0.2, 0.2), (-1.0, 2.0)]],
        ),
        (
            "a tool over the crossing",
            &crossed,
            &[[(-1.5, 1.5), (-1.5, 1.5), (0.5, 2.5)]],
        ),
        (
            "a slab through one",
            &crossed,
            &[[(1.0, 1.5), (-1.0, 1.0), (-1.0, 2.0)]],
        ),
        (
            "a tool that reaches neither",
            &crossed,
            &[[(1.0, 1.5), (1.0, 1.5), (5.0, 6.0)]],
        ),
        (
            "three pieces, one apart",
            &[crossed[0], crossed[1], [(2.0, 2.5), (2.0, 2.5), (0.0, 1.0)]],
            &[[(-0.2, 2.25), (-0.2, 2.25), (-1.0, 2.0)]],
        ),
        (
            "two pairs",
            &crossed,
            &[
                [(-1.0, 1.0), (-1.0, 1.0), (0.4, 0.9)],
                [(-0.3, 2.0), (-0.3, 2.0), (0.1, 0.7)],
            ],
        ),
    ];
    for (what, a, b) in rows {
        let (body_a, body_b) = (bricks(a), bricks(b));
        for verb in [BooleanOp::Subtract, BooleanOp::Intersect] {
            for (x, y, side_x, side_y) in [(a, b, &body_a, &body_b), (b, a, &body_b, &body_a)] {
                let what = format!("{what}, {verb:?} of {x:?} and {y:?}");
                let runs = by_solid(verb, side_x, side_y)
                    .unwrap_or_else(|e| panic!("{what}: refused {e:?}"));
                assert_runs_by_the_rule(&what, verb, (x, y), (side_x, side_y), &runs);
            }
        }
    }
}

/// **A union joins its tool to the pieces that it fuses with, and leaves the
/// others standing**: a block at one bar's end makes one solid of the two and
/// leaves the other bar, whose overlap with the first is the operand's finding
/// and is not said again. A
/// block that would fuse both bars refuses naming them, and one run over the
/// three builds nothing. One in neither stands beside them.
#[test]
fn a_union_by_solid_joins_what_it_fuses_and_refuses_to_fuse_an_overlap() {
    let bars: [Brick; 2] = [
        [(-3.0, 3.0), (-0.5, 0.5), (0.0, 1.0)],
        [(-0.5, 0.5), (-3.0, 3.0), (0.25, 1.25)],
    ];
    let body = bricks(&bars);
    let solids: Vec<_> = body.solids().map(|(solid, _)| solid).collect();
    let end = bricks(&[[(2.0, 4.0), (-1.0, 1.0), (0.5, 2.0)]]);
    // 6 + 6, less 0.5 shared.
    let (joined, bar) = (11.5, 6.0);
    for flipped in [false, true] {
        let (x, y) = if flipped {
            (&end, &body)
        } else {
            (&body, &end)
        };
        let runs = by_solid(BooleanOp::Union, x, y).expect("it builds");
        let all = runs.assembled.as_ref().expect("a body");
        assert!(
            same(&volumes(all), &[(bar, 1), (joined, 1)]),
            "{:?}",
            volumes(all)
        );
        assert!(runs.rows.is_empty(), "{:?}", runs.rows);
        assert!(runs.unread.is_empty(), "{:?}", runs.unread);
        let of_bars = usize::from(flipped);
        let read: Vec<_> = runs
            .runs
            .iter()
            .map(|r| r.solids[of_bars].clone())
            .collect();
        assert_eq!(read, [vec![solids[0]], vec![solids[1]]]);
    }
    let over = bricks(&[[(-1.5, 1.5), (-1.5, 1.5), (0.5, 2.5)]]);
    for (x, y, side) in [(&body, &over, Operand::A), (&over, &body, Operand::B)] {
        match by_solid(BooleanOp::Union, x, y).map(drop) {
            Err(BooleanError::SolidsOverlap {
                operand,
                solids: named,
                unread: None,
            }) => assert_eq!((operand, &named[..]), (side, &solids[..])),
            other => panic!("{side:?}: refuses SolidsOverlap, got {other:?}"),
        }
        assert!(op(BooleanOp::Union, x, y).is_err(), "{side:?}");
    }
    let far = bricks(&[[(8.0, 9.0), (8.0, 9.0), (8.0, 9.0)]]);
    let runs = by_solid(BooleanOp::Union, &body, &far).expect("it builds");
    assert!(
        runs.runs
            .iter()
            .all(|r| matches!(r.left, topo::RunLeft::Stands { .. })),
        "nothing is joined"
    );
    assert!(same(
        &volumes(&runs.assembled.unwrap()),
        &[(1.0, 1), (bar, 1), (bar, 1)]
    ));
}

/// Every backing of every record of `body` that is of two faces.
fn seats(body: &AtRestBody<f64>) -> Vec<topo::Backing> {
    let records = topo::FinishedBody::records(body);
    let of_faces = records.rows().iter().filter(|row| {
        matches!(
            row.record.cells(),
            [topo::Cell::Face(_), topo::Cell::Face(_)]
        )
    });
    of_faces.flat_map(|row| row.cites.iter()).collect()
}

/// **A record between two solids of one operand is carried, and not decided
/// again**: two blocks resting on each other, a post cut through both, in one
/// run as the pair Boolean's. Beside a third block that overlaps one of them
/// that one is cut by itself, so two runs read the seat, and the record of
/// what is left of it cites the operand's.
#[test]
fn a_rest_between_two_pieces_outlives_a_cut_by_solid() {
    let stacked: [Brick; 2] = [
        [(0.0, 3.0), (0.0, 3.0), (0.0, 1.0)],
        [(0.0, 3.0), (0.0, 3.0), (1.0, 2.0)],
    ];
    let third: Brick = [(2.0, 5.0), (1.0, 2.0), (0.2, 0.8)];
    let post: [Brick; 1] = [[(0.5, 1.0), (0.5, 1.0), (-1.0, 3.0)]];
    for (a, runs_want) in [
        (stacked.to_vec(), 1),
        ([stacked[0], stacked[1], third].to_vec(), 3),
    ] {
        let (body_a, body_b) = (bricks(&a), bricks(&post));
        assert_eq!(seats(&body_a).len(), 1);
        let runs = by_solid(BooleanOp::Subtract, &body_a, &body_b).expect("it builds");
        assert_eq!(runs.runs.len(), runs_want);
        assert_runs_by_the_rule(
            "a post",
            BooleanOp::Subtract,
            (&a, &post),
            (&body_a, &body_b),
            &runs,
        );
        assert!(runs.rows.is_empty(), "decided nothing: {:?}", runs.rows);
        assert!(runs.unread.is_empty(), "{:?}", runs.unread);
        let seat = topo::Backing::Carried {
            input: 0,
            record: 0,
        };
        assert_eq!(seats(&runs.assembled.unwrap()), [seat]);
    }
}

/// **What an operand holds between its pieces is kept and cited whichever
/// operand it is, and whichever runs read it**: two bricks that rest on each
/// other and two that touch along an edge, a piece that overlaps the first of
/// each, and a slab across. Met with the slab in either order, and cut by it,
/// every record cites the operand's and nothing is decided. A tool that
/// reaches neither of the two leaves them standing in one run, their record
/// with them.
#[test]
fn a_record_between_pieces_is_kept_from_either_operand() {
    let resting: [Brick; 2] = [
        [(0.0, 3.0), (0.0, 3.0), (0.0, 1.0)],
        [(0.0, 3.0), (0.0, 3.0), (1.0, 2.0)],
    ];
    let along: [Brick; 2] = [
        [(0.0, 3.0), (0.0, 1.5), (0.0, 1.0)],
        [(0.0, 3.0), (1.5, 3.0), (1.0, 2.0)],
    ];
    let over: Brick = [(-0.5, 0.5), (0.4, 0.8), (0.3, 0.6)];
    let slab: Brick = [(1.0, 2.0), (-1.0, 4.0), (-1.0, 3.0)];
    for (what, two) in [("resting", resting), ("along an edge", along)] {
        let pieces = [two[0], two[1], over];
        let (a, t) = (bricks(&pieces), bricks(&[slab]));
        let held = told_records(&a);
        assert!(!held.is_empty(), "{what}: the premise");
        for (verb, x, y, s) in [
            (BooleanOp::Subtract, (&pieces[..], &a), (&[slab][..], &t), 0),
            (BooleanOp::Intersect, (&pieces, &a), (&[slab], &t), 0),
            (BooleanOp::Intersect, (&[slab], &t), (&pieces, &a), 1),
        ] {
            let what = format!("{what}, {verb:?}, operand {s}");
            let runs = by_solid(verb, x.1, y.1).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert_runs_by_the_rule(&what, verb, (x.0, y.0), (x.1, y.1), &runs);
            assert!(runs.rows.is_empty(), "{what}: {:?}", runs.rows);
            assert!(runs.unread.is_empty(), "{what}: {:?}", runs.unread);
            let records = topo::FinishedBody::records(runs.assembled.as_ref().unwrap());
            assert!(!records.is_empty(), "{what}");
            let of_s = |b| matches!(b, topo::Backing::Carried { input, .. } if input == s);
            assert!(
                records.cites().flat_map(topo::Cites::iter).all(of_s),
                "{what}: {records:?}"
            );
        }
        // The bar that overlaps, and a tool in it alone.
        let apart = [
            two[0],
            two[1],
            [(8.0, 9.0), (0.0, 1.0), (0.0, 1.0)],
            [(8.5, 9.5), (0.2, 0.8), (0.2, 0.8)],
        ];
        let post: Brick = [(8.6, 8.8), (0.4, 0.6), (-1.0, 2.0)];
        let (a, t) = (bricks(&apart), bricks(&[post]));
        let runs = by_solid(BooleanOp::Subtract, &a, &t).unwrap();
        let what = format!("{what}, out of reach");
        assert_runs_by_the_rule(
            &what,
            BooleanOp::Subtract,
            (&apart, &[post]),
            (&a, &t),
            &runs,
        );
        assert!(
            runs.runs.iter().any(|run| {
                matches!(run.left, topo::RunLeft::Stands { .. }) && run.solids[0].len() == 2
            }),
            "{what}: the premise"
        );
        let left = told_records(runs.assembled.as_ref().unwrap());
        assert_eq!(left.len(), held.len(), "{what}");
    }
}

/// **A record on an edge that a union extends is carried from either
/// operand**: `u` touches `p` along an edge, and `t` flush with `p` makes that
/// edge one with its own. `s` over `p` keeps the two in runs of their own.
#[test]
fn a_record_on_an_edge_that_a_union_extends_is_carried() {
    let p: Brick = [(0.0, 2.0), (0.0, 2.0), (0.0, 1.0)];
    let s: Brick = [(0.0, 1.0), (0.0, 1.0), (0.0, 2.0)];
    let u: Brick = [(0.0, 1.0), (2.0, 3.0), (1.0, 2.0)];
    let t: Brick = [(2.0, 4.0), (0.0, 2.0), (0.0, 1.0)];
    for (what, pieces) in [("alone", vec![p, u]), ("with an overlap", vec![p, s, u])] {
        let (a, b) = (bricks(&pieces), bricks(&[t]));
        let held = topo::FinishedBody::records(&a).rows().len();
        for (x, y, input) in [(&a, &b, 0), (&b, &a, 1)] {
            let runs = by_solid(BooleanOp::Union, x, y).unwrap();
            let all = runs.assembled.as_ref().unwrap();
            let records = topo::FinishedBody::records(all);
            let cited: BTreeSet<_> = records.cites().flat_map(topo::Cites::iter).collect();
            let own = (0..held).map(|k| topo::Backing::Carried {
                input,
                record: u32::try_from(k).unwrap(),
            });
            assert_eq!(cited, own.collect(), "{what}, operand {input}");
            assert!(runs.rows.is_empty(), "{what}: {:?}", runs.rows);
            assert!(runs.unread.is_empty(), "{what}: {:?}", runs.unread);
            records_what_the_runs_do(what, &runs, [x, y]);
        }
    }
}

/// **A record that a later run decided cites that run's own row**: two bricks
/// that rest on each other, read in one run that puts the corners of the cut on
/// their rest on record, after two overlapping ones of which the tool is flush
/// with the first, whose run decides a row before it.
#[test]
fn a_record_of_a_later_run_cites_a_row_of_that_run() {
    let pieces: [Brick; 4] = [
        [(20.0, 22.0), (0.0, 2.0), (0.0, 2.0)],
        [(21.0, 23.0), (0.5, 1.5), (0.5, 1.5)],
        [(3.0, 4.0), (2.0, 4.0), (2.0, 3.0)],
        [(1.0, 3.0), (2.0, 3.0), (1.0, 3.0)],
    ];
    let tool: [Brick; 3] = [
        [(1.1, 3.2), (1.3, 4.4), (2.15, 3.3)],
        [(3.25, 4.5), (3.05, 4.6), (2.07, 3.7)],
        [(20.4, 20.8), (0.6, 0.9), (1.0, 2.0)],
    ];
    let (a, t) = (bricks(&pieces), bricks(&tool));
    let runs = by_solid(BooleanOp::Subtract, &a, &t).expect("it builds");
    let what = "a later run";
    assert_runs_by_the_rule(what, BooleanOp::Subtract, (&pieces, &tool), (&a, &t), &runs);
    let [first, .., last] = &runs.runs[..] else {
        panic!("several runs");
    };
    assert!(!first.rows().is_empty(), "the premise: a row before");
    assert_eq!(last.solids[0].len(), 2, "the premise: the two that rest");
    let before: usize = runs.runs[..runs.runs.len() - 1]
        .iter()
        .map(|run| run.rows().len())
        .sum();
    let records = topo::FinishedBody::records(runs.assembled.as_ref().unwrap());
    let decided = records.cites().flat_map(topo::Cites::iter);
    let decided = decided.filter_map(|b| match b {
        topo::Backing::Decided(k) => Some(k as usize),
        topo::Backing::Carried { .. } => None,
    });
    let decided: Vec<usize> = decided.collect();
    assert!(!decided.is_empty(), "the premise: it decided a corner");
    assert!(
        decided.iter().all(|&k| k >= before),
        "{decided:?}, {before}"
    );
}

/// **Two pieces that overlap in one place and rest in another are cut each by
/// itself, and the rest is carried**: a bridge with one foot sunk in a slab and
/// the other resting on it. A post through the resting foot divides the seat,
/// one through the sunk foot does not reach it, and one that takes the whole
/// resting foot away takes the record with it.
#[test]
fn a_rest_beside_an_overlap_outlives_a_cut_by_solid() {
    let mut bridge = brick(&[(0.0, 1.0), (0.0, 1.0), (0.0, 2.0)]);
    for foot in [
        [(0.0, 4.0), (0.0, 1.0), (1.5, 2.0)],
        [(3.0, 4.0), (0.0, 1.0), (-0.5, 2.0)],
    ] {
        let BooleanResult::Body(joined) = op(BooleanOp::Union, &bridge, &brick(&foot)).unwrap()
        else {
            panic!("a bridge");
        };
        bridge = joined.body;
    }
    let slab = brick(&[(-1.0, 5.0), (-1.0, 2.0), (-1.0, 0.0)]);
    let both = assembled(&[bridge, slab]);
    let [seat] = seats(&both)[..] else {
        panic!("the premise: one seat, got {:?}", seats(&both));
    };
    assert!(matches!(seat, topo::Backing::Decided(_)));
    let at = topo::FinishedBody::records(&both).rows();
    let at = at.iter().position(|row| {
        matches!(
            row.record.cells(),
            [topo::Cell::Face(_), topo::Cell::Face(_)]
        )
    });
    let seat = topo::Backing::Carried {
        input: 0,
        record: u32::try_from(at.unwrap()).unwrap(),
    };
    // The bridge's 2 + 1.5 + 2, less the two corners the deck shares, and the
    // slab's 18.
    let (of_bridge, of_slab) = (2.0 + 1.0 + 2.5, 18.0);
    for (what, post, less, left) in [
        (
            "the resting foot",
            [(0.2, 0.8), (0.2, 0.8), (-2.0, 3.0)],
            [0.72, 0.36],
            1,
        ),
        (
            "the sunk foot",
            [(3.2, 3.8), (0.2, 0.8), (-2.0, 3.0)],
            [0.9, 0.36],
            1,
        ),
        (
            "the whole foot",
            [(-0.5, 1.5), (-0.5, 1.5), (-2.0, 1.0)],
            [1.0, 4.0],
            0,
        ),
    ] {
        let post = brick(&post);
        let runs = by_solid(BooleanOp::Subtract, &both, &post)
            .unwrap_or_else(|e| panic!("{what}: refused {e:?}"));
        assert_eq!(runs.runs.len(), 2, "{what}");
        cites_what_it_holds(what, &runs, [&both, &post]);
        let all = runs.assembled.as_ref().unwrap();
        let want = [(of_bridge - less[0], 1), (of_slab - less[1], 1)];
        assert!(same(&volumes(all), &want), "{what}: {:?}", volumes(all));
        assert_eq!(seats(all), vec![seat; left], "{what}");
        assert!(runs.unread.is_empty(), "{what}: {:?}", runs.unread);
    }
}

/// **A touch that a cut makes between two pieces is its own decision**: two
/// blocks that overlap in a corner, the corner cut away, touch along a line
/// after. The operand holds no record of it.
#[test]
fn a_touch_that_a_cut_by_solid_makes_is_recorded_as_its_own() {
    let blocks: [Brick; 2] = [
        [(0.0, 2.0), (0.0, 2.0), (0.0, 1.0)],
        [(1.0, 3.0), (1.0, 3.0), (0.0, 1.0)],
    ];
    let corner: [Brick; 1] = [[(1.0, 4.0), (-1.0, 2.0), (-1.0, 2.0)]];
    let (a, t) = (bricks(&blocks), bricks(&corner));
    let runs = by_solid(BooleanOp::Subtract, &a, &t).expect("it builds");
    let what = "the corner";
    assert_runs_by_the_rule(
        what,
        BooleanOp::Subtract,
        (&blocks, &corner),
        (&a, &t),
        &runs,
    );
    let all = runs.assembled.as_ref().unwrap();
    let records = topo::FinishedBody::records(all);
    assert!(records.edge_edge().count() == 1, "{records:?}");
    assert!(!runs.rows.is_empty());
    let before: usize = runs.runs.iter().map(|run| run.rows().len()).sum();
    let own = |b: topo::Backing| matches!(b, topo::Backing::Decided(k) if k as usize >= before);
    assert!(
        records.cites().flat_map(topo::Cites::iter).all(own),
        "{records:?}"
    );
    assert!(runs.unread.is_empty(), "{:?}", runs.unread);
}

/// **A touch on what a face grew by is the operation's own**: a block joined
/// flush to one of two pieces that overlap, so that its top is one face with the
/// piece's, and the other piece, which hangs over the block and meets that top
/// along an edge. No operand holds the touch. Red where the grown face is taken
/// for the piece's own: neither cell is then the union's, and nothing asks.
#[test]
fn a_touch_on_what_a_union_added_to_a_face_is_its_own() {
    let low = brick(&[(0.0, 2.0), (0.0, 2.0), (-1.0, 2.0)]);
    let hook = prism(&[
        (0.5, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (3.0, 2.0),
        (3.0, 4.0),
        (0.5, 4.0),
    ]);
    let block = brick(&[(2.0, 4.0), (0.0, 2.0), (-1.0, 2.0)]);
    for pieces in [[low.clone(), hook.clone()], [hook, low]] {
        let pieces = assembled(&pieces);
        for (a, b) in [(&pieces, &block), (&block, &pieces)] {
            let runs = by_solid(BooleanOp::Union, a, b).expect("it builds");
            let all = runs.assembled.as_ref().unwrap();
            // The two blocks' 24; the hook's 0.5 × 3, and what hangs over.
            assert!(
                same(&volumes(all), &[(4.5, 1), (24.0, 1)]),
                "{:?}",
                volumes(all)
            );
            let records = topo::FinishedBody::records(all);
            assert!(!runs.rows.is_empty(), "{records:?}");
            assert!(!records.rows().is_empty());
            assert!(runs.unread.is_empty(), "{:?}", runs.unread);
        }
    }
}

/// How many touches `out` has on record between its solids.
fn between(out: &AtRestBody<f64>) -> usize {
    let records = told_records(out);
    let between = records.iter().filter(|([x, y], _)| x.1 != y.1);
    between.map(|(_, of)| of.len()).sum()
}

/// **A touch between a solid of A and a solid of B is the operation's to
/// decide, though it left both as they were**: a block that touches a cube
/// along an edge or at a corner and joins nothing, with two pieces that
/// overlap in either operand, beside the cube or far off; and a block that
/// joins one of two overlapping pieces and touches the other. Red where the
/// gate takes a pair of cells that were kept as they were for one that an
/// operand holds.
#[test]
fn a_touch_between_the_operands_of_a_union_by_solid_is_recorded() {
    let cube: Brick = [(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)];
    let bar: Brick = [(-3.0, 1.0), (0.5, 1.5), (0.5, 1.5)];
    let far: [Brick; 2] = [
        [(20.0, 22.0), (0.0, 2.0), (0.0, 2.0)],
        [(21.0, 23.0), (0.5, 1.5), (0.5, 1.5)],
    ];
    let along: Brick = [(2.0, 3.0), (2.0, 3.0), (0.5, 1.5)];
    let corner: Brick = [(2.0, 3.0), (2.0, 3.0), (2.0, 3.0)];
    for (what, t, touches) in [("an edge", along, 3), ("a corner", corner, 1)] {
        let (one, alone) = (bricks(&[cube]), bricks(&[t]));
        let BooleanResult::Body(run) = op(BooleanOp::Union, &one, &alone).unwrap() else {
            panic!("a union is never empty");
        };
        assert_eq!(between(&run.body), touches, "{what}: the premise");
        for (where_, a, b) in [
            ("a bar in the cube", vec![cube, bar], vec![t]),
            ("two far off", vec![cube, far[0], far[1]], vec![t]),
            (
                "two far off, with the block",
                vec![cube],
                vec![t, far[0], far[1]],
            ),
        ] {
            let (x, y) = (bricks(&a), bricks(&b));
            let (over_a, over_b) = (usize::from(overlap(&a)), usize::from(overlap(&b)));
            for (x, y) in [(&x, &y), (&y, &x)] {
                let what = format!("{what}, {where_}");
                let runs = by_solid(BooleanOp::Union, x, y).unwrap();
                assert!(runs.runs.len() > 1, "{what}: the premise");
                records_what_the_runs_do(&what, &runs, [x, y]);
                let all = runs.assembled.as_ref().unwrap();
                // The overlapping pair crosses in no edge or corner of the two.
                assert_eq!(over_a + over_b, 1, "{what}");
                assert_eq!(between(all), touches, "{what}");
                assert!(!runs.rows.is_empty(), "{what}: decided here");
                assert!(runs.unread.is_empty(), "{what}: {:?}", runs.unread);
                // What is built on it reads a body whose touches are all on record.
                let lid = brick(&[(1.5, 2.5), (1.5, 2.5), (1.75, 2.25)]);
                let far = brick(&[(50.0, 51.0), (0.0, 1.0), (0.0, 1.0)]);
                let next = if touches == 3 { &far } else { &lid };
                let _ = by_solid(BooleanOp::Union, all, next)
                    .unwrap_or_else(|e| panic!("{what}: the next refused {e:?}"));
            }
        }
    }
    let hook = prism(&[
        (0.5, 0.5),
        (1.0, 0.5),
        (1.0, 3.0),
        (5.0, 3.0),
        (5.0, 3.5),
        (0.5, 3.5),
    ]);
    let low = brick(&[(0.0, 2.0), (0.0, 2.0), (-1.0, 2.0)]);
    let pieces = assembled(&[hook, low]);
    let t = brick(&[(2.0, 4.0), (2.0, 3.2), (0.2, 0.8)]);
    for (x, y) in [(&pieces, &t), (&t, &pieces)] {
        let runs = by_solid(BooleanOp::Union, x, y).unwrap();
        assert_eq!(runs.runs.len(), 2);
        records_what_the_runs_do("a joined block", &runs, [x, y]);
        assert_eq!(between(runs.assembled.as_ref().unwrap()), 3);
        assert!(runs.unread.is_empty(), "{:?}", runs.unread);
    }
}

/// **So is one of a meet**: two pairs that overlap, where a piece of A rests
/// on a piece of B over a whole face, which bounds what each leaves within the
/// other pair's. What of the four meets overlaps is the operands' and is said
/// nowhere.
#[test]
fn a_rest_between_the_operands_of_a_meet_by_solid_is_recorded() {
    let a: [Brick; 2] = [
        [(-2.0, 0.0), (0.0, 1.0), (0.0, 1.0)],
        [(-1.0, 3.0), (-1.0, 2.0), (-1.0, 2.0)],
    ];
    let b: [Brick; 2] = [
        [(-3.0, 1.0), (-1.0, 2.0), (-1.0, 2.0)],
        [(0.0, 2.0), (0.0, 1.0), (0.0, 1.0)],
    ];
    let (x, y) = (bricks(&a), bricks(&b));
    for (a, b, x, y) in [(&a, &b, &x, &y), (&b, &a, &y, &x)] {
        let runs = by_solid(BooleanOp::Intersect, x, y).unwrap();
        assert_runs_by_the_rule("the meets", BooleanOp::Intersect, (a, b), (x, y), &runs);
        let all = runs.assembled.as_ref().unwrap();
        assert!(!runs.rows.is_empty(), "{:?}", told_records(all));
        assert!(!seats(all).is_empty(), "{:?}", told_records(all));
        assert!(runs.unread.is_empty(), "{:?}", runs.unread);
    }
}

/// **A solid inside both of two overlapping pieces joins neither to the
/// other**: the assembly comes back as it was, and each piece says that it
/// holds the block. One that stands out of either would fuse the two, and
/// refuses.
#[test]
fn a_union_with_a_solid_inside_both_of_two_overlapping_pieces_leaves_them() {
    let pieces: [Brick; 2] = [
        [(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)],
        [(1.0, 3.0), (0.2, 1.8), (0.2, 1.8)],
    ];
    let a = bricks(&pieces);
    for (what, t, leaves) in [
        ("in both", [(1.2, 1.8), (0.5, 1.5), (0.5, 1.5)], true),
        ("out of one", [(0.8, 1.8), (0.5, 1.5), (0.5, 1.5)], false),
        ("out of both", [(1.2, 1.8), (0.5, 1.5), (-0.5, 1.5)], false),
    ] {
        let b = bricks(&[t]);
        for (flipped, x, y) in [(false, &a, &b), (true, &b, &a)] {
            let runs = by_solid(BooleanOp::Union, x, y);
            if !leaves {
                assert!(
                    matches!(runs, Err(BooleanError::SolidsOverlap { unread: None, .. })),
                    "{what}: {runs:?}"
                );
                continue;
            }
            let runs = runs.unwrap_or_else(|e| panic!("{what}: refused {e:?}"));
            assert!(same(
                &volumes(runs.assembled.as_ref().unwrap()),
                &volumes(&a)
            ));
            let mut of = [(&pieces[..], &a), (&[t][..], &b)];
            if flipped {
                of.reverse();
            }
            assert_joins_what_it_says(what, of, &runs);
            let held = &runs.from[usize::from(!flipped)];
            assert!(held.values().all(|from| from.solids.len() == 1), "{held:?}");
            assert!(runs.rows.is_empty() && runs.unread.is_empty());
        }
    }
    // One that fills a hollow of the first adds to it.
    let t = brick(&[(1.0, 2.0), (1.0, 2.0), (1.0, 2.0)]);
    let BooleanResult::Body(hollow) =
        op(BooleanOp::Subtract, &brick(&[(0.0, 4.0); 3]), &t).unwrap()
    else {
        panic!("a cube with a hollow");
    };
    let a = assembled(&[hollow.body, brick(&[(0.5, 3.0); 3])]);
    let runs = by_solid(BooleanOp::Union, &a, &t);
    assert!(
        matches!(runs, Err(BooleanError::SolidsOverlap { unread: None, .. })),
        "{runs:?}"
    );
}

/// **The corners that a cut makes on the bound of a rest are the rest's**: two
/// bricks that rest on each other, cut through the rest, in one run, and in
/// three beside a brick that overlaps one of them. The one run puts each such
/// corner on record besides, and the three do not, as no census does: the
/// record of the two faces, which meet over an area, holds what lies on its
/// bound. Nothing is unread.
#[test]
fn the_corners_on_the_bound_of_a_rest_are_held_by_its_record() {
    let rest: [Brick; 2] = [
        [(3.0, 4.0), (2.0, 4.0), (2.0, 3.0)],
        [(1.0, 3.0), (2.0, 3.0), (1.0, 3.0)],
    ];
    let third: Brick = [(3.3, 4.7), (2.2, 3.6), (2.4, 5.0)];
    let tool: [Brick; 2] = [
        [(1.1, 3.2), (1.3, 4.4), (2.15, 3.3)],
        [(3.25, 4.5), (3.05, 4.6), (2.07, 3.7)],
    ];
    let t = bricks(&tool);
    // The records between what is left of the two that rest.
    let between = |of: &[Brick], runs_want: usize| {
        let a = bricks(of);
        let runs = by_solid(BooleanOp::Subtract, &a, &t).expect("it builds");
        assert_eq!(runs.runs.len(), runs_want);
        assert_runs_by_the_rule("a rest", BooleanOp::Subtract, (of, &tool), (&a, &t), &runs);
        assert!(runs.unread.is_empty(), "{:?}", runs.unread);
        let all = runs.assembled.as_ref().unwrap();
        let first: Vec<_> = a.solids().take(2).map(|(k, _)| k).collect();
        let of_the_two = all.solids().map(|(k, _)| {
            let from = &runs.from[0][&k].solids;
            first.iter().any(|k| from.contains(k))
        });
        let of_the_two: Vec<bool> = of_the_two.collect();
        let mut told = told_records(all);
        told.retain(|[x, y], _| x.1 != y.1 && of_the_two[x.1] && of_the_two[y.1]);
        let corners = |[x, y]: [Told; 2]| [(x.0, x.2), (y.0, y.2)];
        told.into_keys().map(corners).collect::<BTreeSet<_>>()
    };
    let one = between(&rest, 1);
    let three = between(&[rest[0], rest[1], third], 3);
    assert!(three.is_subset(&one) && three.len() < one.len());
    let area = three.iter().find(|[x, y]| x.0 == 2 && y.0 == 2);
    let [x, y] = area.expect("the rest itself");
    // Where the two faces meet: what each spans, on x = 3.
    let span = |k: usize| {
        let of = |x: &[[i64; 3]]| (x.iter().map(|p| p[k]).min(), x.iter().map(|p| p[k]).max());
        let (x, y) = (of(&x.1), of(&y.1));
        (x.0.max(y.0), x.1.min(y.1))
    };
    for [p, q] in one.difference(&three) {
        assert!(p.0 == 0, "a corner: {p:?} on {q:?}");
        for k in 0..3 {
            let (lo, hi) = span(k);
            let at = Some(p.1[0][k]);
            assert!(lo <= at && at <= hi, "{p:?} is not of the rest");
        }
    }
}

/// **A solid that no face of an operand tells of still says which solid it
/// comes from**: a block inside one of two pieces, united with them and met
/// with them, and what is left of one piece in the cavity of a tool. Each in a
/// run that reads one solid of the operand and in one that reads two. Red
/// where a solid comes from what its faces hold alone.
#[test]
fn a_solid_that_no_face_tells_of_says_what_it_comes_from() {
    let low: Brick = [(0.0, 2.0), (0.0, 2.0), (0.0, 2.0)];
    let over: Brick = [(-3.0, 1.0), (0.5, 1.5), (0.5, 1.5)];
    let far: Brick = [(10.0, 12.0), (0.0, 2.0), (0.0, 2.0)];
    let inside: Brick = [(1.2, 1.8), (0.6, 0.9), (0.6, 0.9)];
    let t = bricks(&[inside]);
    let BooleanResult::Body(hollow) =
        op(BooleanOp::Subtract, &bricks(&[[(-20.0, 20.0); 3]]), &t).unwrap()
    else {
        panic!("a block with a cavity");
    };
    for (what, pieces) in [
        ("alone", vec![low]),
        ("beside another", vec![far, low]),
        ("another beside", vec![low, far]),
        ("over another", vec![over, low]),
    ] {
        let a = bricks(&pieces);
        let at = pieces.iter().position(|b| *b == low).unwrap();
        let of_low = BTreeSet::from([a.solids().nth(at).unwrap().0]);
        let one = |from: &BTreeMap<topo::SolidKey, topo::SolidFrom>, solids: &BTreeSet<_>| {
            let of = from.values().filter(|from| from.solids == *solids).count();
            assert!(
                from.values().all(|from| from.undecided.is_empty()),
                "{what}"
            );
            of
        };
        let of_t: BTreeSet<_> = t.solids().map(|(k, _)| k).collect();
        let runs = by_solid(BooleanOp::Union, &a, &t).unwrap();
        assert_joins_what_it_says(what, [(&pieces, &a), (&[inside], &t)], &runs);
        for (x, y, s) in [(&a, &t, 0), (&t, &a, 1)] {
            let runs = by_solid(BooleanOp::Intersect, x, y).unwrap();
            assert_eq!(runs.assembled.unwrap().solids().count(), 1, "{what}");
            assert_eq!(one(&runs.from[s], &of_low), 1, "{what}: {:?}", runs.from);
            assert_eq!(one(&runs.from[1 - s], &of_t), 1, "{what}: {:?}", runs.from);
        }
        let runs = by_solid(BooleanOp::Subtract, &a, &hollow.body).unwrap();
        assert_eq!(runs.runs.len(), 1, "{what}: one piece leaves something");
        assert_eq!(runs.assembled.unwrap().solids().count(), 1, "{what}");
        assert_eq!(one(&runs.from[0], &of_low), 1, "{what}: {:?}", runs.from);
    }
}

/// **Where neither a face nor a point says what a solid comes from, it is said
/// which solids it may be**: a square prism inside a box, its upright edges on
/// the box's walls, met and united with the box beside an L whose own box holds
/// the prism's, and another brick far off, which is ruled out.
#[test]
fn a_solid_with_every_corner_on_a_wall_says_which_it_may_come_from() {
    let turned = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    let turned = prism_over(&turned, (0.5, 1.5));
    let ell = [
        (3.0, -1.0),
        (4.0, -1.0),
        (4.0, 4.0),
        (-1.0, 4.0),
        (-1.0, 3.0),
        (3.0, 3.0),
    ];
    let all = assembled(&[
        brick(&[(0.0, 2.0); 3]),
        prism_over(&ell, (0.0, 2.0)),
        brick(&[(100.0, 101.0), (0.0, 1.0), (0.0, 1.0)]),
    ]);
    let of_all: Vec<_> = all.solids().map(|(k, _)| k).collect();
    let near = BTreeSet::from([of_all[0], of_all[1]]);
    let of_turned: BTreeSet<_> = turned.solids().map(|(k, _)| k).collect();
    for (x, y, s) in [(&all, &turned, 0), (&turned, &all, 1)] {
        let runs = by_solid(BooleanOp::Intersect, x, y).unwrap();
        let from = |s: usize| runs.from[s].values().collect::<Vec<_>>();
        let [met] = from(s)[..] else {
            panic!("the prism alone is left: {:?}", runs.from);
        };
        assert!(met.solids.is_empty(), "{met:?}");
        assert_eq!(met.undecided, near, "operand {s}");
        let [own] = from(1 - s)[..] else {
            panic!("the prism alone is left: {:?}", runs.from);
        };
        assert_eq!((&own.solids, own.undecided.len()), (&of_turned, 0));

        let runs = by_solid(BooleanOp::Union, x, y).unwrap();
        assert_eq!(runs.runs.len(), 1, "one run reads all three");
        for (solid, from) in &runs.from[s] {
            let own: Vec<_> = from.solids.iter().copied().collect();
            let may: BTreeSet<_> = if near.is_superset(&from.solids) {
                of_turned.clone()
            } else {
                BTreeSet::new()
            };
            assert_eq!((own.len(), from.undecided.len()), (1, 0), "{from:?}");
            let other = &runs.from[1 - s][solid];
            assert_eq!(other.undecided, may, "of {own:?}");
            assert!(other.solids.is_empty(), "{other:?}");
        }
        assert_eq!(runs.from[s].len(), 3, "each of the three stands");
    }
}

/// **A pair that no reading decides needs no decision**: two bricks four ε into
/// each other are cut each by itself, where one run refuses them.
#[test]
fn a_pair_that_no_reading_decides_is_cut_each_by_itself() {
    let past = 4.0 * Tol::witness().eps();
    let pair = bricks(&[
        [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
        [(1.0 - past, 2.0), (0.0, 1.0), (0.0, 1.0)],
    ]);
    let across = brick(&[(0.5, 1.5), (-1.0, 0.5), (-1.0, 0.5)]);
    assert!(op(BooleanOp::Subtract, &pair, &across).is_err());
    let runs = by_solid(BooleanOp::Subtract, &pair, &across).expect("it builds");
    let left: Vec<_> = runs
        .runs
        .iter()
        .map(|run| common::pinned_volume("a run", run.left.body(), Tol::witness()).volume)
        .collect();
    assert_eq!(left.len(), 2);
    assert!(left.iter().all(|v| (v - 0.875).abs() < 1e-4), "{left:?}");
}

/// What a Boolean says that it lost, in no key: each discard's operand, whether
/// it is a face, and which ends each stretch that it borders reaches; and the
/// same of each step of each fold that fused a cut's tool.
fn says_it_lost(out: &topo::BooleanBody<f64>) -> Vec<Vec<String>> {
    let of = |naming: &topo::BooleanNaming| {
        let mut rows: Vec<String> = (naming.discards.iter())
            .map(|d| {
                let reaches = |of: &[topo::LostStretch]| {
                    let mut ends: Vec<_> = of
                        .iter()
                        .map(|s| [s.reaches.0, s.reaches.1])
                        .map(|[x, y]| (x & y, x | y))
                        .collect();
                    ends.sort_unstable();
                    ends
                };
                let face = matches!(d.region, topo::RegionCell::Face(_));
                let (bordered, through) = (reaches(&d.bordered), reaches(&d.bordered_through));
                format!("{:?} {face} {bordered:?} {through:?}", d.operand)
            })
            .collect();
        rows.sort_unstable();
        rows
    };
    let folds = out.lost.fused().iter().flat_map(|fold| &fold.steps);
    core::iter::once(of(&out.naming))
        .chain(folds.map(|step| of(&step.naming)))
        .collect()
}

/// **What a run by solid lost, it says as the Boolean of its solid alone does**:
/// a region that borders a part of a seam alone, in a meet of two wedges that
/// end on a line of a block's top, read in one run beside two bricks that
/// overlap; and each fold of a cut's tool that is fused in two places.
#[test]
fn a_run_by_solid_says_what_it_lost_as_its_solid_alone_does() {
    let tol = Tol::witness();
    let wedge = |profile: &[(f64, f64)], (from, to)| {
        let body = common::prism_z::<f64>(profile, from, to, tol).body;
        topo::finish(Built::of(body), tol).expect("a wedge finishes")
    };
    let through = wedge(&[(2.0, 1.0), (1.5, 1.5), (1.5, 0.5)], (0.0, 1.0));
    let under = wedge(&[(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)], (0.25, 0.75));
    let BooleanResult::Body(lump) = op(BooleanOp::Union, &through, &under).unwrap() else {
        panic!("a lump");
    };
    let feet = |z: f64| -> [Brick; 3] {
        [
            [(-1.5, -1.0), (-1.0, 1.0), (z - 0.1, z + 0.1)],
            [(1.0, 1.5), (-1.0, 1.0), (z - 0.1, z + 0.1)],
            [(-2.0, 2.0), (-0.2, 0.2), (z + 0.1, z + 0.3)],
        ]
    };
    let block = brick(&[(1.0, 2.5), (0.0, 1.0), (0.0, 1.0)]);
    let beside = [
        brick(&[(1.1, 1.3), (0.2, 0.5), (0.2, 0.5)]),
        brick(&[(1.2, 1.4), (0.3, 0.6), (0.3, 0.6)]),
    ];
    let blocks = [
        brick(&[(-3.0, 3.0), (-0.5, 0.5), (0.05, 1.4)]),
        brick(&[(-3.0, 0.5), (-0.4, 4.0), (0.05, 1.35)]),
    ];
    let tool = bricks(&[feet(0.0), feet(1.0)].concat());
    for (what, verb, of, other, folds, in_part) in [
        (
            "two wedges and two bricks",
            BooleanOp::Intersect,
            core::iter::once(lump.body)
                .chain(beside)
                .collect::<Vec<_>>(),
            block,
            0,
            true,
        ),
        (
            "a tool in two places",
            BooleanOp::Subtract,
            blocks.to_vec(),
            tool,
            2,
            false,
        ),
    ] {
        let runs = by_solid(verb, &assembled(&of), &other)
            .unwrap_or_else(|e| panic!("{what}: {e:?}"))
            .runs;
        assert_eq!(runs.len(), of.len(), "{what}");
        let mut parts = 0;
        for (run, alone) in runs.iter().zip(&of) {
            let (topo::RunLeft::Made(run), Ok(BooleanResult::Body(alone))) =
                (&run.left, op(verb, alone, &other))
            else {
                panic!("{what}: a body each");
            };
            assert_eq!(run.lost.fused().len(), folds, "{what}");
            assert_eq!(says_it_lost(run), says_it_lost(&alone), "{what}");
            let stretches = (run.naming.discards.iter())
                .flat_map(|d| d.bordered.iter().chain(&d.bordered_through));
            parts += stretches.filter(|s| !s.whole()).count();
        }
        assert_eq!(parts > 0, in_part, "{what}: a part of a seam");
    }
}

/// **An edge of one piece in a face of another that it overlaps stays one
/// edge**, where a third piece's records tie the two at a point: a wedge `p`,
/// a prism `q` across its nose, and a prism `s` that rests on `p` at a corner
/// and on `q` along an edge. A cut of any one of them leaves the others, run
/// solid by solid or, clear of the overlap, in one run. Red where the parting
/// reads the edge of `q` against the face of `p`.
#[test]
fn a_cut_of_one_of_three_pieces_a_record_ties_together_builds() {
    let turned = |profile: &[(f64, f64)], x: (f64, f64)| {
        // (y, z) and x, from (x, y) and z.
        let mut turn = geom_core::Affine3::identity();
        turn.linear = geom_core::Mat3::from_cols(
            geom_core::Vec3::unit_y(),
            geom_core::Vec3::unit_z(),
            geom_core::Vec3::unit_x(),
        );
        let map = geom_core::test_support::rigid(&turn, Tol::witness());
        let body = topo::transform_rigid(&prism_over(profile, x), &map).expect("it turns");
        topo::finish(Built::of(body), Tol::witness()).expect("a prism finishes")
    };
    let p = prism(&[(0.0, 0.0), (2.0, -1.0), (2.0, 1.0)]);
    let q = turned(&[(0.0, 1.0), (1.0, 0.0), (1.0, 2.0)], (-1.0, 1.0));
    let s = turned(&[(0.0, 1.0), (-1.0, 2.0), (-1.0, 0.0)], (-1.0, 0.0));
    let all = assembled(&[p, q, s]);
    for (what, cutter, less) in [
        (
            "p",
            [(1.5, 3.0), (-2.0, -0.5), (-1.0, 0.5)],
            [0.09375, 0.0, 0.0],
        ),
        (
            "q",
            [(-2.0, -0.5), (0.5, 3.0), (-1.0, 0.9)],
            [0.0, 0.1625, 0.0],
        ),
        (
            "s",
            [(-2.0, -0.5), (-3.0, -0.5), (-1.0, 0.9)],
            [0.0, 0.0, 0.1625],
        ),
    ] {
        let mut want: Vec<(f64, usize)> = [2.0, 2.0, 1.0]
            .iter()
            .zip(less)
            .map(|(v, l)| (v - l, 1))
            .collect();
        want.sort_by(|x, y| x.0.total_cmp(&y.0));
        let cutter = brick(&cutter);
        let runs = by_solid(BooleanOp::Subtract, &all, &cutter)
            .unwrap_or_else(|e| panic!("{what}: refused {e:?}"));
        cites_what_it_holds(what, &runs, [&all, &cutter]);
        let left = runs.assembled.as_ref().expect("a body");
        assert!(same(&volumes(left), &want), "{what}: {:?}", volumes(left));
        let held = |body: &AtRestBody<f64>| topo::FinishedBody::records(body).rows().len();
        assert_eq!(held(left), held(&all), "{what}: each touch is carried");
        assert!(runs.rows.is_empty(), "{what}: {:?}", runs.rows);
        assert!(runs.unread.is_empty(), "{what}: {:?}", runs.unread);
        match op(BooleanOp::Subtract, &all, &cutter) {
            Ok(BooleanResult::Body(out)) => {
                assert!(same(&volumes(&out.body), &want), "{what}, in one run")
            }
            other => panic!("{what}: in one run {:?}", other.map(|r| measured(&r))),
        }
    }
}

/// Whether the brick `x` lies in `of`.
fn inside(x: &Brick, of: &Brick) -> bool {
    (0..3).all(|k| of[k].0 <= x[k].0 && x[k].1 <= of[k].1)
}

/// **Each solid of a union by solid says which bricks it joins**: what those of
/// one fill is that one, and each brick is of one, or lies in each that it is
/// of.
fn assert_joins_what_it_says(
    what: &str,
    of: [(&[Brick], &AtRestBody<f64>); 2],
    runs: &topo::SolidRuns<f64>,
) {
    let all = runs.assembled.as_ref().expect("a body");
    let mut said: Vec<Brick> = Vec::new();
    for (solid, _) in all.solids() {
        let mut joined = Vec::new();
        for ((bricks, body), from) in of.iter().zip(&runs.from) {
            let from = &from[&solid];
            assert!(from.undecided.is_empty(), "{what}: {from:?}");
            let places = body.solids().zip(*bricks);
            joined.extend(places.filter_map(|((k, _), b)| from.solids.contains(&k).then_some(*b)));
        }
        said.extend(&joined);
        let fills = parts(&joined, |x| joined.iter().any(|b| holds(b, x)));
        let volume = solid_volume(all, solid);
        assert!(
            matches!(fills[..], [(v, _)] if (v - volume).abs() < 1e-9),
            "{what}: {solid:?} of {volume} says it joins {joined:?}"
        );
    }
    for brick in of.iter().flat_map(|(bricks, _)| *bricks) {
        assert!(said.contains(brick), "{what}: {brick:?} is of no solid");
    }
    let bricks: usize = of.iter().map(|(bricks, _)| bricks.len()).sum();
    let in_several = |(s, x): (usize, &Brick)| {
        let others = of[1 - s].0.iter();
        others.filter(|y| inside(x, y)).count() > 1
    };
    let mut every = (0..2).flat_map(|s| of[s].0.iter().map(move |x| (s, x)));
    assert!(
        said.len() == bricks || every.any(in_several),
        "{what}: {said:?}"
    );
}

/// The rule's `⊔ a ∪ ⊔ b`: a volume and shells per solid, sorted, or `None` where it
/// would fuse two bricks of one side that overlap. A brick of each side are
/// fused where their two fill one part, but for one that lies in several.
fn union_by_the_rule(a: &[Brick], b: &[Brick]) -> Option<Vec<(f64, usize)>> {
    let all: Vec<Brick> = a.iter().chain(b).copied().collect();
    let within = |of: &[usize]| parts(&all, |x| of.iter().any(|&k| holds(&all[k], x)));
    let mut joined = vec![Vec::new(); all.len()];
    for i in 0..a.len() {
        for j in a.len()..all.len() {
            if within(&[i, j]).len() == 1 {
                joined[i].push(j);
                joined[j].push(i);
            }
        }
    }
    // A brick that lies in each of several that it is joined to is of each,
    // and makes no two of them one.
    let mut of_each: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (k, to) in joined.iter().enumerate() {
        let to = to.iter().filter(|x| !of_each.contains_key(x)).copied();
        let to: Vec<usize> = to.collect();
        if to.len() > 1 && to.iter().all(|&x| inside(&all[k], &all[x])) {
            of_each.insert(k, to);
        }
    }
    let mut group: Vec<usize> = (0..all.len()).collect();
    for (i, to) in joined.iter().enumerate() {
        for &j in to {
            if !of_each.contains_key(&i) && !of_each.contains_key(&j) {
                let (x, y) = (group[i], group[j]);
                group.iter_mut().filter(|g| **g == y).for_each(|g| *g = x);
            }
        }
    }
    let of_group = |k: usize| -> Vec<usize> {
        let of = of_each.get(&k).cloned().unwrap_or_else(|| vec![k]);
        of.into_iter().map(|k| group[k]).collect()
    };
    let shared = |i: usize, j: usize| {
        (0..3).all(|k| all[i][k].0.max(all[j][k].0) < all[i][k].1.min(all[j][k].1))
    };
    for i in 0..all.len() {
        for j in 0..i {
            let one = of_group(i).iter().any(|g| of_group(j).contains(g));
            if (i < a.len()) == (j < a.len()) && one && shared(i, j) {
                return None;
            }
        }
    }
    let mut out = Vec::new();
    for root in 0..all.len() {
        if of_each.contains_key(&root) {
            continue;
        }
        let of: Vec<usize> = (0..all.len())
            .filter(|&k| of_group(k).contains(&root))
            .collect();
        if !of.is_empty() {
            out.extend(within(&of));
        }
    }
    out.sort_by(|x, y| x.0.total_cmp(&y.0));
    Some(out)
}

/// **An edge of the tool that two unions split is told by one key**, and each
/// piece of it by the one edge that it was split from: a bar over two feet, in
/// every order, of which some split a foot's rim twice.
#[test]
fn a_cut_by_a_bar_on_two_feet_gives_each_edge_one_parent() {
    let parts = [
        [(-1.5, -1.0), (-1.0, 1.0), (-0.1, 0.1)],
        [(1.0, 1.5), (-1.0, 1.0), (-0.1, 0.1)],
        [(-2.0, 2.0), (-0.2, 0.2), (0.1, 0.3)],
    ];
    let target = bricks(&[[(-3.0, 3.0), (-0.5, 0.5), (0.05, 0.4)]]);
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let tool = bricks(&order.map(|i: usize| parts[i]));
        let cut = op(BooleanOp::Subtract, &target, &tool).expect("the cut builds");
        names_the_tools_cells(&format!("{order:?}"), &cut, &tool);
    }
}

/// **So is one that a run by solid cuts by**: the same tool, alone and with a
/// copy of itself clear of it, out of two blocks that overlap, each a run that
/// reads the tool whole.
#[test]
fn a_cut_by_solid_by_a_bar_on_two_feet_gives_each_edge_one_parent() {
    let parts = |y: f64| -> [Brick; 3] {
        [
            [(-1.5, -1.0), (y - 1.0, y + 1.0), (-0.1, 0.1)],
            [(1.0, 1.5), (y - 1.0, y + 1.0), (-0.1, 0.1)],
            [(-2.0, 2.0), (y - 0.2, y + 0.2), (0.1, 0.3)],
        ]
    };
    let blocks: [Brick; 2] = [
        [(-3.0, 3.0), (-0.5, 0.5), (0.05, 0.4)],
        [(-3.0, 0.5), (-0.4, 4.0), (0.05, 0.35)],
    ];
    let target = bricks(&blocks);
    let [near, far] = [parts(0.0), parts(3.0)];
    for of in [&near[..], &[near, far].concat()] {
        for order in [[0, 1, 2], [0, 2, 1], [2, 1, 0]] {
            let of: Vec<Brick> = of
                .chunks(3)
                .flat_map(|three| order.map(|i: usize| three[i]))
                .collect();
            let tool = bricks(&of);
            let what = format!("{} parts, {order:?}", of.len());
            let runs = by_solid(BooleanOp::Subtract, &target, &tool)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert_runs_by_the_rule(
                &what,
                BooleanOp::Subtract,
                (&blocks, &of),
                (&target, &tool),
                &runs,
            );
            assert_eq!(runs.runs.len(), 2, "{what}");
            for run in runs.runs {
                let topo::RunLeft::Made(out) = run.left else {
                    panic!("{what}: the tool reaches each block");
                };
                names_the_tools_cells(&what, &BooleanResult::Body(*out), &tool);
            }
        }
    }
}

/// **A cut's classed pieces lie on the tool's edges** where its three pieces
/// meet along whole faces and edges and overlap.
#[test]
fn a_cut_by_three_flush_pieces_names_the_tools_edges() {
    let target = [[(3.0, 4.0), (1.0, 3.0), (0.0, 3.0)]];
    let t = [
        [(2.0, 4.0), (2.0, 4.0), (3.0, 4.0)],
        [(0.0, 3.0), (0.0, 2.0), (1.0, 4.0)],
        [(1.0, 4.0), (1.0, 2.0), (3.0, 4.0)],
    ];
    let tool = bricks(&t);
    let cut = op(BooleanOp::Subtract, &bricks(&target), &tool).expect("the cut builds");
    assert_by_the_rule("a cut", BooleanOp::Subtract, (&target, &t), &cut);
    names_the_tools_cells("a cut", &cut, &tool);
}

/// How the bricks of a scene are drawn.
#[derive(Clone, Copy, Debug)]
enum Draw {
    /// Spans over [0, 4], no two alike.
    Loose,
    /// The same, each holding the middle, so that every two overlap.
    Deep,
    /// Corners at whole numbers, so that faces, edges and corners meet.
    Lattice,
    /// About one middle and of every size, so that many lie inside others.
    Sized,
}

impl Draw {
    fn brick(self, rng: &mut Rng) -> Brick {
        let size = rng.log_uniform(0.2, 3.0);
        [(); 3].map(|()| match self {
            Self::Sized => {
                let half = size * rng.range(0.8, 1.2);
                let mid = rng.range(-0.6, 0.6);
                (mid - half, mid + half)
            }
            Self::Loose => {
                let (a, b) = (rng.range(0.0, 4.0), rng.range(0.0, 4.0));
                (a.min(b), a.max(b).max(a.min(b) + 0.3))
            }
            Self::Deep => (rng.range(0.0, 1.8), rng.range(2.2, 4.0)),
            Self::Lattice => {
                let a = rng.below(4);
                (a as f64, (a + 1 + rng.below(4 - a)) as f64)
            }
        })
    }
}

/// Whether every two planes of `bricks` across one axis stand clear of the
/// band, so that nothing of the scene is read in band.
fn general<'b>(bricks: impl Iterator<Item = &'b Brick> + Clone) -> bool {
    let clear = 4.0 * Band::linear(Tol::witness()).unwrap().escalate();
    (0..3).all(|k| {
        let mut at: Vec<f64> = bricks.clone().flat_map(|b| [b[k].0, b[k].1]).collect();
        at.sort_by(f64::total_cmp);
        at.windows(2).all(|w| w[1] - w[0] > clear)
    })
}

/// Whether two of `pieces` share a cell with a brick of `reach`.
fn overlap_within(pieces: &[Brick], reach: &[Brick]) -> bool {
    let shared = |of: [&Brick; 3]| {
        (0..3).all(|k| {
            let lo = of.iter().map(|b| b[k].0).fold(f64::MIN, f64::max);
            let hi = of.iter().map(|b| b[k].1).fold(f64::MAX, f64::min);
            lo < hi
        })
    };
    pieces.iter().enumerate().any(|(j, q)| {
        pieces[..j]
            .iter()
            .any(|p| reach.iter().any(|r| shared([p, q, r])))
    })
}

/// Whether two of `pieces` overlap at all.
fn overlap(pieces: &[Brick]) -> bool {
    let everywhere = [[(f64::MIN, f64::MAX); 3]];
    overlap_within(pieces, &everywhere)
}

/// The refusals that bricks with flush faces and shared corners meet, one
/// solid a side as well as several: a vertex on two faces or beside a partner,
/// edges and faces met along each other, a section whose side no point off a
/// boundary reads, a tool whose record or whose own union says less than the
/// cut needs. A section whose side no such point reads (`Join`) is
/// [1, 2] × [3, 4] × [0, 4] met with [1, 2] × [3, 4] × [0, 2] and
/// [0, 4] × [3, 4] × [2, 3]. A cut that refuses so is
/// [2, 4] × [0, 3] × [2, 3] cut by [3, 4] × [3, 4] × [0, 4],
/// [2, 3] × [1, 3] × [1, 4] and [0, 4] × [2, 3] × [3, 4], alike when the
/// three are united first
/// (`work/bypiece/a-cut-by-three-flush-pieces-refuses-in-the-join.md`).
///
/// Two bricks of one operand that share a face hold one point of an edge
/// twice, where each pierces a face of the other operand that the two are flush
/// with (`HeldPierceUnbuilt`): [1, 4] × [1, 3] × [0, 4] and
/// [1, 4] × [3, 4] × [0, 4] met with [3, 4] × [2, 4] × [1, 2] and
/// [2, 4] × [2, 4] × [2, 4].
///
/// Two kinds end as a kernel's defect does, and each has its row:
/// `ClassificationInvariant`
/// (`work/bypiece/a-pierce-in-a-flush-pieces-own-face-refuses-as-a-broken-invariant.md`)
/// and `LineageRow`
/// (`work/bypiece/a-cut-by-three-flush-overlapping-pieces-refuses-lineage-row.md`).
const FLUSH_REFUSALS: [BooleanErrorKind; 12] = [
    BooleanErrorKind::Join,
    BooleanErrorKind::HeldPierceUnbuilt,
    BooleanErrorKind::VertexReadTwice,
    BooleanErrorKind::PartnerAlongFace,
    BooleanErrorKind::CoincidentWedges,
    BooleanErrorKind::ClassificationInvariant,
    BooleanErrorKind::LineageRow,
    BooleanErrorKind::CarryRefused,
    BooleanErrorKind::EdgeInFace,
    BooleanErrorKind::Pieces,
    BooleanErrorKind::ToolSeatUnread,
    BooleanErrorKind::ToolFuseRefused,
];

/// Whether a scene drawn so, two of whose planes across one axis are not
/// clear of each other, may refuse `e`: outside the lattice two planes are in
/// band, and any reading of them may be undecided.
fn of_flush(draw: Draw, e: &BooleanError) -> bool {
    !matches!(draw, Draw::Lattice) || FLUSH_REFUSALS.contains(&e.kind())
}

/// Whether `verb` over some of the bricks of each side, in one run, refuses
/// `kind`, or for `None` panics.
fn one_run_ends_so(
    verb: BooleanOp,
    (a, b): (&[Brick], &[Brick]),
    kind: Option<BooleanErrorKind>,
) -> bool {
    let some = |of: &[Brick]| -> Vec<AtRestBody<f64>> {
        (1..1_usize << of.len())
            .map(|which| {
                let some = of.iter().enumerate().filter(|(k, _)| which >> k & 1 == 1);
                bricks(&some.map(|(_, b)| *b).collect::<Vec<_>>())
            })
            .collect()
    };
    let (a, b) = (some(a), some(b));
    a.iter()
        .flat_map(|x| b.iter().map(move |y| (x, y)))
        .any(|(x, y)| {
            let run = || op(verb, x, y).map(drop).map_err(|e| e.kind());
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
                Ok(Ok(())) => false,
                Ok(Err(e)) => Some(e) == kind,
                Err(_) => kind.is_none(),
            }
        })
}

/// **Every draw is by the rule, or refuses what its class refuses** (shape
/// 1), for a cut and a meet of one to three bricks a side:
///
/// - `SolidsOverlap` exactly where two bricks of a cut's target, or of either
///   operand of a meet, overlap within the other operand;
/// - in general position nothing else, but `Pieces` where two bricks of the
///   target overlap out of the tool's reach, which leaves two crossing solids;
/// - with flush faces one of [`FLUSH_REFUSALS`] beside.
///
/// Solid by solid every draw in general position builds, a union too, but for
/// one that would fuse two bricks of one operand that overlap. One with flush
/// faces builds, or ends as one run over some of the same bricks does
/// ([`one_run_ends_so`]): the door has no refusal of its own. What it builds
/// has every touch between its solids on record or said unread
/// ([`records_what_the_runs_do`]).
#[test]
fn a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one() {
    drawn_bricks(&mut fuzz::start(DRAWN_BRICKS));
}

/// The label of [`a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`]'s
/// stream.
const DRAWN_BRICKS: &str = "a_boolean_of_overlapping_solids";

/// **The same on a found seed**, whose meet of lattice bricks refuses
/// `HeldPierceUnbuilt`, which the random row meets on few others.
#[test]
fn a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one_on_a_found_seed() {
    drawn_bricks(&mut fuzz::pinned_sweep(DRAWN_BRICKS, 0x5181_d277_3b79_6b45));
}

/// The draws [`a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`]
/// reads.
fn drawn_bricks(rng: &mut Rng) {
    for _ in 0..fuzz::scaled(1) {
        for draw in [Draw::Loose, Draw::Deep, Draw::Lattice, Draw::Sized] {
            for (m, n) in [(1, 2), (2, 1), (2, 2), (1, 3)] {
                let a: Vec<Brick> = (0..m).map(|_| draw.brick(rng)).collect();
                let b: Vec<Brick> = (0..n).map(|_| draw.brick(rng)).collect();
                let (body_a, body_b) = (bricks(&a), bricks(&b));
                let general = general(a.iter().chain(&b));
                let what = format!("{draw:?} ∪ of {a:?} and {b:?}, {}", fuzz::replay());
                let want = union_by_the_rule(&a, &b);
                // Flush bricks reach a panic of the union's own:
                // `work/heldrecords/a-union-panics-where-an-assembly-covers-a-wall-its-flush-half-also-lies-on.md`.
                let union = || by_solid(BooleanOp::Union, &body_a, &body_b);
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(union));
                match (got, want) {
                    (Ok(Ok(runs)), Some(want)) => {
                        let got = volumes(runs.assembled.as_ref().expect("a body"));
                        assert!(same(&got, &want), "{what}: {got:?}, and the rule {want:?}");
                        cites_what_it_holds(&what, &runs, [&body_a, &body_b]);
                        records_what_the_runs_do(&what, &runs, [&body_a, &body_b]);
                        assert_joins_what_it_says(&what, [(&a, &body_a), (&b, &body_b)], &runs);
                    }
                    (Ok(Err(BooleanError::SolidsOverlap { unread: None, .. })), None) => {}
                    (Ok(Err(e)), _) if !general => assert!(
                        one_run_ends_so(BooleanOp::Union, (&a, &b), Some(e.kind())),
                        "{what}: refused {e:?}"
                    ),
                    (Err(_), _) if !general => assert!(
                        one_run_ends_so(BooleanOp::Union, (&a, &b), None),
                        "{what}: a panic of its own"
                    ),
                    (got, want) => panic!("{what}: {got:?}, and the rule gives {want:?}"),
                }
                for verb in [BooleanOp::Subtract, BooleanOp::Intersect] {
                    let what = format!("{draw:?} {verb:?} of {a:?} and {b:?}, {}", fuzz::replay());
                    let met = verb == BooleanOp::Intersect;
                    let twice = overlap_within(&a, &b) || met && overlap_within(&b, &a);
                    match op(verb, &body_a, &body_b) {
                        Ok(result) => {
                            assert!(!twice, "{what}: one run built it");
                            assert_by_the_rule(&what, verb, (&a, &b), &result);
                            names_the_tools_cells(&what, &result, &body_b);
                        }
                        Err(BooleanError::SolidsOverlap { unread: None, .. }) => {
                            assert!(twice, "{what}: no two overlap in reach");
                        }
                        Err(e) => {
                            let crossing = overlap(&a) || met && overlap(&b);
                            let of_its_class = if general {
                                crossing && e.kind() == BooleanErrorKind::Pieces
                            } else {
                                of_flush(draw, &e)
                            };
                            assert!(!twice && of_its_class, "{what}: refused {e:?}");
                        }
                    }
                    match by_solid(verb, &body_a, &body_b) {
                        Ok(runs) => assert_runs_by_the_rule(
                            &format!("{what}, by solid"),
                            verb,
                            (&a, &b),
                            (&body_a, &body_b),
                            &runs,
                        ),
                        Err(e) => assert!(
                            !general && one_run_ends_so(verb, (&a, &b), Some(e.kind())),
                            "{what}, by solid: refused {e:?}"
                        ),
                    }
                }
            }
        }
    }
}
