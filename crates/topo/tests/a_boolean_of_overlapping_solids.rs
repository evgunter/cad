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
/// cut of one brick in general position by overlapping pieces builds.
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
                }
            }
        }
    }
}
