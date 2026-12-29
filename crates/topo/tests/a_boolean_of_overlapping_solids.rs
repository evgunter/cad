//! **A Boolean of an assembly whose pieces overlap is the per-piece one**
//! (DESIGN `[operations.operators]`): `(p ⊔ q) − t` is `(p − t) ⊔ (q − t)`,
//! the same for `∩`, and a cut's tool is its material. Each row holds the
//! solids' count and the volume to the rule's answer, worked out over
//! bricks by the cells their planes cut ([`by_the_rule`]).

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
    let tol = Tol::witness();
    let body = common::prism_z::<f64>(profile, 0.0, 1.0, tol).body;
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
        match op(BooleanOp::Union, a, b) {
            Err(BooleanError::SolidsOverlap {
                operand,
                unread: Some(_),
                ..
            }) => assert_eq!(operand, side),
            other => panic!("{side:?}: {:?}", other.map(|r| measured(&r))),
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
/// [0, 4] × [3, 4] × [2, 3], and only a meet is let refuse so.
const FLUSH_REFUSALS: [BooleanErrorKind; 11] = [
    BooleanErrorKind::VertexReadTwice,
    BooleanErrorKind::PartnerAlongFace,
    BooleanErrorKind::CoincidentWedges,
    BooleanErrorKind::ClassificationInvariant,
    BooleanErrorKind::JoinDesync,
    BooleanErrorKind::ResultInvalid,
    BooleanErrorKind::CarryRefused,
    BooleanErrorKind::EdgeInFace,
    BooleanErrorKind::Pieces,
    BooleanErrorKind::ToolSeatUnread,
    BooleanErrorKind::ToolFuseRefused,
];

/// **Every draw is by the rule, or refuses what its class refuses** (shape
/// 1), for a cut and a meet of one to three bricks a side:
///
/// - `SolidsOverlap` exactly where two bricks of a cut's target, or of either
///   operand of a meet, overlap within the other operand;
/// - in general position nothing else, but `Pieces` where two bricks of the
///   target overlap out of the tool's reach, which leaves two crossing solids;
/// - with flush faces one of [`FLUSH_REFUSALS`] beside.
#[test]
fn a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one() {
    drawn_bricks(&mut fuzz::start(DRAWN_BRICKS));
}

/// The label of [`a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`]'s
/// stream.
const DRAWN_BRICKS: &str = "a_boolean_of_overlapping_solids";

/// **A draw of [`a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one`]
/// that refuses outside its class**, pinned red at every ε: on seed
/// `0x5181d2773b796b45` a meet of two lattice bricks a side, the second
/// operand's two touching at a face, refuses `HeldPierceUnbuilt` (both faces
/// planes, the point placed), which is not among [`FLUSH_REFUSALS`]
/// (`work/bypiece/a-meet-of-drawn-lattice-bricks-refuses-a-held-pierce-outside-the-flush-class.md`).
/// The random row meets it only on that seed.
#[test]
fn a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one_on_a_found_seed() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a meet of lattice bricks",
        &[
            "Lattice Intersect of [[(1.0, 4.0), (1.0, 3.0), (0.0, 4.0)], [(1.0, 4.0), (3.0, 4.0), (0.0, 4.0)]] and [[(3.0, 4.0), (2.0, 4.0), (1.0, 2.0)], [(2.0, 4.0), (2.0, 4.0), (2.0, 4.0)]]",
            "refused HeldPierceUnbuilt",
        ],
        || drawn_bricks(&mut fuzz::pinned_sweep(DRAWN_BRICKS, 0x5181_d277_3b79_6b45)),
    );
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
                                // Outside the lattice two planes are in band.
                                !matches!(draw, Draw::Lattice)
                                    || FLUSH_REFUSALS.contains(&e.kind())
                                    || met && e.kind() == BooleanErrorKind::Join
                            };
                            assert!(!twice && of_its_class, "{what}: refused {e:?}");
                        }
                    }
                }
            }
        }
    }
}
