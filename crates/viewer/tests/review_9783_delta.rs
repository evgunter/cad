//! **What the product door says stays true over many documents**: a
//! family united in part, random walks of edits, and a worker under edits.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use pncad::document::{
    BodyRead, Doc, Formula, Node, Operand, ProfileProgram, RecipeNodeId, SlotId, VarId,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::recourse::{Failure, Offer, ProductAct, offers};
use viewer::session::{BooleanSpec, DocSession, SessionOp};

type D = Doc<ProfileProgram>;

fn cap(body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![RoleSeg::Cap(end)],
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
    copy: RecipeNodeId,
    of: RecipeNodeId,
    on: RecipeNodeId,
    root: RecipeNodeId,
) -> SessionOp {
    SessionOp::AddMate {
        placement: copy,
        mate: Box::new(crate::fixture::rest(
            Operand::select(Operand::Node(of), vec![cap(of, CapEnd::Start)]),
            Operand::select(Operand::Node(on), vec![cap(root, CapEnd::End)]),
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
    common::commit_mate(session, rest_op(copy, of, on, root));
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
    assert_ne!(
        act.label, "Add to the product",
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

fn failures(session: &DocSession) -> BTreeSet<RecipeNodeId> {
    let standing = session.run_standing();
    let doc = session.committed_doc();
    doc.ids()
        .into_iter()
        .filter(|&id| standing.lacks(id))
        .filter(|&id| {
            session
                .evaluation()
                .is_some_and(|ev| viewer::tree::own_error(id, ev).is_some())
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
                        .and_then(|ev| viewer::tree::own_error(id, ev))
                )
            })
            .collect();
        bad.push(format!("{at}: {label:?} {op:?} NEW FAILURES {new:?}"));
    }
    for body in made(&after).difference(&was) {
        let said = viewer::group::named(&after, &[*body]);
        if !label.contains(&said) && label != "Add to the product" && !label.contains(" replacing ")
        {
            bad.push(format!("{at}: {label:?} brings {said} unsaid"));
        }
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
    if !common::same_document(session.committed_doc(), &before) {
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
                    viewer::world::product_read_of(&doc, var).is_some()
                        || viewer::group::listed_in_product(&doc, var).is_some()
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
                    let label = viewer::group::take_out_label(&doc, var);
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
            let Some(current) = session.current() else {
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
/// each world placement it changes, and is one undo.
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
    let offers: usize = session.current().map_or(0, |current| {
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
                    .find(|(at, node, _)| *node == asked && common::same_document(at, &doc))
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
