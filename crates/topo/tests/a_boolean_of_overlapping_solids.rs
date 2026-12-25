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

use std::collections::BTreeMap;

use geom_core::{Band, Interval, Tol};
use test_utils::fuzz::{self, Rng};
use topo::{AtRestBody, BooleanError, BooleanOp, BooleanResult, Built, Operand, SweepStrategy};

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

/// How many solids a result holds, and their volume together.
fn measured(result: &BooleanResult<f64>) -> (usize, f64) {
    match result {
        BooleanResult::Empty => (0, 0.0),
        BooleanResult::Body(out) => (
            out.body.solids().count(),
            common::pinned_volume("a result", &out.body, Tol::witness()).volume,
        ),
    }
}

fn holds(b: &Brick, p: [f64; 3]) -> bool {
    (0..3).all(|k| b[k].0 < p[k] && p[k] < b[k].1)
}

/// **The exact answer over bricks**: the volume of each face-connected
/// part of the cells `keep` holds, of the grid `all`'s planes cut.
fn parts(all: &[Brick], keep: impl Fn([f64; 3]) -> bool) -> Vec<f64> {
    let planes = [0, 1, 2].map(|k| {
        let mut v: Vec<f64> = all.iter().flat_map(|b| [b[k].0, b[k].1]).collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    });
    let mut left: BTreeMap<[usize; 3], f64> = BTreeMap::new();
    for i in 1..planes[0].len() {
        for j in 1..planes[1].len() {
            for k in 1..planes[2].len() {
                let at = [i, j, k];
                let mid = [0, 1, 2].map(|a| 0.5 * (planes[a][at[a]] + planes[a][at[a] - 1]));
                if keep(mid) {
                    let size = (0..3).map(|a| planes[a][at[a]] - planes[a][at[a] - 1]);
                    left.insert(at, size.product());
                }
            }
        }
    }
    let mut out = Vec::new();
    while let Some((at, mut volume)) = left.pop_first() {
        let mut open = vec![at];
        while let Some(at) = open.pop() {
            for axis in 0..3 {
                for step in [at[axis] - 1, at[axis] + 1] {
                    let mut next = at;
                    next[axis] = step;
                    if let Some(v) = left.remove(&next) {
                        volume += v;
                        open.push(next);
                    }
                }
            }
        }
        out.push(volume);
    }
    out
}

/// The rule's answer over bricks, a volume per solid, sorted.
fn by_the_rule(op: BooleanOp, a: &[Brick], b: &[Brick]) -> Vec<f64> {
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
    out.sort_by(f64::total_cmp);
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
    let (solids, volume) = measured(result);
    let sum: f64 = want.iter().sum();
    assert!(
        solids == want.len() && (volume - sum).abs() < 1e-9,
        "{what}: {solids} solids of {volume}, and the rule gives {} of {sum}",
        want.len()
    );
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
        assert!(
            tool.get_edge(row.edge).is_some(),
            "{what}: a classed piece lies on no edge of the tool: {row:?}"
        );
    }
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
                assert_eq!(measured(&cut), (0, 0.0), "{what}: the cut leaves nothing");
                let met = op(BooleanOp::Intersect, &b, &a)
                    .unwrap_or_else(|e| panic!("{what}: the meet refused: {e:?}"));
                let (solids, held) = measured(&met);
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

/// **A cut and a meet of two overlapping pieces are never one piece's**:
/// the pose, in general position, whose section one run places by the
/// wrong piece where a point is asked of both pieces' faces at once. Each
/// is by the rule or refuses.
#[test]
fn a_section_of_overlapping_pieces_is_right_or_refuses() {
    let a = [
        [(1.47, 3.37), (0.40, 3.82), (1.12, 3.89)],
        [(0.26, 2.75), (0.32, 3.93), (0.96, 3.21)],
    ];
    let t = [[(1.09, 2.69), (1.41, 3.62), (1.13, 3.13)]];
    for verb in [BooleanOp::Subtract, BooleanOp::Intersect] {
        if let Ok(result) = op(verb, &bricks(&a), &bricks(&t)) {
            assert_by_the_rule(&format!("{verb:?}"), verb, (&a, &t), &result);
        }
    }
}

/// **A meet with what lies in two pieces holds it twice, and refuses
/// until it can**: `(p ⊔ q) ∩ t` is `(p ∩ t) ⊔ (q ∩ t)`, so a `t` in the
/// overlap of `p` and `q` is two solids, and one run keeps it once. It
/// refuses `SolidsOverlap` naming the two pieces, in either order of the
/// operands. A `t` in one of them alone builds, as does one beside a
/// piece nested in the other.
#[test]
fn a_meet_inside_two_pieces_refuses_naming_them() {
    let pieces = [
        [(0.0, 4.0), (0.0, 4.0), (0.0, 4.0)],
        [(2.0, 6.0), (0.5, 3.5), (0.6, 3.4)],
    ];
    let both = [[(2.5, 3.5), (1.0, 2.0), (1.0, 2.0)]];
    let (a, t) = (bricks(&pieces), bricks(&both));
    let solids: Vec<_> = a.solids().map(|(solid, _)| solid).collect();
    for (x, y, side) in [(&a, &t, Operand::A), (&t, &a, Operand::B)] {
        match op(BooleanOp::Intersect, x, y) {
            Err(BooleanError::SolidsOverlap {
                operand,
                solids: named,
                unread: None,
            }) => {
                assert_eq!((operand, &named[..]), (side, &solids[..]));
            }
            other => panic!("{side:?}: refuses SolidsOverlap, got {other:?}"),
        }
    }
    for (what, x) in [("in the first", (0.5, 1.5)), ("in the second", (4.5, 5.5))] {
        let alone = [[x, (1.0, 2.0), (1.0, 2.0)]];
        builds_by_the_rule(what, BooleanOp::Intersect, &pieces, &alone);
        builds_by_the_rule(what, BooleanOp::Intersect, &alone, &pieces);
    }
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
        let all = runs.assembled.expect("a body").body;
        let left: Vec<usize> = all.solids().map(|(_, s)| s.shells.len()).collect();
        assert_eq!(left, shells, "{verb:?}");
    }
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

/// Every solid of `body`'s volume, sorted.
fn volumes(body: &AtRestBody<f64>) -> Vec<f64> {
    let mut out: Vec<f64> = body
        .solids()
        .map(|(solid, _)| solid_volume(body, solid))
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

fn same(x: &[f64], y: &[f64]) -> bool {
    x.len() == y.len() && x.iter().zip(y).all(|(x, y)| (x - y).abs() < 1e-9)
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
    let got = runs
        .assembled
        .as_ref()
        .map_or_else(Vec::new, |all| volumes(&all.body));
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
    if let Some(all) = &runs.assembled {
        for (solid, _) in all.body.solids() {
            assert!(
                runs.run_of(solid).is_some(),
                "{what}: {solid:?} is of no run"
            );
        }
    }
    let [solids_a, solids_b] =
        [body_a, body_b].map(|body| body.solids().map(|(s, _)| s).collect::<Vec<_>>());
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
/// leaves the other bar, whose overlap with the first stays a finding. A
/// block that would fuse both bars refuses at both doors, naming them. One in
/// neither stands beside them.
#[test]
fn a_union_by_solid_joins_what_it_fuses_and_refuses_to_fuse_an_overlap() {
    let bars: [Brick; 2] = [
        [(-3.0, 3.0), (-0.5, 0.5), (0.0, 1.0)],
        [(-0.5, 0.5), (-3.0, 3.0), (0.25, 1.25)],
    ];
    let body = bricks(&bars);
    let solids: Vec<_> = body.solids().map(|(solid, _)| solid).collect();
    let end = bricks(&[[(2.0, 4.0), (-1.0, 1.0), (0.5, 2.0)]]);
    let overlap = {
        let mut both = topo::Assembled::<f64>::new();
        for bar in &bars {
            both.graft_finished(&brick(bar), None, Tol::witness())
                .unwrap();
        }
        topo::finish_assembled(both, Tol::witness())
            .unwrap()
            .findings
            .len()
    };
    assert!(overlap > 0, "the premise: the bars' overlap is found");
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
            same(&volumes(&all.body), &[bar, joined]),
            "{:?}",
            volumes(&all.body)
        );
        assert_eq!(all.findings.len(), overlap, "{:?}", all.findings);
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
        for refused in [
            by_solid(BooleanOp::Union, x, y).map(drop),
            op(BooleanOp::Union, x, y).map(drop),
        ] {
            match refused {
                Err(BooleanError::SolidsOverlap {
                    operand,
                    solids: named,
                    unread: None,
                }) => assert_eq!((operand, &named[..]), (side, &solids[..])),
                other => panic!("{side:?}: refuses SolidsOverlap, got {other:?}"),
            }
        }
    }
    let far = bricks(&[[(8.0, 9.0), (8.0, 9.0), (8.0, 9.0)]]);
    let runs = by_solid(BooleanOp::Union, &body, &far).expect("it builds");
    assert!(
        runs.runs
            .iter()
            .all(|r| matches!(r.left, topo::RunLeft::Stands(_))),
        "nothing is joined"
    );
    assert!(same(
        &volumes(&runs.assembled.unwrap().body),
        &[1.0, bar, bar]
    ));
}

/// **A record between two solids of one operand is carried where no two of
/// them may overlap**: two blocks resting on each other, a post cut through
/// both, in one run as the pair Boolean's. Beside a third block that overlaps
/// one of them each is cut by itself, and the assembly's census finds the
/// rest again.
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
        assert_eq!(topo::FinishedBody::records(&body_a).face_face().count(), 1);
        let runs = by_solid(BooleanOp::Subtract, &body_a, &body_b).expect("it builds");
        assert_eq!(runs.runs.len(), runs_want);
        assert_runs_by_the_rule(
            "a post",
            BooleanOp::Subtract,
            (&a, &post),
            (&body_a, &body_b),
            &runs,
        );
        let all = runs.assembled.unwrap();
        assert_eq!(
            topo::FinishedBody::records(&all.body).face_face().count(),
            1
        );
    }
}

/// The rule's `⊔ a ∪ ⊔ b`: a volume per solid, sorted, or `None` where it
/// would fuse two bricks of one side that overlap. A brick of each side are
/// fused where their two fill one part.
fn union_by_the_rule(a: &[Brick], b: &[Brick]) -> Option<Vec<f64>> {
    let all: Vec<Brick> = a.iter().chain(b).copied().collect();
    let within = |of: &[usize]| parts(&all, |x| of.iter().any(|&k| holds(&all[k], x)));
    let mut group: Vec<usize> = (0..all.len()).collect();
    for i in 0..a.len() {
        for j in a.len()..all.len() {
            if within(&[i, j]).len() == 1 {
                let (x, y) = (group[i], group[j]);
                group.iter_mut().filter(|g| **g == y).for_each(|g| *g = x);
            }
        }
    }
    let shared = |i: usize, j: usize| {
        (0..3).all(|k| all[i][k].0.max(all[j][k].0) < all[i][k].1.min(all[j][k].1))
    };
    for i in 0..all.len() {
        for j in 0..i {
            if (i < a.len()) == (j < a.len()) && group[i] == group[j] && shared(i, j) {
                return None;
            }
        }
    }
    let mut out = Vec::new();
    for root in 0..all.len() {
        let of: Vec<usize> = (0..all.len()).filter(|&k| group[k] == root).collect();
        if !of.is_empty() {
            out.extend(within(&of));
        }
    }
    out.sort_by(f64::total_cmp);
    Some(out)
}

/// **A wall of the tool inside two pieces of the target is never kept
/// once**: `(p ⊔ q) − t` holds it with each piece, and one run holds it with
/// one. The cut is by the rule or refuses `SolidsOverlap`.
#[test]
fn a_cut_of_two_pieces_that_share_a_wall_of_the_tool_is_right_or_refuses() {
    let a = [
        [
            (0.020_679_658_309_416_36, 3.725_757_755_760_755_7),
            (0.845_242_119_958_396_4, 3.056_215_191_034_937),
            (1.738_443_892_431_114_7, 3.421_988_734_890_464_7),
        ],
        [
            (0.734_198_025_697_262_7, 3.034_478_192_834_219_7),
            (0.013_001_530_249_066_296, 3.829_579_981_813_229),
            (1.161_639_778_741_295_3, 3.590_882_219_045_898),
        ],
    ];
    let t = [
        [
            (0.996_114_227_128_749_8, 2.749_327_857_399_585_6),
            (0.215_990_758_589_689_2, 2.762_250_021_457_514_7),
            (1.306_717_697_299_221_2, 3.240_885_295_305_877),
        ],
        [
            (0.177_901_237_331_550_03, 3.759_421_457_004_79),
            (1.135_321_416_381_909_6, 2.491_363_319_393_381),
            (0.413_097_472_423_886_3, 3.499_257_124_668_644),
        ],
    ];
    match op(BooleanOp::Subtract, &bricks(&a), &bricks(&t)) {
        Ok(result) => assert_by_the_rule("a cut", BooleanOp::Subtract, (&a, &t), &result),
        Err(e) => assert!(matches!(e, BooleanError::SolidsOverlap { .. }), "{e:?}"),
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

/// **No draw builds a body the rule does not give** (shape 1): a cut and a
/// meet of one, two or three bricks a side are by the rule or refuse. A
/// cut of one brick in general position by overlapping pieces builds, and
/// solid by solid every draw in general position does, a union too.
#[test]
fn a_boolean_of_drawn_overlapping_bricks_is_the_per_piece_one() {
    let mut rng = fuzz::start("a_boolean_of_overlapping_solids");
    for _ in 0..fuzz::scaled(1) {
        for draw in [Draw::Loose, Draw::Deep, Draw::Lattice, Draw::Sized] {
            for (m, n) in [(1, 2), (2, 1), (2, 2), (1, 3)] {
                let a: Vec<Brick> = (0..m).map(|_| draw.brick(&mut rng)).collect();
                let b: Vec<Brick> = (0..n).map(|_| draw.brick(&mut rng)).collect();
                let (body_a, body_b) = (bricks(&a), bricks(&b));
                let general = general(a.iter().chain(&b));
                // Flush bricks reach a panic of the union's own:
                // `work/heldrecords/a-union-panics-where-an-assembly-covers-a-wall-its-flush-half-also-lies-on.md`.
                if general {
                    let what = format!("{draw:?} ∪ of {a:?} and {b:?}, {}", fuzz::replay());
                    match (
                        by_solid(BooleanOp::Union, &body_a, &body_b),
                        union_by_the_rule(&a, &b),
                    ) {
                        (Ok(runs), Some(want)) => {
                            let got = volumes(&runs.assembled.expect("a body").body);
                            assert!(same(&got, &want), "{what}: {got:?}, and the rule {want:?}");
                        }
                        (Err(BooleanError::SolidsOverlap { unread: None, .. }), None) => {}
                        (got, want) => panic!("{what}: {got:?}, and the rule gives {want:?}"),
                    }
                }
                for verb in [BooleanOp::Subtract, BooleanOp::Intersect] {
                    let what = format!("{draw:?} {verb:?} of {a:?} and {b:?}, {}", fuzz::replay());
                    match op(verb, &body_a, &body_b) {
                        Ok(result) => {
                            assert_by_the_rule(&what, verb, (&a, &b), &result);
                            names_the_tools_cells(&what, &result, &body_b);
                        }
                        Err(e) => assert!(
                            m > 1 || verb != BooleanOp::Subtract || !general,
                            "{what}: refused {e:?}"
                        ),
                    }
                    match by_solid(verb, &body_a, &body_b) {
                        Ok(runs) => assert_runs_by_the_rule(
                            &format!("{what}, by solid"),
                            verb,
                            (&a, &b),
                            (&body_a, &body_b),
                            &runs,
                        ),
                        Err(e) => assert!(!general, "{what}, by solid: refused {e:?}"),
                    }
                }
            }
        }
    }
}
