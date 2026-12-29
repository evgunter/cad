//! **A piece of a merged face that was parted holds the operand faces that
//! it meets, whichever key the merge kept** ([`super::descent`]).
//!
//! The document: a bar drawn in `(y, z)`, a groove from below whose apex is
//! at z = 1, and a step at z = 1 on one side or both, trimmed to z = 1. The
//! cut's face and the steps' tops merge, and the groove's apex parts the
//! merged face.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::cell::LazyCell;
use std::collections::BTreeSet;

use geom_core::{Band, Point3, Tol};

use super::overlap::RegionCell;
use super::{
    BooleanBody, BooleanOp, BooleanResult, Held, HeldRefusal, Holdings, MemberFace, NaryEnd,
    NaryMember, NaryOp, NaryStep, SweepStrategy, boolean_op_with, nary_boolean,
};
use crate::AtRestBody;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};

// Gated to where a piece's key is written and where its region is read.
test_utils::gated_to![
    "crates/topo/src/boolean/descent.rs",
    "crates/topo/src/boolean/holdings.rs",
    "crates/topo/src/boolean/nary.rs",
    "crates/topo/src/boolean/ops.rs",
    "crates/topo/src/boolean/slit.rs",
    "crates/topo/src/merge_faces.rs",
];

type Outline = Vec<(f64, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

/// The prism over a `(y, z)` profile, along x.
fn bar(profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    let mut b = Body::<f64>::new();
    let at = |y, z, x| Point3::new(x, y, z);
    prism_ops(&mut b, profile, x, at, FaceGeometry::Certified, tol());
    describe_as_intersections(&mut b, tol());
    finished("the bar", b, tol())
}

/// A step on the right, y 4 to 5, the groove's apex at y = 2.
const ONE_STEP: [(f64, f64); 9] = [
    (0.0, 0.0),
    (1.5, 0.0),
    (2.0, 1.0),
    (2.5, 0.0),
    (5.0, 0.0),
    (5.0, 1.0),
    (4.0, 1.0),
    (4.0, 1.5),
    (0.0, 1.5),
];

/// [`ONE_STEP`] with a second step on the left, y −1 to 0.
const TWO_STEPS: [(f64, f64); 11] = [
    (-1.0, 0.0),
    (1.5, 0.0),
    (2.0, 1.0),
    (2.5, 0.0),
    (5.0, 0.0),
    (5.0, 1.0),
    (4.0, 1.0),
    (4.0, 1.5),
    (0.0, 1.5),
    (0.0, 1.0),
    (-1.0, 1.0),
];

/// The box over `y`, `z` from 1 to `top`, wider than the bar.
fn over(y: (f64, f64), top: f64) -> AtRestBody<f64> {
    bar(
        &[(y.0, 1.0), (y.1, 1.0), (y.1, top), (y.0, top)],
        (-1.0, 3.0),
    )
}

fn built(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> BooleanBody<f64> {
    match boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => out,
        other => panic!("{op:?} builds: {other:?}"),
    }
}

/// The outline of `face`, where it lies on z = 1, in `(x, y)`.
fn on_one(body: &Body<f64>, face: FaceKey) -> Option<Outline> {
    let vertices = body.loop_vertices(body.get_face(face)?.outer)?;
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let points: Vec<Point3<f64>> = vertices.into_iter().map(at).collect();
    points
        .iter()
        .all(|p| (p.z - 1.0).abs() < 1e-9)
        .then(|| points.iter().map(|p| (p.x, p.y)).collect())
}

/// Whether `at` is inside the outline, off its boundary.
fn inside(outline: &Outline, at: (f64, f64)) -> bool {
    let next = outline.iter().cycle().skip(1);
    let crossed = |(p, q): &(&(f64, f64), &(f64, f64))| {
        (p.1 > at.1) != (q.1 > at.1) && at.0 < (q.0 - p.0) * (at.1 - p.1) / (q.1 - p.1) + p.0
    };
    outline.iter().zip(next).filter(crossed).count() % 2 == 1
}

/// Points on no line of the bars, whose corners lie on multiples of 0.05: x 0
/// to 4 and y −4 to 12.
fn grid() -> impl Iterator<Item = (f64, f64)> {
    let y = |i| f64::from(i) * 0.05 - 3.975;
    (0..320).flat_map(move |i| (0..32).map(move |k| (f64::from(k) * 0.125 + 0.06, y(i))))
}

/// The faces of `members` on z = 1 that `outline` shares a point of the grid
/// with: what it holds, by no reader of the kernel's.
fn shares(outline: &Outline, members: &[&AtRestBody<f64>]) -> BTreeSet<MemberFace> {
    let mut out = BTreeSet::new();
    for (place, member) in members.iter().enumerate() {
        for (f, _) in member.faces() {
            if let Some(face) = on_one(member, f)
                && grid().any(|at| inside(outline, at) && inside(&face, at))
            {
                out.insert((place, f));
            }
        }
    }
    out
}

/// Asserts that each face on z = 1 holds the faces of `members` that it
/// shares area with, and returns their outlines with what they hold.
fn holds_what_it_meets<'h>(
    what: &str,
    body: &Body<f64>,
    held: impl Fn(FaceKey) -> Option<&'h Held>,
    members: &[&AtRestBody<f64>],
) -> Vec<(Outline, BTreeSet<MemberFace>)> {
    let mut out = Vec::new();
    for (f, _) in body.faces() {
        let Some(outline) = on_one(body, f) else {
            continue;
        };
        let truth = shares(&outline, members);
        assert_eq!(
            held(f),
            Some(&Held::Faces(truth.clone())),
            "{what}: the face over {outline:?}"
        );
        out.push((outline, truth));
    }
    out
}

/// The same of a pair's result, and of each line a face was parted along.
fn pair_holds(what: &str, out: &BooleanBody<f64>, ops: [&AtRestBody<f64>; 2]) -> usize {
    let faces = holds_what_it_meets(what, &out.body, |f| out.holdings.of(f), &ops);
    lines_hold(what, out, out.holdings.lost_rows(), &ops);
    faces.len()
}

/// Asserts that each line a face was parted along is held by the faces of
/// `members` that lie beside it, by `held`'s rows, and returns how many lines
/// there are.
fn lines_hold(
    what: &str,
    out: &BooleanBody<f64>,
    held: &[Held],
    members: &[&AtRestBody<f64>],
) -> usize {
    let mut lines = 0;
    for (place, row) in out.naming.discards.iter().enumerate() {
        let RegionCell::Line(e) = row.region else {
            continue;
        };
        let lost = out.lost.of(row);
        let (p, q) = lost.body().edge_vertices(e).unwrap();
        let at = |v| {
            let point = lost.body().get_vertex(v).unwrap().point;
            *lost.body().get_point(point).unwrap()
        };
        let (p, q) = (at(p), at(q));
        assert!((p.y - q.y).abs() < 1e-9, "{what}: a groove runs along x");
        let strip = vec![
            (p.x, p.y - 0.05),
            (q.x, p.y - 0.05),
            (q.x, p.y + 0.05),
            (p.x, p.y + 0.05),
        ];
        assert_eq!(
            held[place],
            Held::Faces(shares(&strip, members)),
            "{what}: the line at y = {}",
            p.y
        );
        lines += 1;
    }
    lines
}

/// **Each half of the parted top holds the faces it meets**: the half away
/// from the step holds the cut alone, and the other, which straddles, the
/// step's top and the cut. From every first corner of the profile, cut by a
/// box, by one over the block alone, or by a slab in either order.
#[test]
fn a_piece_of_a_merged_face_holds_what_it_meets_from_every_first_corner() {
    halves_hold(|_, _, _| true);
}

/// The same of the bar with a step on both sides less a box, from one corner.
#[test]
fn a_piece_of_a_merged_face_holds_what_it_meets() {
    halves_hold(|steps, first, how| steps == 2 && first == 0 && how == "less a box");
}

/// Asserts it of each bar and operation that `asked` takes, by the bar's steps
/// and its first corner.
fn halves_hold(asked: impl Fn(usize, usize, &str) -> bool) {
    let slab = bar(
        &[(-2.0, -1.0), (6.0, -1.0), (6.0, 1.0), (-2.0, 1.0)],
        (-1.0, 3.0),
    );
    let (wide, block) = (over((-2.0, 6.0), 2.0), over((0.0, 4.0), 2.0));
    let mirrored: Outline = ONE_STEP.iter().rev().map(|&(y, z)| (5.0 - y, z)).collect();
    for (name, steps, profile) in [
        ("one step", 1, ONE_STEP.to_vec()),
        ("one step, mirrored", 1, mirrored),
        ("two steps", 2, TWO_STEPS.to_vec()),
    ] {
        for first in 0..profile.len() {
            let mut drawn = profile.clone();
            drawn.rotate_left(first);
            let part = LazyCell::new(|| bar(&drawn, (0.0, 2.0)));
            for (how, op, tool, tool_first) in [
                ("less a box", BooleanOp::Subtract, &wide, false),
                (
                    "less a box over the block",
                    BooleanOp::Subtract,
                    &block,
                    false,
                ),
                ("met with a slab", BooleanOp::Intersect, &slab, false),
                ("that a slab meets", BooleanOp::Intersect, &slab, true),
            ] {
                if !asked(steps, first, how)
                    || (name == "one step, mirrored" && how == "less a box over the block")
                {
                    continue;
                }
                let (a, b) = match tool_first {
                    true => (tool, &*part),
                    false => (&*part, tool),
                };
                let what = format!("{name} from corner {first}, {how}");
                let out = built(op, a, b);
                assert_eq!(pair_holds(&what, &out, [a, b]), 2, "{what}: two halves");
            }
        }
    }
}

/// [`ONE_STEP`]'s block with its groove, and no step.
const NO_STEP: [(f64, f64); 7] = [
    (0.0, 0.0),
    (1.5, 0.0),
    (2.0, 1.0),
    (2.5, 0.0),
    (4.0, 0.0),
    (4.0, 1.5),
    (0.0, 1.5),
];

/// The box from z = 1 up, over a block with a step on its end.
fn over_all() -> AtRestBody<f64> {
    bar(
        &[(-1.0, 1.0), (5.0, 1.0), (5.0, 2.0), (-1.0, 2.0)],
        (-1.0, 4.0),
    )
}

/// **A line that leaves its face whole is read too**: the step runs across the
/// groove's end, so the apex ends inside the merged face and divides nothing.
/// Its row holds the cut, which it runs in, and not the step.
#[test]
fn a_line_that_leaves_a_merged_face_whole_holds_what_it_runs_in() {
    let block = bar(&NO_STEP, (0.0, 2.0));
    let step = bar(
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (0.0, 1.0)],
        (2.0, 3.0),
    );
    let part = built(BooleanOp::Union, &block, &step).body;
    let tool = over_all();
    let out = built(BooleanOp::Subtract, &part, &tool);
    let ops = [&part, &tool];
    let top = holds_what_it_meets("the top", &out.body, |f| out.holdings.of(f), &ops);
    assert!(
        matches!(&top[..], [(_, held)] if held.len() == 2),
        "one face, of the step and the cut: {top:?}"
    );
    let lines = lines_hold("the top", &out, out.holdings.lost_rows(), &ops);
    assert_eq!(lines, 1, "the apex");
}

/// **A line is held by the faces that it runs in or along, and not by one
/// that it meets at an end**, at a fold too: the last tool cuts the groove
/// under a top that an earlier one trimmed and merged with a step across the
/// groove's end.
#[test]
fn a_line_is_not_held_by_a_face_that_it_meets_at_an_end() {
    // Drawn in `(z, x)`, along y.
    let mut part = Body::<f64>::new();
    let ell = [
        (0.0, 0.0),
        (1.5, 0.0),
        (1.5, 2.0),
        (1.0, 2.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ];
    let at = |z, x, y| Point3::new(x, y, z);
    prism_ops(
        &mut part,
        &ell,
        (0.0, 4.0),
        at,
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut part, tol());
    let part = finished("the part", part, tol());
    let groove = bar(&[(1.0, -1.0), (3.0, -1.0), (2.0, 1.0)], (-1.0, 2.0));
    let members = [&part, &over_all(), &groove];
    let last = folded("a fold", members);
    let out = last.body.into_finished().expect("the last step's");
    let lines = lines_hold("a fold", &out, last.holdings.lost_rows(), &members);
    assert_eq!(lines, 1, "the apex");
}

/// **A half that could not be read says nothing of the other.** Where the
/// slab's top lies on the step's, the result keeps the step's, and a
/// substitution row says that it holds the slab's. With the half beside the
/// step refused, no face that was read holds the step's top, which contradicts
/// the row only where every face was read.
#[test]
fn a_half_that_refuses_leaves_the_other_as_it_was() {
    let part = bar(&ONE_STEP, (0.0, 2.0));
    let slab = bar(
        &[(-2.0, -1.0), (6.0, -1.0), (6.0, 1.0), (-2.0, 1.0)],
        (-1.0, 3.0),
    );
    let mut out = built(BooleanOp::Intersect, &part, &slab);
    assert!(!out.naming.substituted.is_empty(), "the tops are one plane");
    let halves: Vec<FaceKey> = (out.body.faces())
        .filter_map(|(f, _)| on_one(&out.body, f).map(|_| f))
        .collect();
    assert_eq!(halves.len(), 2);
    let band = Band::linear(tol()).unwrap();
    for &refused in &halves {
        let refusal = HeldRefusal::NotUnder {
            member_face: (0, refused),
        };
        let whole = out.naming.parted.clone();
        out.naming.parted.refuse(refused, refusal.clone());
        let ops: [&Body<f64>; 2] = [&part, &slab];
        let read = Holdings::read_records(BooleanOp::Intersect, &out.naming, &out.body, ops, band);
        out.naming.parted = whole;
        for (f, held) in out.holdings.faces() {
            let expected = match f == refused {
                true => &Held::Refused(refusal.clone()),
                false => held,
            };
            assert_eq!(read.of(f), Some(expected), "{refused:?} refused: {f:?}");
        }
    }
}

/// **A fold hands each step the verdicts of every member a piece holds**:
/// the bar less a box and a second tool standing in it flush at z = 1, over
/// the half that straddles. A piece whose lineage left out the first box
/// would lose the tools' verdict, and the second step refuse.
#[test]
fn a_fold_over_a_parted_merge_builds_in_either_order_of_its_tools() {
    folds_hold(&[(0.0, 4.0)], &[(2.5, 3.5)]);
}

/// The same of a box that runs past the bar, and of tools over either half,
/// over both, and across the step's foot.
#[test]
fn folds_over_a_parted_merge_hold_alike_in_either_order_of_their_tools() {
    folds_hold(
        &[(0.0, 4.0), (-1.0, 6.0)],
        &[(0.5, 1.5), (2.5, 3.5), (1.0, 3.0), (3.5, 4.5)],
    );
}

/// The last step of the fold that cuts the first member by the others.
fn folded(what: &str, members: [&AtRestBody<f64>; 3]) -> NaryStep<f64> {
    let ranked: Vec<NaryMember<'_, f64>> = (0..)
        .zip(members)
        .map(|(rank, body)| NaryMember { body, rank })
        .collect();
    let mut run = nary_boolean(NaryOp::Subtract, &ranked, SweepStrategy::Realized, tol());
    assert!(matches!(run.end, NaryEnd::Built), "{what}: {:?}", run.end);
    run.steps.pop().unwrap()
}

fn folds_hold(boxes: &[(f64, f64)], tools: &[(f64, f64)]) {
    let part = bar(&ONE_STEP, (0.0, 2.0));
    for &y in boxes {
        let wide = over(y, 2.0);
        for &inner in tools {
            let small = bar(
                &[
                    (inner.0, 1.0),
                    (inner.1, 1.0),
                    (inner.1, 1.8),
                    (inner.0, 1.8),
                ],
                (0.2, 1.8),
            );
            for members in [[&part, &wide, &small], [&part, &small, &wide]] {
                let what = format!("a box over {y:?} and a tool over {inner:?}");
                let last = folded(&what, members);
                let held = |f| last.holdings.of(f);
                holds_what_it_meets(&what, &last.body.body, held, &members);
            }
        }
    }
}

/// **Drawn bars, cut to z = 1**: columns at z = 1 or above it, a groove from
/// below under one that is above it, a box over some of the columns.
#[test]
fn drawn_grooved_bars_hold_what_they_meet() {
    let mut draws = test_utils::fuzz::start("parted_merge::grooved_bars");
    for _ in 0..test_utils::fuzz::scaled(24) {
        let columns = 4 + draws.below(4);
        let grooved = draws.below(columns);
        let tops: Vec<f64> = (0..columns)
            .map(|i| match i == grooved {
                true => [1.5, 1.25][draws.below(2)],
                false => [1.0, 1.0, 1.5, 1.25][draws.below(4)],
            })
            .collect();
        let apex = grooved as f64 + [0.25, 0.5, 0.75][draws.below(3)];
        let end = columns as f64;
        let mut profile = vec![
            (-0.5, 0.0),
            (apex - 0.2, 0.0),
            (apex, 1.0),
            (apex + 0.2, 0.0),
            (end + 0.5, 0.0),
            (end + 0.5, tops[columns - 1]),
        ];
        for i in (1..columns).rev() {
            if tops[i] != tops[i - 1] {
                profile.extend([(i as f64, tops[i]), (i as f64, tops[i - 1])]);
            }
        }
        profile.push((-0.5, tops[0]));
        let first = draws.below(profile.len());
        profile.rotate_left(first);
        let part = bar(&profile, (0.0, 2.0));
        let from = [-1.0, 0.0, 1.0][draws.below(3)];
        let to = end + [1.0, 0.0, -1.0][draws.below(3)];
        let tool = over((from, to), 3.0);
        let what = format!(
            "{profile:?} less {from}..{to}, {}",
            test_utils::fuzz::replay()
        );
        let out = built(BooleanOp::Subtract, &part, &tool);
        pair_holds(&what, &out, [&part, &tool]);
    }
}

/// **A lump of wedges about one line, met with a slab**: a face of the drawn
/// family `wlong` (seed 41), whose merged face joins two wedges' sides and the
/// slab's top across the line that parts it.
#[test]
fn a_lump_of_wedges_holds_what_it_meets() {
    type Wedge = ((f64, f64), [(f64, f64); 3]);
    let wedges: [Wedge; 6] = [
        (
            (0.75, 1.875),
            [
                (1.3066029886911523, 1.0),
                (2.0, 0.22053836591783538),
                (2.0, 1.0),
            ],
        ),
        (
            (0.875, 1.625),
            [
                (1.1767435094519065, 1.0),
                (2.0, 1.0),
                (2.0, 1.6991131483379869),
            ],
        ),
        (
            (0.625, 1.625),
            [
                (2.4379333267268297, 1.4379333267268297),
                (2.0, 1.407280078044954),
                (2.0, 1.0),
            ],
        ),
        (
            (1.375, 1.875),
            [
                (2.522253259455729, 0.4777467405442709),
                (2.546703300313723, 1.5467033003137232),
                (2.0, 1.0),
            ],
        ),
        (
            (1.0, 1.375),
            [
                (2.4227334272669228, 1.0),
                (2.4428599159677065, 1.4428599159677065),
                (2.0, 1.0),
            ],
        ),
        (
            (1.75, 2.75),
            [
                (1.6258553598644068, 0.625855359864407),
                (2.0, 1.0),
                (1.24419496571244, 1.0),
            ],
        ),
    ];
    let mut lump: Option<AtRestBody<f64>> = None;
    for (x, profile) in wedges {
        let wedge = bar(&profile, x);
        lump = Some(match lump {
            None => wedge,
            Some(lump) => built(BooleanOp::Union, &lump, &wedge).body,
        });
    }
    let lump = lump.unwrap();
    let slab = bar(
        &[(5.0, -0.5), (5.0, 1.0), (-1.0, 1.0), (-1.0, -0.5)],
        (-1.0, 5.0),
    );
    let out = built(BooleanOp::Intersect, &lump, &slab);
    let held = |f| out.holdings.of(f);
    let faces = holds_what_it_meets("the lump", &out.body, held, &[&lump, &slab]);
    assert!(
        faces.iter().any(|(_, held)| held.len() == 1)
            && faces.iter().any(|(_, held)| held.len() > 1),
        "a face holds the slab's top alone, and one a wedge's side as well"
    );
}
