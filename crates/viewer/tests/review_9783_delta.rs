//! **What the product door says stays true over many documents**: a
//! family united in part, random walks of edits, and a worker under edits.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use crate::rows_in_lists::boxes;
use pncad::document::{
    BodyRead, Doc, Formula, Node, Operand, ProfileProgram, RecipeNodeId, SlotId, VarId,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, StableName};
use viewer::recourse::{Failure, Offer, ProductAct, offers};
use viewer::session::{BooleanSpec, DocSession, SessionOp};

type D = Doc<ProfileProgram>;

fn cap(doc: &editor_core::ProfileDoc, body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            doc,
            body,
            end,
            geom_core::Tol::witness(),
        )],
    }
}

fn did(session: &mut DocSession, op: SessionOp) -> Option<RecipeNodeId> {
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    out.made
}

fn placed(session: &mut DocSession, body: RecipeNodeId, name: &'static str) -> RecipeNodeId {
    let op = common::place_named(session.committed_doc(), body, name);
    did(session, op).expect("a copy")
}

fn new_session(tag: &str) -> DocSession {
    let tol = Tol::witness();
    common::inline_without_door(Doc::empty_derived(tag, tol), tol)
}

fn rest_op(
    doc: &editor_core::ProfileDoc,
    copy: RecipeNodeId,
    of: RecipeNodeId,
    on: RecipeNodeId,
    root: RecipeNodeId,
) -> SessionOp {
    SessionOp::AddMate {
        placement: copy,
        mate: Box::new(crate::fixture::rest(
            Operand::select(Operand::Node(of), vec![cap(doc, of, CapEnd::Start)]),
            Operand::select(Operand::Node(on), vec![cap(doc, root, CapEnd::End)]),
        )),
        values: Vec::new(),
    }
}

fn rest_in(
    session: &mut DocSession,
    copy: RecipeNodeId,
    of: RecipeNodeId,
    on: RecipeNodeId,
    root: RecipeNodeId,
) {
    let home = session.committed_doc().node_space(on).expect("a body");
    if session.committed_doc().node_space(copy) != Some(home) {
        common::into_space(session, copy, home);
        session.pump();
    }
    common::commit_mate(
        session,
        rest_op(session.committed_doc(), copy, of, on, root),
    );
}

fn plate_and_bolt(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = new_session(tag);
    let plate = common::xy_box_in(&mut session, [0.04, 0.04, 0.005]);
    let bolt = common::xy_box_in(&mut session, [0.005, 0.005, 0.02]);
    session.pump();
    (session, plate, bolt)
}

fn act_on(session: &mut DocSession, node: RecipeNodeId, body: Option<u32>) -> Option<ProductAct> {
    let act = session.tried_out(|session| session.product_act(node, body));
    assert_eq!(act.waits, None);
    act.answer
}

fn pattern_op(body: RecipeNodeId, count: i64) -> SessionOp {
    SessionOp::AddPattern {
        input: body.into(),
        count,
        rule: viewer::session::PatternRuleSpec::Linear {
            direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
            spacing: common::len(0.01),
        },
    }
}

fn filleted(session: &mut DocSession, body: RecipeNodeId, radius: f64) -> Option<RecipeNodeId> {
    let edge = pncad::select::all_edges(session.evaluation()?, body)
        .into_iter()
        .next()?;
    let out = session.perform(SessionOp::AddFillet {
        target: body,
        radius: common::len(radius),
        selection: vec![edge],
    });
    session.pump();
    out.made
}

/// **The bolts left of a row stay mated to the plate one of them was
/// welded to.**
///
/// Red if the mate is taken to be inside the weld alone.
#[test]
fn the_rest_of_a_family_stays_mated_to_the_plate_one_member_is_welded_to() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783d-welded-one");
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    let family = did(&mut session, pattern_op(copy, 3)).expect("a family");
    let (doc, weld) = common::inserted(
        session.committed_doc(),
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![
                BodyRead::plain(Operand::Node(plate)),
                BodyRead::indexed(Operand::Node(family), vec![Formula::count(1)]),
            ]),
        },
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    assert!(!session.run_standing().lacks(weld), "the weld builds");
    let act = act_on(&mut session, weld, None).expect("a body");
    let rest = act_on(&mut session, family, None).expect("a body");
    let alone = name(session.committed_doc(), weld);
    assert_ne!(
        act.label,
        format!("Place {alone} into the world and add to the product"),
        "{:?}: the two bolts left are mated to the plate the weld is made of",
        rest.held
    );
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        usize::try_from((self.0 >> 33) % (n.max(1) as u64)).expect("small")
    }
}

/// What every body reachable from the product is, as reads of drawn
/// bodies.
fn made(doc: &D) -> BTreeSet<VarId> {
    viewer::world::product_reads(doc)
        .into_iter()
        .flat_map(|read| viewer::group::bodies_of(doc, read))
        .collect()
}

/// The bodies standing in the world, each with the placement whose copy it
/// stands in: those a `⊔` lists for a copy of one.
fn standing(doc: &D) -> BTreeSet<(RecipeNodeId, VarId)> {
    worlds(doc)
        .into_iter()
        .filter_map(|(at, ..)| Some((at, doc.output(at, 0)?)))
        .flat_map(|(at, copy)| {
            let bodies = viewer::group::bodies_of(doc, copy);
            let whole = bodies == [copy];
            bodies.into_iter().filter_map(move |body| {
                let body = if whole { doc.copied_read(at)? } else { body };
                Some((at, viewer::group::drawn_as(doc, body)?))
            })
        })
        .collect()
}

/// `body` as a control that places it says it.
fn body_said(doc: &D, body: VarId) -> String {
    let (node, port) = doc.defined_by(body).expect("a body");
    viewer::nodes::spelled_body(doc, node, port.into())
}

fn failures(session: &DocSession) -> BTreeSet<RecipeNodeId> {
    let standing = session.run_standing();
    let doc = session.committed_doc();
    doc.ids()
        .into_iter()
        .filter(|&id| standing.lacks(id))
        .filter(|&id| {
            session
                .evaluation()
                .is_some_and(|ev| viewer::nodes::own_error(id, ev).is_some())
        })
        .collect()
}

/// What each world placement copies.
fn worlds(doc: &D) -> Vec<(RecipeNodeId, Option<VarId>, String)> {
    doc.placements()
        .into_iter()
        .filter(|&p| doc.node_space(p) == Some(VarId::WORLD))
        .map(|p| {
            (
                p,
                doc.copied_read(p)
                    .map(|read| doc.through_sources(read).read),
                format!("{:?}", crate::fixture::bundle(doc, p)),
            )
        })
        .collect()
}

fn name(doc: &D, node: RecipeNodeId) -> String {
    viewer::group::named(doc, &doc.output(node, 0).into_iter().collect::<Vec<_>>())
}

/// One press checked against its label; the document put back.
fn check(session: &mut DocSession, at: &str, label: &str, op: SessionOp, bad: &mut Vec<String>) {
    let before = session.committed_doc().clone();
    let (was, fails, places) = (made(&before), failures(session), worlds(&before));
    let fault = session.product_fault().is_some();
    let out = session.perform(op.clone());
    if let Some(refusal) = out.refusal {
        bad.push(format!("{at}: {label:?} REFUSED {refusal:?}"));
        return;
    }
    session.pump();
    let after = session.committed_doc().clone();
    if session.product_fault().is_some() && !fault {
        bad.push(format!(
            "{at}: {label:?} RAISES {:?}",
            session.product_fault()
        ));
    }
    let now = failures(session);
    if !now.is_subset(&fails) {
        let new: Vec<String> = now
            .difference(&fails)
            .map(|&id| {
                format!(
                    "{:?} {:?}",
                    after
                        .node(id)
                        .map(|n| format!("{n:?}").chars().take(40).collect::<String>()),
                    session
                        .evaluation()
                        .and_then(|ev| viewer::nodes::own_error(id, ev))
                )
            })
            .collect();
        bad.push(format!("{at}: {label:?} {op:?} NEW FAILURES {new:?}"));
    }
    for body in made(&after).difference(&was) {
        let said = viewer::group::named(&after, &[*body]);
        // A copy the press makes is said as the body it places.
        let placed = after
            .operation_of(*body)
            .and_then(|copy| after.copy_index().get(copy))
            .map(|copy| copy.copied)
            .map(|of| viewer::nodes::spelled_body(&after, of.node, of.port.unwrap_or(0).into()));
        if !label.contains(&said)
            && !placed.is_some_and(|placed| label.contains(&placed))
            && label != "Add to the product"
            && !label.contains(" replacing ")
        {
            bad.push(format!("{at}: {label:?} brings {said} unsaid"));
        }
    }
    // What the label says goes into the world is what goes there: each
    // body standing there that did not, as the copy moved or the body
    // placed, and nothing else.
    let said = label
        .split_once(" into the world and ")
        .map_or("", |(placed, _)| placed);
    let mut left = said.to_lowercase();
    let stood = standing(&before);
    for (at, body) in standing(&after).difference(&stood) {
        let moved = before.node(*at).is_some() && before.node_space(*at) != Some(VarId::WORLD);
        let named = if moved {
            name(&before, *at)
        } else {
            body_said(&before, *body)
        };
        match left.find(&named.to_lowercase()) {
            Some(found) => left.replace_range(found..found + named.len(), ""),
            None => bad.push(format!(
                "{at:?}: {label:?} puts {named} into the world unsaid"
            )),
        }
    }
    let rest = left
        .replace("place", "")
        .replace("move", "")
        .replace("and", "");
    if !rest.replace(',', "").trim().is_empty() {
        bad.push(format!(
            "{at}: {label:?} says {rest:?} goes into the world, and it does not"
        ));
    }
    for (place, copies, bundle) in &places {
        let there = worlds(&after).into_iter().find(|(p, ..)| p == place);
        match there {
            None => bad.push(format!("{at}: {label:?} loses a placement")),
            Some((_, to, b)) => {
                if (to != *copies || b != *bundle) && !label.contains(&name(&before, *place)) {
                    bad.push(format!(
                        "{at}: {label:?} changes {} unsaid",
                        name(&before, *place)
                    ));
                }
            }
        }
    }
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    session.pump();
    if !session.committed_doc().bit_eq(&before) {
        bad.push(format!("{at}: {label:?} one undo does not restore"));
    }
}

fn walk(seed: u64) -> (Vec<String>, usize) {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let (mut session, plate, bolt) = plate_and_bolt(&format!("r9783d-{seed}"));
    let mut bad = Vec::new();
    let mut trail: Vec<String> = Vec::new();
    let mut presses = 0;
    let first = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, first, bolt, plate, plate);
    for step in 0..9 {
        let doc = session.committed_doc().clone();
        let standing = session.run_standing();
        let home = doc.node_space(plate);
        let bodies: Vec<RecipeNodeId> = doc
            .ids()
            .into_iter()
            .filter(|&id| {
                doc.output(id, 0).is_some_and(|out| {
                    viewer::world::has_a_body_to_add(&doc, &standing, id, None)
                        && doc.space_of(out) == home
                }) && !matches!(doc.node(id), Some(Node::Assemble { .. }))
            })
            .collect();
        let drawn: Vec<RecipeNodeId> = bodies
            .iter()
            .copied()
            .filter(|&id| viewer::world::is_drawn(&doc, &standing, id))
            .collect();
        let pick = |rng: &mut Rng, of: &[RecipeNodeId]| of[rng.below(of.len())];
        let any = if drawn.is_empty() {
            plate
        } else {
            pick(&mut rng, &drawn)
        };
        let what = rng.below(14);
        let op: Option<SessionOp> = match what {
            0 | 1 => {
                let copy = placed(&mut session, bolt, "bolt");
                rest_in(&mut session, copy, bolt, plate, plate);
                None
            }
            2 => {
                let _ = filleted(&mut session, any, 0.0003);
                None
            }
            3 | 4 => std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                common::cut_across(&session, any, 0.002)
            }))
            .ok()
            .map(|plane| SessionOp::AddSplit {
                target: any.into(),
                plane,
            }),
            5 => {
                let other = pick(&mut rng, &bodies);
                (other != any)
                    .then(|| BooleanSpec::Union(vec![any.into(), other.into()]))
                    .and_then(|spec| session.combine_offer(&spec).op.ok())
            }
            6 => Some(pattern_op(any, 2)),
            7 => {
                let other = pick(&mut rng, &bodies);
                (other != any)
                    .then(|| BooleanSpec::Subtract {
                        from: any.into(),
                        tool: vec![other.into()],
                    })
                    .and_then(|spec| session.combine_offer(&spec).op.ok())
            }
            8..=10 => Some(SessionOp::AddToProduct {
                node: any,
                body: None,
            }),
            11 => Some(SessionOp::TakeFromProduct {
                node: any,
                body: None,
            }),
            12 => {
                if !matches!(doc.node(any), Some(Node::Place { .. })) {
                    let op = common::place_named(session.committed_doc(), any, "again");
                    let _ = session.perform(op);
                    session.pump();
                }
                None
            }
            _ => Some(SessionOp::Undo),
        };
        let said = op
            .as_ref()
            .map(|op| format!("{op:?}").chars().take(14).collect::<String>());
        if let Some(op) = op {
            let out = session.perform(op);
            session.pump();
            trail.push(format!(
                "{what}:{} {}{}",
                said.unwrap_or_default(),
                name(&doc, any),
                if out.refusal.is_some() {
                    " (refused)"
                } else {
                    ""
                }
            ));
        } else {
            trail.push(format!("{what} {}", name(&doc, any)));
        }
        // Every control the properties pane would draw live.
        let doc = session.committed_doc().clone();
        let standing = session.run_standing();
        let at = format!("seed {seed} step {step} [{}]", trail.join("; "));
        for id in doc.ids() {
            for body in [None, Some(0), Some(1)] {
                let ports = doc.outputs(id).len();
                if (ports > 1) != body.is_some() {
                    continue;
                }
                if !viewer::world::has_a_body_to_add(&doc, &standing, id, body) {
                    continue;
                }
                let var = viewer::world::body_read(&doc, id, body)
                    .and_then(|read| viewer::world::read_var(&doc, &read));
                let held = var.is_some_and(|var| {
                    viewer::group::in_product(&doc, var)
                        .is_some_and(|listed| listed.shows(&doc, body))
                });
                let Some(act) = act_on(&mut session, id, body) else {
                    continue;
                };
                if act.held.is_none()
                    && ((held && act.joins)
                        || (!held && viewer::world::is_drawn(&doc, &standing, id)))
                {
                    presses += 1;
                    check(
                        &mut session,
                        &at,
                        &act.label,
                        SessionOp::AddToProduct { node: id, body },
                        &mut bad,
                    );
                }
                if held {
                    presses += 1;
                    let var = var.expect("held");
                    let label = viewer::group::take_out_label(&doc, var, body);
                    let was = made(&doc);
                    let out = session.perform(SessionOp::TakeFromProduct { node: id, body });
                    if out.refusal.is_some() {
                        bad.push(format!("{at}: {label:?} TAKE REFUSED {:?}", out.refusal));
                        continue;
                    }
                    session.pump();
                    let after = session.committed_doc().clone();
                    for gone in was.difference(&made(&after)) {
                        let said = viewer::group::named(&doc, &[*gone]);
                        if !label.contains(&said) && label != "Take out of the product" {
                            bad.push(format!("{at}: {label:?} takes {said} unsaid"));
                        }
                    }
                    assert!(session.perform(SessionOp::Undo).refusal.is_none());
                    session.pump();
                }
            }
        }
        let commits: Vec<(String, SessionOp)> = session.tried_out(|session| {
            let Some(current) = session.whole_run() else {
                return Vec::new();
            };
            current
                .findings()
                .flat_map(|ran| offers(Failure::Run(ran)).drawn)
                .filter_map(|offer| match offer {
                    Offer::Commit(commit) => Some((commit.label.clone(), commit.op.clone())),
                    _ => None,
                })
                .collect()
        });
        for (label, op) in commits {
            if matches!(
                op,
                SessionOp::AddToProduct { .. } | SessionOp::ProductIntoWorld
            ) {
                presses += 1;
                check(&mut session, &at, &label, op, &mut bad);
            }
        }
    }
    (bad, presses)
}

/// **Every live control does what it says**, over documents made by a
/// random walk of fillets, splits, unions, cuts, patterns, copies and
/// presses round a plate with a bolt mated on it: it lands, raises no
/// product fault and no node's own failure, names each body it brings and
/// each world placement it changes, says the bodies it puts there and no
/// other, and is one undo.
#[test]
fn generated_documents() {
    let from_env = |key: &str, or: u64| {
        std::env::var(key)
            .ok()
            .and_then(|said| said.parse().ok())
            .unwrap_or(or)
    };
    let from = from_env("SEED", 0);
    let mut all = 0;
    let mut wrong = Vec::new();
    for seed in from..from + from_env("COUNT", 4) {
        let (bad, presses) = walk(seed);
        all += presses;
        wrong.extend(bad);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(all > 0, "something was pressed");
}

/// What the panes would draw of the product door on `node`.
fn drawn_door(session: &DocSession, node: RecipeNodeId) -> (bool, Option<ProductAct>) {
    let act = session.product_act(node, None);
    let offers: usize = session.whole_run().map_or(0, |current| {
        current
            .findings()
            .map(|ran| offers(Failure::Run(ran)).drawn.len())
            .sum()
    });
    let _ = (session.own_space_held(node), offers);
    (act.waits.is_none(), act.answer)
}

/// **An answer drawn live is the document's own, whatever happens while a
/// trial is out**, and no control is left greyed: a worker's session over
/// random edits, undos, gestures and selections, with frames between them,
/// against an inline session over the same document.
#[test]
fn a_worker_never_answers_for_another_document() {
    use viewer::evalseam::ThreadTrier;
    for seed in 0..12_u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let (mut made, plate, bolt) = plate_and_bolt(&format!("r9783d-race-{seed}"));
        let copy = placed(&mut made, bolt, "bolt");
        rest_in(&mut made, copy, bolt, plate, plate);
        let doc = made.committed_doc().clone();
        let tol = Tol::witness();
        let mut session = common::inline_without_door(doc, tol)
            .with_trials(Box::new(ThreadTrier::spawn().expect("a thread")));
        session.pump();
        let nodes = [plate, bolt, copy];
        let slot = SlotId::Distance;
        let mut dragging = None;
        let mut truth: Vec<(D, RecipeNodeId, Option<ProductAct>)> = Vec::new();
        for _ in 0..80 {
            let node = nodes[rng.below(3)];
            let ops = match (rng.below(9), dragging) {
                (0, None) => vec![SessionOp::AddToProduct { node, body: None }],
                (1, None) => vec![SessionOp::TakeFromProduct { node, body: None }],
                (2 | 3, None) => vec![SessionOp::Undo],
                (4, None) => vec![SessionOp::Redo],
                (5, None) => {
                    dragging = Some(plate);
                    vec![SessionOp::BeginGesture { node: plate, slot }]
                }
                (0..=3, Some(at)) => {
                    let value = 0.004 + 0.001 * rng.below(4) as f64;
                    vec![SessionOp::PreviewGesture {
                        node: at,
                        slot,
                        value,
                    }]
                }
                (4, Some(at)) => {
                    dragging = None;
                    vec![SessionOp::CommitGesture { node: at, slot }]
                }
                (5, Some(_)) => {
                    dragging = None;
                    vec![SessionOp::CancelGesture]
                }
                _ => Vec::new(),
            };
            for op in ops {
                let _ = session.perform(op);
            }
            for _ in 0..rng.below(3) {
                session.pump();
            }
            let asked = nodes[rng.below(3)];
            let (live, act) = drawn_door(&session, asked);
            if live {
                let doc = session.committed_doc().clone();
                let known = truth
                    .iter()
                    .find(|(at, node, _)| *node == asked && at.bit_eq(&doc))
                    .map(|(.., act)| act.clone());
                let want = known.unwrap_or_else(|| {
                    let mut fresh = common::inline_without_door(doc.clone(), tol);
                    fresh.pump();
                    let act = act_on(&mut fresh, asked, None);
                    truth.push((doc, asked, act.clone()));
                    act
                });
                assert_eq!(act, want, "seed {seed}: a live answer of another document");
            }
        }
        if dragging.is_some() {
            let _ = session.perform(SessionOp::CancelGesture);
        }
        let end = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while !nodes.iter().all(|&node| drawn_door(&session, node).0) {
            session.pump();
            std::thread::yield_now();
            assert!(std::time::Instant::now() < end, "seed {seed}: left greyed");
        }
    }
}

/// A pattern of `count` of `body`, one of it at each index.
fn family_of(session: &mut DocSession, body: RecipeNodeId, count: i64) -> RecipeNodeId {
    did(session, pattern_op(body, count)).expect("a family")
}

fn member(family: RecipeNodeId, at: i64) -> BodyRead<Formula> {
    BodyRead::indexed(Operand::Node(family), vec![Formula::count(at)])
}

fn united(session: &mut DocSession, members: Vec<BodyRead<Formula>>) -> RecipeNodeId {
    let op = common::named(session, BooleanSpec::Union(members));
    let made = did(session, op).expect("a union");
    assert!(!session.run_standing().lacks(made), "it builds");
    made
}

/// A pair mated to each other in the plate's space and to nothing else:
/// what no press on the plate's group brings.
fn strangers(session: &mut DocSession, plate: RecipeNodeId) -> [RecipeNodeId; 2] {
    let home = session.committed_doc().node_space(plate).expect("a space");
    let base = common::xy_box_in(session, [0.003, 0.003, 0.003]);
    session.pump();
    let on = placed(session, base, "base");
    common::into_space(session, on, home);
    session.pump();
    let top = placed(session, base, "top");
    common::into_space(session, top, home);
    session.pump();
    common::commit_mate(
        session,
        rest_op(session.committed_doc(), top, base, on, base),
    );
    [on, top]
}

/// The nodes the one group's list reads ([`common::nodes_listed`]).
fn entries(doc: &D) -> Vec<RecipeNodeId> {
    let own = viewer::world::products_own_list(doc);
    let lists: Vec<Vec<RecipeNodeId>> = doc
        .ids()
        .into_iter()
        .filter(|&id| Some(id) != own)
        .filter_map(|id| match doc.node(id)? {
            Node::Assemble { .. } => Some(common::nodes_listed(doc, id)),
            _ => None,
        })
        .collect();
    let [list] = &lists[..] else {
        panic!("one group: {lists:?}")
    };
    let mut list = list.clone();
    list.sort();
    list
}

/// **One press on any of the group brings each of `want`, as many entries
/// as said, and nothing else**; the product then makes a body, and one
/// undo takes it back.
fn one_press_brings(
    session: &mut DocSession,
    clicked: &[RecipeNodeId],
    want: &[(RecipeNodeId, usize)],
) {
    let mut want: Vec<RecipeNodeId> = want
        .iter()
        .flat_map(|&(node, count)| std::iter::repeat_n(node, count))
        .collect();
    want.sort();
    let made = session.committed_doc().clone();
    for &node in clicked {
        let act = act_on(session, node, None).expect("a body");
        assert_eq!(act.held, None, "from {}", name(&made, node));
        did(session, SessionOp::AddToProduct { node, body: None });
        let doc = session.committed_doc();
        assert_eq!(entries(doc), want, "from {}", name(&made, node));
        assert!(session.product_fault().is_none());
        assert!(failures(session).is_empty());
        let again = act_on(session, node, None).expect("a body");
        assert!(!again.joins, "nothing is left to join: {again:?}");
        did(session, SessionOp::Undo);
        assert!(session.committed_doc().bit_eq(&made), "one undo");
    }
}

/// **The pattern on the side a mate reads**: the plate's copy rests on a
/// bolt that is then repeated, and is united with one.
#[test]
fn a_plate_mated_to_a_bolt_keeps_the_pattern_of_it() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783d-to-side");
    let copy = placed(&mut session, plate, "plate");
    rest_in(&mut session, copy, plate, bolt, bolt);
    strangers(&mut session, bolt);
    let family = family_of(&mut session, bolt, 3);
    one_press_brings(&mut session, &[copy, family], &[(copy, 1), (family, 1)]);
    let weld = united(
        &mut session,
        vec![BodyRead::plain(Operand::Node(copy)), member(family, 1)],
    );
    one_press_brings(&mut session, &[weld, family], &[(weld, 1), (family, 2)]);
}

/// **Two of a pattern united with the plate, by one feature or one after
/// the other, leave the third**.
#[test]
fn two_of_a_pattern_united_leave_the_third_mated() {
    for at_once in [true, false] {
        let (mut session, plate, bolt) = plate_and_bolt("r9783d-two-united");
        let copy = placed(&mut session, bolt, "bolt");
        rest_in(&mut session, copy, bolt, plate, plate);
        strangers(&mut session, plate);
        let family = family_of(&mut session, copy, 3);
        let base = BodyRead::plain(Operand::Node(plate));
        let weld = if at_once {
            united(
                &mut session,
                vec![base, member(family, 0), member(family, 1)],
            )
        } else {
            let one = united(&mut session, vec![base, member(family, 0)]);
            united(
                &mut session,
                vec![BodyRead::plain(Operand::Node(one)), member(family, 1)],
            )
        };
        one_press_brings(&mut session, &[weld, family], &[(weld, 1), (family, 1)]);
    }
}

/// **A pattern of nuts on a pattern of bolts, one nut united with one
/// bolt**: the bolts left, the nuts left and the united pair, from any.
///
/// Red if a press on the nuts asks which of the bolts left and the pair is
/// meant, when one press brings both.
#[test]
fn a_pair_united_across_two_patterns_leaves_both_mated() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783d-two-patterns");
    let nut = common::xy_box_in(&mut session, [0.004, 0.004, 0.004]);
    session.pump();
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    let on = placed(&mut session, nut, "nut");
    rest_in(&mut session, on, nut, copy, bolt);
    strangers(&mut session, plate);
    let bolts = family_of(&mut session, copy, 3);
    let nuts = family_of(&mut session, on, 3);
    let pair = united(&mut session, vec![member(bolts, 0), member(nuts, 0)]);
    let want = [(plate, 1), (bolts, 2), (nuts, 2), (pair, 1)];
    one_press_brings(&mut session, &[bolts, pair, nuts], &want);
}

/// **A hole cut by one bolt of a pattern keeps the others**.
#[test]
fn a_member_cut_out_of_the_plate_leaves_the_others_mated() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783d-cut-member");
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    strangers(&mut session, plate);
    let family = family_of(&mut session, copy, 3);
    let op = common::named(
        &session,
        BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![member(family, 1)],
        },
    );
    let cut = did(&mut session, op).expect("a cut");
    assert!(!session.run_standing().lacks(cut), "it builds");
    one_press_brings(&mut session, &[cut, family], &[(cut, 1), (family, 2)]);
}

/// **The united body placed again in the space joins nothing**, and one in
/// the world is what the group takes the place of, once.
#[test]
fn the_united_body_placed_again_stays_out_or_is_the_groups_place() {
    for in_world in [false, true] {
        let (mut session, plate, bolt) = plate_and_bolt("r9783d-placed-again");
        let copy = placed(&mut session, bolt, "bolt");
        rest_in(&mut session, copy, bolt, plate, plate);
        let family = family_of(&mut session, copy, 3);
        let weld = united(
            &mut session,
            vec![BodyRead::plain(Operand::Node(plate)), member(family, 1)],
        );
        let again = placed(&mut session, weld, "again");
        let home = session.committed_doc().node_space(plate).expect("a space");
        let to = if in_world { VarId::WORLD } else { home };
        if session.committed_doc().node_space(again) != Some(to) {
            common::into_space(&mut session, again, to);
            session.pump();
        }
        one_press_brings(&mut session, &[weld, family], &[(weld, 1), (family, 2)]);
        if in_world {
            let act = act_on(&mut session, family, None).expect("a body");
            assert!(act.label.contains(" in place of "), "{}", act.label);
        }
    }
}

/// **A third body mated to a bolt before it was repeated**: what each
/// press says and brings, once one bolt is united with the plate.
#[test]
fn a_washer_on_the_repeated_bolt_comes_with_the_group() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783d-washer");
    let washer = common::xy_box_in(&mut session, [0.004, 0.004, 0.001]);
    session.pump();
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    let on = placed(&mut session, washer, "washer");
    rest_in(&mut session, on, washer, copy, bolt);
    let family = family_of(&mut session, copy, 3);
    let weld = united(
        &mut session,
        vec![BodyRead::plain(Operand::Node(plate)), member(family, 1)],
    );
    one_press_brings(
        &mut session,
        &[weld, family],
        &[(weld, 1), (family, 2), (on, 1)],
    );
}

/// **A second version of a plate takes the place of the first where that has
/// nothing else**: a fillet of the plate goes for another fillet of it. Beside the
/// plate united with one bolt of a pattern it comes beside the union, since the
/// bolt is in nothing else: the plate is there twice, which is seen, and the bolt
/// is not lost, which is not.
///
/// Red if both fillets are listed, or if the union goes and the bolt with it.
#[test]
fn a_second_version_of_a_plate_takes_the_place_of_one_with_nothing_else() {
    for welded in [false, true] {
        let (mut session, plate, bolt) = plate_and_bolt("r9783d-versions");
        let copy = placed(&mut session, bolt, "bolt");
        rest_in(&mut session, copy, bolt, plate, plate);
        let first = if welded {
            let family = family_of(&mut session, copy, 3);
            united(
                &mut session,
                vec![BodyRead::plain(Operand::Node(plate)), member(family, 1)],
            )
        } else {
            filleted(&mut session, plate, 0.001).expect("a fillet")
        };
        let second = filleted(&mut session, plate, 0.0005).expect("a fillet");
        let add = |node| SessionOp::AddToProduct { node, body: None };
        did(&mut session, add(first));
        let before = boxes(&session, "the first");
        did(&mut session, add(second));
        let listed = entries(session.committed_doc());
        assert!(listed.contains(&second), "welded: {welded}");
        assert_eq!(listed.contains(&first), welded, "welded: {welded}");
        // The plate is two of these boxes, and a fillet takes less than a hundredth
        // of one off it.
        let gained = boxes(&session, "the second") - before;
        let want = if welded { 2.0 } else { 0.0 };
        assert!((gained - want).abs() < 0.01, "welded: {welded}: {gained}");
    }
}

/// **A mated pair stays one group when a cut is made of what they were
/// made from**: the plate and the bolt on it each filleted, then the bolt
/// before its fillet cut out of the plate before its own.
///
/// Red if the cut, a third body, takes the two fillets apart.
#[test]
fn a_cut_of_the_originals_does_not_take_two_fillets_apart() {
    let (mut session, plate, bolt) = plate_and_bolt("r9783d-originals-cut");
    let copy = placed(&mut session, bolt, "bolt");
    rest_in(&mut session, copy, bolt, plate, plate);
    strangers(&mut session, plate);
    let base = filleted(&mut session, plate, 0.0005).expect("a fillet");
    let on = filleted(&mut session, copy, 0.0005).expect("a fillet");
    let pair = [(base, 1), (on, 1)];
    one_press_brings(&mut session, &[base, on], &pair);
    let op = common::named(
        &session,
        BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![copy.into()],
        },
    );
    let cut = did(&mut session, op).expect("a cut");
    assert!(!session.run_standing().lacks(cut), "it builds");
    let said: Vec<_> = [base, on, cut]
        .into_iter()
        .map(|node| act_on(&mut session, node, None).expect("a body"))
        .map(|act| (act.named, act.held))
        .collect();
    let together = said[..2]
        .iter()
        .all(|(named, held)| held.is_none() && *named == said[0].0 && named.contains(" and "));
    assert!(together, "{said:#?}");
    one_press_brings(&mut session, &[base, on], &pair);
}
