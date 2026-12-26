//! Review probes of PR 10272: what the Combine tools offer, against the
//! press, over documents grown by an independent generator.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{Doc, Node, Operand, ProfileProgram, RecipeNodeId, TargetAxis, VarId};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, StableName};
use pncad::topo::BooleanOp;
use std::collections::BTreeMap;
use viewer::combine::{
    BooleanTool, MirrorTool, PartTool, PatternOutputChoice, PatternTool, SplitTool,
};
use viewer::session::{
    BooleanSpec, DocSession, FaceSelection, PartSelectSpec, PatternDirection, PatternRuleSpec,
    Relation, Selection, SessionOp,
};

const BOX: [f64; 3] = [0.02, 0.02, 0.01];

/// splitmix64.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        usize::try_from(z % n as u64).expect("small")
    }
    fn of<T: Copy>(&mut self, from: &[T]) -> Option<T> {
        (!from.is_empty()).then(|| from[self.roll(from.len())])
    }
}

/// Every node a pick can land on as a body, whatever its value: a failed
/// one, a family, a split, a list and a named source's reader included.
fn drawn(doc: &Doc<ProfileProgram>) -> Vec<RecipeNodeId> {
    doc.ids()
        .into_iter()
        .filter(|&id| {
            matches!(
                doc.node(id),
                Some(
                    Node::Extrude { .. }
                        | Node::Place { .. }
                        | Node::Union { .. }
                        | Node::Intersect { .. }
                        | Node::Subtract { .. }
                        | Node::Shell { .. }
                        | Node::Mirror { .. }
                        | Node::Split { .. }
                        | Node::Assemble { .. }
                        | Node::InstantiatePart { .. }
                )
            )
        })
        .collect()
}

fn datums(doc: &Doc<ProfileProgram>) -> Vec<RecipeNodeId> {
    doc.ids()
        .into_iter()
        .filter(|&id| matches!(doc.node(id), Some(Node::Datum { .. })))
        .collect()
}

/// The extrude a body is built from, read down its chain of copies.
fn base(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<RecipeNodeId> {
    let mut at = node;
    for _ in 0..32 {
        match doc.node(at)? {
            Node::Extrude { .. } => return Some(at),
            Node::Place { .. } => {
                let read = doc.copied_read(at)?;
                at = doc.operation_of(doc.through_sources(read).read)?;
            }
            _ => return None,
        }
    }
    None
}

fn cap(doc: &Doc<ProfileProgram>, node: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node,
        path: vec![editor_core::test_support::cap_role(
            doc,
            node,
            end,
            geom_core::Tol::witness(),
        )],
    }
}

fn face_on(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: u32) -> Option<FaceSelection> {
    Some(FaceSelection {
        name: cap(doc, base(doc, node)?, CapEnd::End),
        node,
        body,
    })
}

/// `op` performed and landed where it is taken.
fn tried(session: &mut DocSession, op: SessionOp) -> Option<RecipeNodeId> {
    let out = session.perform(op);
    if out.refusal.is_some() {
        return None;
    }
    session.pump();
    out.made
}

fn row(input: RecipeNodeId, count: i64) -> SessionOp {
    SessionOp::AddPattern {
        input: input.into(),
        count,
        rule: PatternRuleSpec::Linear {
            direction: PatternDirection::Axis(TargetAxis::X),
            spacing: common::len(0.03),
        },
    }
}

fn grown(seed: u64, tol: Tol) -> (DocSession, Vec<String>) {
    let mut dice = Dice(seed);
    let mut session =
        common::inline_without_door(Doc::empty_derived("review-combine-offers", tol), tol);
    let mut log = Vec::new();
    for _ in 0..2 {
        common::xy_box_in(&mut session, BOX);
    }
    session.pump();
    for _ in 0..(6 + dice.roll(8)) {
        let s = &mut session;
        let doc = s.committed_doc().clone();
        let all = drawn(&doc);
        let Some(b) = dice.of(&all) else { continue };
        let space = dice
            .of(&all)
            .and_then(|n| doc.node_space(n))
            .unwrap_or(VarId::WORLD);
        let kind = dice.roll(15);
        let made = match kind {
            0 => Some(common::xy_box_in(s, BOX)),
            // A copy, of a copy too, into its own space or another's.
            1..=4 => {
                let op = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    common::place_named(&doc, b, "body")
                }));
                op.ok().and_then(|mut op| {
                    if let SessionOp::Place { target, .. } = &mut op
                        && dice.roll(2) == 0
                    {
                        *target = Operand::Var(space);
                    }
                    tried(s, op)
                })
            }
            5 => tried(s, row(b, 2)),
            6 => tried(
                s,
                SessionOp::AddFusedPattern {
                    input: b.into(),
                    count: 2,
                    rule: PatternRuleSpec::Linear {
                        direction: PatternDirection::Axis(TargetAxis::Y),
                        spacing: common::len(0.015),
                    },
                },
            ),
            // A wall too thick for its body too: a failed body.
            7 => tried(
                s,
                SessionOp::AddShell {
                    target: b,
                    thickness: common::len([0.001, 0.5][dice.roll(2)]),
                    open: Vec::new(),
                },
            ),
            8 => tried(s, SessionOp::AddDatum { space, seat: None }),
            9 | 10 => tried(
                s,
                SessionOp::AddToProduct {
                    node: b,
                    body: None,
                },
            ),
            // A body gone, and what read it with it.
            11 => tried(s, SessionOp::DeleteNode { node: b }),
            12 => {
                let copies: Vec<_> = all
                    .iter()
                    .copied()
                    .filter(|&n| matches!(doc.node(n), Some(Node::Place { .. })))
                    .collect();
                let (on, to) = (dice.of(&copies), dice.of(&copies));
                on.zip(to).and_then(|(on, to)| {
                    let (ob, tb) = (base(&doc, on)?, base(&doc, to)?);
                    let source = doc.copied_read(on)?;
                    tried(
                        s,
                        SessionOp::AddMate {
                            placement: on,
                            mate: Box::new(crate::fixture::rest(
                                Operand::select(
                                    Operand::Var(source),
                                    vec![cap(&doc, ob, CapEnd::Start)],
                                ),
                                Operand::select(
                                    Operand::Node(to),
                                    vec![cap(&doc, tb, CapEnd::End)],
                                ),
                            )),
                            values: Vec::new(),
                        },
                    )
                })
            }
            13 => face_on(&doc, b, 0).and_then(|face| {
                let mut tool = SplitTool::new();
                tool.pick(&doc, b);
                tool.pick_plane(&doc, face);
                let op = tool.offered(s.evaluation()).ok()?;
                tried(s, op)
            }),
            _ => dice.of(&all).and_then(|c| {
                tried(
                    s,
                    SessionOp::AddBoolean {
                        spec: BooleanSpec::Union(vec![b.into(), c.into()]),
                        relates: Vec::new(),
                    },
                )
            }),
        };
        log.push(format!("{kind} on {b:?} -> {made:?}"));
    }
    (session, log)
}

/// **A document of copies that hold each other**: bodies, copies of them in
/// spaces of their own and in each other's, many mated and some shown, so
/// that a combine is mostly held out of some of its operands' spaces.
fn tense(seed: u64, tol: Tol) -> DocSession {
    let mut dice = Dice(seed ^ 0x7e45_e000);
    let mut session = common::inline_without_door(Doc::empty_derived("review-tense", tol), tol);
    let s = &mut session;
    let boxes = [(); 3].map(|()| common::xy_box_in(s, BOX));
    s.pump();
    let mut copies = Vec::new();
    for _ in 0..5 {
        let doc = s.committed_doc().clone();
        let mut from = boxes.to_vec();
        from.extend(&copies);
        let of = from[dice.roll(from.len())];
        let mut op = common::place_named(&doc, of, ["m", "n"][dice.roll(2)]);
        if let SessionOp::Place { target, .. } = &mut op {
            let space = doc.node_space(from[dice.roll(from.len())]);
            match (dice.roll(3), space) {
                (0, Some(space)) => *target = Operand::Var(space),
                (1, _) => *target = Operand::Var(VarId::WORLD),
                _ => {}
            }
        }
        copies.extend(tried(s, op));
    }
    for _ in 0..4 {
        let doc = s.committed_doc().clone();
        let (Some(on), Some(to)) = (dice.of(&copies), dice.of(&copies)) else {
            break;
        };
        let (Some(ob), Some(tb), Some(source)) =
            (base(&doc, on), base(&doc, to), doc.copied_read(on))
        else {
            continue;
        };
        let _ = tried(
            s,
            SessionOp::AddMate {
                placement: on,
                mate: Box::new(crate::fixture::rest(
                    Operand::select(Operand::Var(source), vec![cap(&doc, ob, CapEnd::Start)]),
                    Operand::select(Operand::Node(to), vec![cap(&doc, tb, CapEnd::End)]),
                )),
                values: Vec::new(),
            },
        );
    }
    for _ in 0..dice.roll(3) {
        let node = dice.of(&copies).unwrap_or(boxes[0]);
        let _ = tried(s, SessionOp::AddToProduct { node, body: None });
    }
    if dice.roll(2) == 0 {
        let of = dice.of(&copies).unwrap_or(boxes[0]);
        let _ = tried(s, row(of, 2));
    }
    session
}

#[test]
fn no_space_is_passed_over_among_copies_that_hold_each_other() {
    let tol = Tol::witness();
    let n: u64 = std::env::var("REVIEW_SEEDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(12);
    let mut tally = Tally::default();
    for seed in 0..n {
        let mut session = tense(seed, tol);
        combined(&mut session, &mut Dice(seed), 12, &mut tally);
    }
    eprintln!("withheld {:#?} later {}", tally.withheld, tally.later);
    assert!(tally.later > 0, "none landed past the first space");
    assert!(tally.faults.is_empty(), "{:#?}", tally.faults);
}

/// Every relation of `operands` into `home`, needed or not: the door
/// writes only those that it needs, so this asks the press itself of one
/// space.
fn all_into(
    doc: &Doc<ProfileProgram>,
    operands: &[pncad::document::BodyRead<pncad::document::Formula>],
    home: VarId,
) -> Vec<Relation> {
    operands
        .iter()
        .flat_map(|operand| {
            let place = Relation::Place {
                body: operand.clone(),
                into: home,
            };
            let moved = viewer::world::read_output(doc, &operand.read).map(|(placement, _)| {
                Relation::Move {
                    placement,
                    into: home,
                }
            });
            // An operand read by its node is named by its output too.
            let by_var = doc_read(doc, operand).map(|body| Relation::Place { body, into: home });
            [Some(place), moved, by_var]
        })
        .flatten()
        .collect()
}

fn doc_read(
    doc: &Doc<ProfileProgram>,
    operand: &pncad::document::BodyRead<pncad::document::Formula>,
) -> Option<pncad::document::BodyRead<pncad::document::Formula>> {
    let (node, port) = viewer::world::read_output(doc, &operand.read)?;
    let mut read = operand.clone();
    read.read = match port {
        Some(port) => Operand::output(node, port),
        None => Operand::Node(node),
    };
    Some(read)
}

/// The press of `op`, taken back where it lands: its refusal's words.
fn pressed(session: &mut DocSession, op: SessionOp) -> Option<String> {
    let out = session.perform(op);
    match out.refusal {
        Some(refusal) => Some(refusal.to_string()),
        None => {
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            None
        }
    }
}

/// What the sweep of one document found.
#[derive(Default, Debug)]
struct Tally {
    lands: BTreeMap<&'static str, usize>,
    withheld: BTreeMap<String, usize>,
    passed_over: usize,
    /// Combines that land in a later space than the first operand's.
    later: usize,
    faults: Vec<String>,
}

impl Tally {
    fn judged(
        &mut self,
        tool: &'static str,
        what: &str,
        offer: Option<String>,
        press: Option<String>,
    ) {
        match (&offer, &press) {
            (None, None) => *self.lands.entry(tool).or_default() += 1,
            (Some(a), Some(b)) if a == b => {
                let words: String = a.chars().filter(|c| !c.is_ascii_digit()).take(70).collect();
                *self.withheld.entry(format!("{tool}: {words}")).or_default() += 1;
            }
            _ => self
                .faults
                .push(format!("{tool} {what}: offer {offer:?}, press {press:?}")),
        }
    }
}

/// Every creation of the Split, Mirror, Pattern and Projection tools over
/// random picks, and combines of two and three, each pressed.
fn swept(session: &mut DocSession, dice: &mut Dice, rounds: usize, tally: &mut Tally) {
    for _ in 0..rounds {
        let doc = session.committed_doc().clone();
        let all = drawn(&doc);
        let Some(a) = dice.of(&all) else { return };
        let port = |dice: &mut Dice| [None, Some(0), Some(1), Some(7)][dice.roll(4)];
        let at = port(dice);
        // What the person has selected is a held pick, which the press
        // counts and the offer does not.
        let held = dice
            .of(&all)
            .and_then(|n| face_on(&doc, n, 0))
            .map_or(Selection::None, Selection::Face);
        session.perform(SessionOp::Select(held));
        let mut ops: Vec<(&'static str, SessionOp)> = Vec::new();
        let planes = datums(&doc);
        let (mut split, mut mirror) = (SplitTool::new(), MirrorTool::new());
        split.pick(&doc, a);
        mirror.pick(&doc, a);
        let half = pncad::select::SplitHalf::ALL[dice.roll(2)];
        split.choose_half(0, half);
        mirror.choose_half(0, half);
        let face = dice
            .of(&all)
            .and_then(|n| face_on(&doc, n, u32::try_from(dice.roll(3)).expect("small")));
        match (dice.of(&planes), face) {
            (Some(datum), _) if dice.roll(3) == 0 => {
                split.pick(&doc, datum);
                mirror.pick(&doc, datum);
            }
            (_, Some(face)) => {
                split.pick_plane(&doc, face.clone());
                mirror.pick_plane(&doc, face);
            }
            _ => {}
        }
        let eval = session.evaluation();
        ops.extend(split.offered(eval).ok().map(|op| ("split", op)));
        ops.extend(mirror.offered(eval).ok().map(|op| ("mirror", op)));
        for (output, _) in PatternOutputChoice::ALL {
            let mut tool = PatternTool::default();
            tool.pick_at(&doc, a, at);
            let along = PatternDirection::Axis(TargetAxis::X);
            ops.extend(
                tool.linear_op(output, 2, along.clone(), common::len(1.0))
                    .ok()
                    .map(|op| ("row", op)),
            );
            ops.extend(
                tool.circular_op(
                    output,
                    2,
                    PatternDirection::Axis(TargetAxis::Z),
                    common::ang(1.0),
                )
                .ok()
                .map(|op| ("ring", op)),
            );
        }
        let mut part = PartTool::default();
        part.pick_at(&doc, a, at);
        let k = [0, 1, 5, -1][dice.roll(4)];
        ops.extend(part.instance_op(k).ok().map(|op| ("part", op)));
        for (tool, op) in ops {
            let offer = session.creation_refusal(&op).map(|r| r.to_string());
            let press = pressed(session, op.clone());
            tally.judged(tool, &format!("{op:?}"), offer, press);
        }
        combined(session, dice, 1, tally);
    }
}

/// A union or an intersection with its picks in reverse; `None` for a cut.
fn reversed(spec: &BooleanSpec) -> Option<BooleanSpec> {
    let turned = |members: &[pncad::document::BodyRead<_>]| members.iter().rev().cloned().collect();
    match spec {
        BooleanSpec::Union(members) => Some(BooleanSpec::Union(turned(members))),
        BooleanSpec::Intersect(members) => Some(BooleanSpec::Intersect(turned(members))),
        BooleanSpec::Subtract { .. } => None,
    }
}

/// Combines of two and three random picks, each space asked of the press
/// itself.
fn combined(session: &mut DocSession, dice: &mut Dice, rounds: usize, tally: &mut Tally) {
    for _ in 0..rounds {
        let doc = session.committed_doc().clone();
        let all = drawn(&doc);
        let Some(a) = dice.of(&all) else { return };
        let port = |dice: &mut Dice| [None, Some(0), Some(1), Some(7)][dice.roll(4)];
        let at = port(dice);
        let mut tool = BooleanTool::default();
        tool.set_operation(
            [BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Intersect][dice.roll(3)],
        );
        tool.pick_at(&doc, a, at);
        for _ in 0..=dice.roll(2) {
            if let Some(b) = dice.of(&all) {
                tool.pick_at(&doc, b, port(dice));
            }
        }
        let Ok(spec) = tool.spec() else { continue };
        let offer = session.combine_offer(&spec);
        let operands = spec.operands();
        let mut homes: Vec<VarId> = Vec::new();
        for space in operands.iter().filter_map(|o| doc.operand_space(&o.read)) {
            if !homes.contains(&space) {
                homes.push(space);
            }
        }
        let landed: Vec<VarId> = homes
            .iter()
            .copied()
            .filter(|&home| {
                let relates = all_into(&doc, &operands, home);
                pressed(
                    session,
                    SessionOp::AddBoolean {
                        spec: spec.clone(),
                        relates,
                    },
                )
                .is_none()
            })
            .collect();
        match offer.op {
            Ok(op) => {
                let into = match &op {
                    SessionOp::AddBoolean { relates, .. } => {
                        relates.first().map(Relation::into_space)
                    }
                    _ => None,
                };
                let press = pressed(session, op);
                tally.judged("combine", &format!("{spec:?}"), None, press);
                let turned = reversed(&spec);
                let first = match turned {
                    // A cut stands in the first space that lands. So does a
                    // body made of one body alone, which has no other.
                    None => landed.first().copied(),
                    // A union's or an intersection's does not turn on the
                    // picks, and is one that lands.
                    Some(_) => into.filter(|space| landed.contains(space)),
                };
                tally.later += usize::from(first.is_some() && first != homes.first().copied());
                if into.is_some() && into != first {
                    tally.passed_over += 1;
                    tally.faults.push(format!(
                        "combine {spec:?} into {into:?}, first that lands {first:?} of {landed:?}"
                    ));
                }
                if let Some(turned) = turned {
                    let other = session.combine_offer(&turned).op.ok();
                    let other = other.map(|op| match op {
                        SessionOp::AddBoolean { relates, .. } => {
                            relates.first().map(Relation::into_space)
                        }
                        _ => None,
                    });
                    if other != Some(into) {
                        tally.passed_over += 1;
                        tally.faults.push(format!(
                            "combine {spec:?} into {into:?}, picked in reverse {other:?}"
                        ));
                    }
                }
            }
            Err(why) => {
                *tally.withheld.entry("combine".to_owned()).or_default() += 1;
                if homes.len() < 2 {
                    let bare = SessionOp::AddBoolean {
                        spec: spec.clone(),
                        relates: Vec::new(),
                    };
                    let press = pressed(session, bare);
                    let offer = Some(why.to_string());
                    tally.judged("combine in one space", &format!("{spec:?}"), offer, press);
                }
                if !landed.is_empty() {
                    tally.passed_over += 1;
                    tally.faults.push(format!(
                        "combine {spec:?} withheld ({why}), lands in {landed:?}"
                    ));
                }
            }
        }
    }
}

fn sweep_seeds(seeds: std::ops::Range<u64>) {
    let tol = Tol::witness();
    let mut tally = Tally::default();
    for seed in seeds {
        let (mut session, log) = grown(seed, tol);
        let before = tally.faults.len();
        swept(&mut session, &mut Dice(seed ^ 0xabcd), 6, &mut tally);
        if tally.faults.len() > before {
            tally.faults.push(format!("  seed {seed}: {log:?}"));
        }
    }
    eprintln!(
        "lands {:#?}\nwithheld {:#?}\nlater {}",
        tally.lands, tally.withheld, tally.later
    );
    assert!(
        tally.faults.is_empty(),
        "{} faults, {} spaces: {:#?}",
        tally.faults.len(),
        tally.passed_over,
        &tally.faults[..tally.faults.len().min(12)]
    );
}

/// Seeds to run, `REVIEW_SEEDS` in one shard of four.
fn shard(k: u64) {
    let n: u64 = std::env::var("REVIEW_SEEDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(8);
    sweep_seeds(k * 1_000_000..k * 1_000_000 + n);
}

#[test]
fn every_offer_is_the_press_over_grown_documents_0() {
    shard(0);
}
#[test]
fn every_offer_is_the_press_over_grown_documents_1() {
    shard(1);
}
#[test]
fn every_offer_is_the_press_over_grown_documents_2() {
    shard(2);
}

/// The same over a workspace's assembly, whose copies are parts of other
/// files, one of them in a space of its own.
#[test]
fn every_offer_is_the_press_over_parts_added_from_files() {
    let tol = Tol::witness();
    let bench = common::asm::bench("review-combine-offers", tol);
    let mut session = common::asm::open_bench(&bench, tol);
    common::asm::unpin(&mut session, bench.post_b);
    let one = common::xy_box_in(&mut session, BOX);
    session.pump();
    let _ = tried(&mut session, row(bench.post_b, 2));
    let _ = tried(&mut session, row(one, 2));
    let mut tally = Tally::default();
    swept(&mut session, &mut Dice(7), 60, &mut tally);
    eprintln!(
        "lands {:#?}\nwithheld {:#?}\nlater {}",
        tally.lands, tally.withheld, tally.later
    );
    assert!(tally.faults.is_empty(), "{:#?}", tally.faults);
}

/// **A row's step waits for the run of the document it is written in**,
/// one that is pending and one that was cancelled alike, and is measured
/// once that run lands. The pattern tool's panel and its press read this
/// one answer (`the_patterns_commit_waits_for_the_run_and_says_so`, in
/// the app, drives it).
#[test]
fn a_rows_step_waits_for_the_run_pending_or_cancelled() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("review-cancelled", tol), tol);
    let body = common::xy_box_in(&mut session, BOX);
    session.pump();
    let mut tool = PatternTool::default();
    tool.pick_at(session.committed_doc(), body, None);
    let read = tool.read().expect("held");
    let measured = session.step_clear_of(&read).expect("landed");
    let waits = |session: &DocSession| {
        let refused = session.step_clear_of(&read).expect_err("no run");
        assert_eq!(refused.to_string(), viewer::nodes::Waits::RUN);
    };
    common::xy_box_in(&mut session, BOX);
    waits(&session);
    session.perform(SessionOp::CancelEvaluation);
    session.pump();
    assert!(session.busy() && !session.running(), "cancelled");
    waits(&session);
    session.perform(SessionOp::Reevaluate);
    session.pump();
    assert_eq!(session.step_clear_of(&read).expect("landed"), measured);
}

/// **A row's refusal does not hang on its spacing**: zero, negative, tiny,
/// very large and driven, over each body of a grown document.
#[test]
fn a_rows_refusal_is_the_same_at_any_spacing() {
    let tol = Tol::witness();
    let mut differ = Vec::new();
    for seed in 0..12 {
        let (mut session, _) = grown(seed, tol);
        let doc = session.committed_doc().clone();
        for body in drawn(&doc) {
            for (output, _) in PatternOutputChoice::ALL {
                let mut tool = PatternTool::default();
                tool.pick_at(&doc, body, None);
                let mut answers = Vec::new();
                for by in [1.0, 0.0, -0.02, 1e-12, 1e9, 1e300] {
                    let along = PatternDirection::Axis(TargetAxis::X);
                    let Ok(op) = tool.linear_op(output, 2, along, common::len(by)) else {
                        continue;
                    };
                    let offer = session.creation_refusal(&op).map(|r| r.to_string());
                    let press = pressed(&mut session, op);
                    if offer != press {
                        differ.push(format!("{by}: offer {offer:?}, press {press:?}"));
                    }
                    answers.push(offer);
                }
                if answers.windows(2).any(|pair| pair[0] != pair[1]) {
                    differ.push(format!("seed {seed} {body:?}: {answers:?}"));
                }
            }
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
}

/// **A kept answer is of the document it is asked of**: after each edit,
/// undo and redo the answer is the one a fresh session gives.
#[test]
fn a_kept_answer_is_the_one_asked_afresh() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("review-kept", tol), tol);
    let s = &mut session;
    let (a, b) = (common::xy_box_in(s, BOX), common::xy_box_in(s, BOX));
    s.pump();
    let doc = s.committed_doc().clone();
    let mut tool = SplitTool::new();
    tool.pick(&doc, a);
    tool.pick_plane(&doc, face_on(&doc, b, 0).expect("a cap"));
    let split = tool.offered(s.evaluation()).expect("held");
    let part = SessionOp::AddPart {
        of: a,
        select: PartSelectSpec::Instance(0),
    };
    let union = BooleanSpec::Union(vec![a.into(), b.into()]);
    let ask = |s: &DocSession| {
        let said = |op: &SessionOp| s.creation_refusal(op).map(|r| r.to_string());
        let offer = s.combine_offer(&union);
        (
            said(&split),
            said(&part),
            said(&split),
            format!("{:?}", offer.op.map_err(|e| e.to_string())),
        )
    };
    let fresh = |s: &DocSession| {
        let mut other = common::inline_without_door(s.committed_doc().clone(), tol);
        other.pump();
        ask(&other)
    };
    for act in [
        row(a, 2),
        SessionOp::Undo,
        SessionOp::Redo,
        SessionOp::DeleteNode { node: b },
        SessionOp::Undo,
        SessionOp::DeleteNode { node: a },
        SessionOp::Undo,
    ] {
        let _ = ask(s);
        let named = format!("{act:?}");
        let out = s.perform(act);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let pending = ask(s);
        s.pump();
        let landed = ask(s);
        assert_eq!(landed, fresh(s), "{named}");
        assert_eq!(pending, landed, "{named}, while its run is pending");
    }
}

/// **A unit picked for a row whose components already differ is one
/// step**: one of them is written in the picked unit already.
#[test]
fn a_unit_picked_over_components_that_differ_is_one_step() {
    use pncad::prelude::IN;
    use pncad::quantity::CM;
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("review-units", tol), tol);
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::circle_at([0.02, 0.0], 0.005).into()],
        },
    );
    let node = common::session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::Y,
                [common::len(0.001), common::len(0.001)],
                common::ang(0.0),
            ),
            angle: common::ang(core::f64::consts::TAU),
        },
    );
    let point = [
        pncad::document::LineMove::SlideX,
        pncad::document::LineMove::SlideY,
    ]
    .map(pncad::document::SlotId::AxisLine);
    let mut pick = |slots: Vec<pncad::document::SlotId>, unit| {
        let steps = session.history().len();
        let out = session.perform(SessionOp::SetSlotUnit { node, slots, unit });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert_eq!(session.history().len(), steps + 1);
    };
    pick(vec![point[0]], CM.def());
    pick(point.to_vec(), CM.def());
    pick(point.to_vec(), IN.def());
}

/// **An answer is kept while the document it is of stands**: a value
/// dragged elsewhere previews on a scratch document, and the committed one,
/// which the offer reads, does not move, so the refusal is the one held.
#[test]
fn a_drag_elsewhere_asks_no_answer_again() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("review-drag", tol), tol);
    let s = &mut session;
    let (a, b) = (common::xy_box_in(s, BOX), common::xy_box_in(s, BOX));
    s.pump();
    // Refused, so that the answer is an `Arc` whose identity can be read.
    let op = SessionOp::AddPart {
        of: a,
        select: PartSelectSpec::Instance(0),
    };
    let first = s.creation_refusal(&op).expect("no pattern");
    let again = s.creation_refusal(&op).expect("no pattern");
    assert!(std::sync::Arc::ptr_eq(&first, &again), "premise: kept");
    let slot = pncad::document::SlotId::Distance;
    let begun = s.perform(SessionOp::BeginGesture { node: b, slot });
    assert!(begun.refusal.is_none(), "{:?}", begun.refusal);
    let mut asked = 0;
    for k in 1..=5 {
        let out = s.perform(SessionOp::PreviewGesture {
            node: b,
            slot,
            value: 0.01 + 0.001 * f64::from(k),
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        s.pump();
        let held = s.creation_refusal(&op).expect("no pattern");
        asked += usize::from(!std::sync::Arc::ptr_eq(&first, &held));
    }
    assert_eq!(asked, 0, "asked again on {asked} of 5 frames of the drag");
}

#[cfg(feature = "app")]
mod driven {
    use super::*;
    use eframe::egui;
    use pncad::document::DocEdit;
    use viewer::app::drive::Driver;

    /// Two bodies in two spaces, a shell of the first, a row of the second
    /// and a datum in each space, all named and saved.
    fn stored(tag: &str) -> std::path::PathBuf {
        let tol = pncad::tolerance::witness();
        let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
        let s = &mut session;
        let (one, two) = (common::xy_box_in(s, BOX), common::xy_box_in(s, BOX));
        s.pump();
        let shell = tried(
            s,
            SessionOp::AddShell {
                target: one,
                thickness: common::len(0.002),
                open: Vec::new(),
            },
        )
        .expect("a shell");
        let rowed = tried(s, row(two, 2)).expect("a row");
        let datum = |s: &mut DocSession, of| {
            let space = s.committed_doc().node_space(of).expect("a space");
            tried(s, SessionOp::AddDatum { space, seat: None }).expect("a datum")
        };
        let (near, far) = (datum(s, one), datum(s, two));
        let mut doc = s.committed_doc().clone();
        for (node, label) in [
            (one, "Body 1"),
            (two, "Body 2"),
            (shell, "Shell 1"),
            (rowed, "Row 1"),
            (near, "Near 1"),
            (far, "Far 1"),
        ] {
            let edit = DocEdit::SetLabel {
                node,
                label: Some(pncad::document::Label::new(label).expect("a label")),
            };
            doc = doc.apply(&edit, tol).expect("labelled").doc;
        }
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        let file = common::tempdir(tag).join("offers.pncad");
        let saved = session.perform(SessionOp::Save(file.clone()));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
        file
    }

    /// The file the pictures are taken of, kept at `REVIEW_KEEP`.
    #[test]
    #[ignore = "writes a file for the drive example"]
    fn keeps_the_document() {
        let to = std::env::var("REVIEW_KEEP").expect("REVIEW_KEEP");
        std::fs::copy(stored("review-pictures"), to).expect("copied");
    }

    fn holding(tag: &str, width: f32, tool: &str, picks: &[&str]) -> Driver {
        let file = stored(tag);
        let prefs = file.with_file_name("prefs.toml");
        let mut d = Driver::start(prefs, pncad::tolerance::witness()).expect("starts");
        d.open(&file).expect("opens");
        d.resize(egui::vec2(width, 900.0));
        d.settle().expect("settles");
        d.click("Fit", 0).expect("the graph whole");
        d.settle().expect("settles");
        d.click("Combine", 0).expect("the menu");
        d.settle().expect("settles");
        d.click(tool, 0).expect("the tool");
        for pick in picks {
            d.click(pick, 0).expect("a graph box");
        }
        d.settle().expect("settles");
        d
    }

    /// **The commit and Cancel stand where they did whichever way the last
    /// pick is answered**, wide and narrow: the same panel with a plane the door
    /// takes and one it refuses.
    #[test]
    fn cancel_stands_still_as_the_commit_greys() {
        for width in [1600.0, 1100.0, 800.0] {
            for (tool, commit, taken, refused) in [
                (
                    "Split tool…",
                    "Commit split",
                    &["Body 1", "Near 1"][..],
                    &["Body 1", "Far 1"][..],
                ),
                (
                    "Mirror tool…",
                    "Commit mirror",
                    &["Body 1", "Near 1"],
                    &["Body 1", "Far 1"],
                ),
                ("Pattern tool…", "Commit pattern", &["Body 1"], &[]),
                // The tool says more over a pattern, under the commit.
                ("Pattern tool…", "Commit pattern", &["Row 1"], &[]),
                (
                    "Projection tool…",
                    "Commit projection",
                    &["Row 1"],
                    &["Body 1"],
                ),
            ] {
                let live = holding("review-cancel", width, tool, taken);
                assert!(live.shows(commit), "{tool} at {width}: {}", live.dump());
                let mut greyed = holding("review-cancel", width, tool, refused);
                let at = |d: &Driver| [commit, "Cancel"].map(|text| d.find(text, 0).expect(text));
                assert_eq!(at(&live), at(&greyed), "{tool} at {width}");
                assert!(
                    matches!(
                        greyed.click(commit, 0),
                        Err(viewer::app::drive::DriveError::Disabled { .. })
                    ),
                    "{tool} at {width}: {}",
                    greyed.dump()
                );
            }
        }
    }
}
