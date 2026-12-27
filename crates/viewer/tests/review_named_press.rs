//! Review probes of PR 9153: over generated documents, the combine's
//! offer against what its press writes.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{
    AssertionRelation, Doc, DocEdit, Node, Operand, OperandSlot, PairMeasure, ProfileProgram,
    RecipeNodeId, SlotId, SlotValue, TargetAxis, VarId,
};
use pncad::geom_core::Tol;
use std::collections::{BTreeMap, BTreeSet};
use viewer::nodes::RowStatus;
use viewer::session::{
    AssertedClaim, AssertedSeat, BooleanSpec, DocSession, PartSelectSpec, PatternRuleSpec, Refusal,
    SessionOp,
};

/// A small generator: xorshift, so a seed is a document.
struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % (n as u64)).expect("small")
    }
}

fn bodies(session: &DocSession) -> Vec<RecipeNodeId> {
    let doc = session.committed_doc();
    session
        .node_rows()
        .into_iter()
        .filter(|row| matches!(row.status, RowStatus::Ok))
        .map(|row| row.id)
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
                        | Node::InstantiatePart { .. }
                )
            )
        })
        .collect()
}

fn healthy(session: &DocSession) -> BTreeMap<RecipeNodeId, String> {
    session
        .node_rows()
        .into_iter()
        .filter(|row| matches!(row.status, RowStatus::Ok))
        .map(|row| {
            (
                row.id,
                match &row.readout {
                    Some(viewer::nodes::Readout::Asserted(_)) => format!("{:?}", row.readout),
                    _ => String::new(),
                },
            )
        })
        .collect()
}

fn attempt(session: &mut DocSession, op: SessionOp, log: &mut Vec<String>, what: String) {
    let out = session.perform(op);
    if out.refusal.is_none() {
        session.pump();
        log.push(what);
    }
}

fn grow(session: &mut DocSession, rng: &mut Rng, log: &mut Vec<String>) {
    let all = bodies(session);
    if all.is_empty() {
        return;
    }
    let doc = session.committed_doc().clone();
    let pick = |rng: &mut Rng| all[rng.below(all.len())];
    let spaces: Vec<VarId> = all
        .iter()
        .filter_map(|&b| doc.node_space(b))
        .chain([VarId::WORLD])
        .collect();
    let b = pick(rng);
    match rng.below(13) {
        0 | 1 => {
            let s = [
                [0.021, 0.013, 0.008],
                [0.014, 0.022, 0.011],
                [0.009, 0.008, 0.017],
            ][rng.below(3)];
            common::xy_box_in(session, s);
            session.pump();
            log.push("box".into());
        }
        2 | 3 => {
            if let Ok(mut op) = std::panic::catch_unwind(|| common::place_named(&doc, b, "shared"))
            {
                if let SessionOp::Place { target, .. } = &mut op
                    && rng.below(2) == 0
                {
                    *target = Operand::Var(spaces[rng.below(spaces.len())]);
                }
                attempt(session, op, log, format!("place {b:?}"));
            }
        }
        4 | 5 => {
            let rule = PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(TargetAxis::X),
                spacing: common::len(0.03),
            };
            attempt(
                session,
                SessionOp::AddPattern {
                    input: b.into(),
                    count: 2,
                    rule,
                },
                log,
                format!("pattern {b:?}"),
            );
        }
        6 => attempt(
            session,
            SessionOp::AddShell {
                target: b,
                thickness: common::len(0.001),
                open: Vec::new(),
            },
            log,
            format!("shell {b:?}"),
        ),
        7 => {
            if let Ok(plane) = std::panic::catch_unwind(|| {
                let s = common::inline_without_door(doc.clone(), Tol::witness());
                common::cut_across(&s, b, 0.0)
            }) {
                attempt(
                    session,
                    SessionOp::AddMirror {
                        body: b.into(),
                        plane,
                    },
                    log,
                    format!("mirror {b:?}"),
                );
            }
        }
        8 => {
            let c = pick(rng);
            attempt(
                session,
                SessionOp::AddAssertion {
                    a: AssertedSeat::Body(b.into()),
                    b: AssertedSeat::Body(c.into()),
                    claim: AssertedClaim::Value {
                        measure: PairMeasure::Gap,
                        relation: AssertionRelation::AtMost,
                        bound: common::len(1.0),
                    },
                },
                log,
                format!("gap {b:?} {c:?}"),
            );
        }
        9 => attempt(
            session,
            SessionOp::AddToProduct {
                node: b,
                body: None,
            },
            log,
            format!("product {b:?}"),
        ),
        10 => attempt(
            session,
            SessionOp::AddPart {
                of: b,
                select: PartSelectSpec::Instance(1),
            },
            log,
            format!("member of {b:?}"),
        ),
        11 => attempt(
            session,
            SessionOp::DeleteNode { node: b },
            log,
            format!("delete {b:?}"),
        ),
        _ => {
            use pncad::prelude::{CapEnd, EntityKind, StableName};
            // A copy resting on another copy of the same body.
            let copies: Vec<RecipeNodeId> = all
                .iter()
                .copied()
                .filter(|&n| matches!(doc.node(n), Some(Node::Place { .. })))
                .collect();
            if copies.len() < 2 {
                return;
            }
            let (on, to) = (
                copies[rng.below(copies.len())],
                copies[rng.below(copies.len())],
            );
            let base = |n: RecipeNodeId| {
                let mut read = doc.copied_read(n)?;
                loop {
                    read = doc.through_sources(read).read;
                    let (node, _) = doc.defined_by(read)?;
                    match doc.node(node) {
                        Some(Node::Place { source, .. }) => read = source.read,
                        Some(Node::Extrude { .. }) => return Some(node),
                        _ => return None,
                    }
                }
            };
            let (Some(ob), Some(tb)) = (base(on), base(to)) else {
                return;
            };
            let cap = |node, end| StableName {
                kind: EntityKind::Face,
                node,
                path: vec![editor_core::test_support::cap_role(
                    session.committed_doc(),
                    node,
                    end,
                    geom_core::Tol::witness(),
                )],
            };
            let Some(src) = doc.copied_read(on) else {
                return;
            };
            attempt(
                session,
                SessionOp::AddMate {
                    placement: on,
                    mate: Box::new(crate::fixture::rest(
                        Operand::select(Operand::Var(src), vec![cap(ob, CapEnd::Start)]),
                        Operand::select(Operand::Node(to), vec![cap(tb, CapEnd::End)]),
                    )),
                    values: Vec::new(),
                },
                log,
                format!("mate {on:?} on {to:?}"),
            );
        }
    }
}

/// Every body node its own name, `N0`, `N1`, ….
fn labelled(session: &DocSession) -> (DocSession, BTreeMap<RecipeNodeId, String>) {
    let tol = session.tol();
    let mut doc = session.committed_doc().clone();
    let mut names = BTreeMap::new();
    for (i, node) in doc.ids().into_iter().enumerate() {
        let name = format!("N{i}N");
        doc = doc
            .apply(
                &DocEdit::SetLabel {
                    node,
                    label: Some(pncad::document::Label::new(name.as_str()).expect("a label")),
                },
                tol,
            )
            .expect("labelled")
            .doc;
        names.insert(node, name);
    }
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    (session, names)
}

/// The document in short, for a fault.
fn describe(session: &DocSession, names: &BTreeMap<RecipeNodeId, String>) -> Vec<String> {
    let doc = session.committed_doc();
    let mut said = vec![format!(
        "product {:?}",
        doc.product()
            .and_then(|p| doc.operation_of(p))
            .map(|n| names.get(&n).cloned().unwrap_or_default())
    )];
    for (n, name) in names {
        let kind = doc.node(*n).map(|n| format!("{n:?}")).unwrap_or_default();
        let kind = kind.split([' ', '(']).next().unwrap_or_default().to_owned();
        let readers: Vec<_> = doc
            .readers(*n, false)
            .iter()
            .map(|r| names.get(r).cloned().unwrap_or_default())
            .collect();
        said.push(format!(
            "{name} {kind} in {:?} read by {readers:?}",
            doc.node_space(*n)
                .and_then(|s| doc.defined_by(s))
                .map(|(n, _)| names.get(&n).cloned().unwrap_or_default())
        ));
    }
    said
}

/// A spec by its operands' names.
fn spelled(
    spec: &BooleanSpec,
    doc: &Doc<ProfileProgram>,
    names: &BTreeMap<RecipeNodeId, String>,
) -> String {
    let ops: Vec<_> = spec
        .operands()
        .iter()
        .map(|o| {
            format!(
                "{}{}",
                viewer::world::read_output(doc, &o.read)
                    .map(|(n, _)| names.get(&n).cloned().unwrap_or_default())
                    .unwrap_or_default(),
                if o.is_indexed() { "[1]" } else { "" }
            )
        })
        .collect();
    format!("{:?} {ops:?}", spec.op())
}

/// `node`'s bodies' points, a family's members' in order; none for an
/// empty or red one.
fn points(session: &DocSession, node: RecipeNodeId) -> Vec<[f64; 3]> {
    use pncad::document::Stand;
    let of = |value: &pncad::document::NodeValue<f64>| -> Vec<[f64; 3]> {
        match value.payload.one_body().flatten() {
            Some(body) => crate::fixture::in_space(body)
                .points()
                .map(|(_, p)| p.to_array())
                .collect(),
            None => Vec::new(),
        }
    };
    match session.evaluation().and_then(|run| run.stand(node).ok()) {
        Some(Stand::Value(value)) => of(value),
        Some(Stand::Family(family)) => family
            .members
            .members
            .iter()
            .flat_map(|(_, v)| of(v))
            .collect(),
        _ => Vec::new(),
    }
}

fn close(p: &[f64; 3], q: &[f64; 3]) -> bool {
    p.iter().zip(q).all(|(a, b)| (a - b).abs() < 1e-12)
}

fn same_points(a: &[[f64; 3]], b: &[[f64; 3]]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| close(p, q))
}

/// What changed between two documents: placements inserted (by the body
/// each copies) and placements whose target changed.
fn wrote(
    before: &Doc<ProfileProgram>,
    after: &Doc<ProfileProgram>,
) -> (BTreeSet<RecipeNodeId>, Vec<RecipeNodeId>) {
    let held: BTreeSet<_> = before.placements().into_iter().collect();
    let moved = held
        .iter()
        .copied()
        .filter(|&p| {
            after.node(p).is_some_and(|n| {
                n.placement_target() != before.node(p).expect("held").placement_target()
            })
        })
        .collect();
    let placed = after
        .placements()
        .into_iter()
        .filter(|p| !held.contains(p))
        .filter_map(|p| {
            let read = after.copied_read(p)?;
            after
                .defined_by(after.through_sources(read).read)
                .map(|(n, _)| n)
        })
        .collect();
    (moved, placed)
}

/// The names a commit's words hold, split at "place" and before "into".
fn named(words: &str) -> (Vec<String>, Vec<String>) {
    let acts = words
        .trim_start_matches("Each member: ")
        .split(" into ")
        .next()
        .unwrap_or_default()
        .to_lowercase();
    let tokens = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|t| t.starts_with('n') && t.ends_with('n') && t.len() > 2)
            .map(str::to_uppercase)
            .collect()
    };
    match acts.split_once("place ") {
        Some((moves, places)) => (tokens(moves), tokens(places)),
        None => (tokens(&acts), Vec::new()),
    }
}

/// Whether the product, where there is one, is in the world.
fn product_in_world(doc: &Doc<ProfileProgram>) -> bool {
    doc.product()
        .and_then(|p| doc.operation_of(p))
        .is_none_or(|n| doc.node_space(n) == Some(VarId::WORLD) && doc.space_fault(n).is_none())
}

/// `spec`'s operands forced into the space of any one of them by raw
/// edits, then the combine: whether it lands with nothing that was
/// healthy red.
fn would_work(
    session: &DocSession,
    spec: &BooleanSpec,
    was: &BTreeMap<RecipeNodeId, String>,
) -> bool {
    (0..spec.operands().len()).any(|home| would_work_in(session, spec, was, home))
}

fn would_work_in(
    session: &DocSession,
    spec: &BooleanSpec,
    was: &BTreeMap<RecipeNodeId, String>,
    home: usize,
) -> bool {
    let tol = session.tol();
    let mut doc = session.committed_doc().clone();
    let ops = spec.operands();
    let Some(home) = doc.operand_space(&ops[home].read) else {
        return false;
    };
    for op in &ops {
        if op.is_indexed() || doc.operand_space(&op.read) == Some(home) {
            continue;
        }
        let Some(node) = viewer::world::read_output(&doc, &op.read).map(|(n, _)| n) else {
            return false;
        };
        if !doc.node(node).is_some_and(Node::makes_a_copy) {
            continue;
        }
        match doc.apply(
            &DocEdit::SetParam {
                node,
                slot: SlotId::Operand(OperandSlot::Space),
                value: SlotValue::from(Operand::Var(home)),
                fresh: Vec::new(),
            },
            tol,
        ) {
            Ok(next) => doc = next.doc,
            Err(_) => return false,
        }
    }
    let mut forced = common::inline_without_door(doc, tol);
    forced.pump();
    let Ok(op) = forced.combine_offer(spec).op else {
        return false;
    };
    let out = forced.perform(op);
    if out.refusal.is_some() {
        return false;
    }
    forced.pump();
    let now = healthy(&forced);
    // A reader the move strands is owed, red before it or not.
    let strands = |doc: &Doc<ProfileProgram>| -> BTreeSet<RecipeNodeId> {
        doc.ids()
            .into_iter()
            .filter(|&n| doc.space_fault(n).is_some())
            .collect()
    };
    strands(forced.committed_doc()).is_subset(&strands(session.committed_doc()))
        && was.iter().all(|(n, r)| now.get(n) == Some(r))
        && product_in_world(forced.committed_doc())
        && out.made.is_some_and(|made| now.contains_key(&made))
}

/// The spaces of `spec`'s operands, each once, in order.
fn homes_of(doc: &Doc<ProfileProgram>, spec: &BooleanSpec) -> Vec<VarId> {
    let mut homes = Vec::new();
    for space in spec
        .operands()
        .iter()
        .filter_map(|o| doc.operand_space(&o.read))
    {
        if !homes.contains(&space) {
            homes.push(space);
        }
    }
    homes
}

fn check(
    session: &mut DocSession,
    names: &BTreeMap<RecipeNodeId, String>,
    spec: &BooleanSpec,
    tally: &mut BTreeMap<String, usize>,
    faults: &mut Vec<String>,
    log: &[String],
) {
    let mut count = |what: &str| *tally.entry(what.to_owned()).or_default() += 1;
    let was = healthy(session);
    let before = session.committed_doc().clone();
    let offer = session.combine_offer(spec);
    let (words, op) = match offer.op {
        Ok(op) => {
            if offer.commit.is_none() {
                count("same space");
            } else {
                count("named");
            }
            (offer.commit.unwrap_or_default(), op)
        }
        Err(refusal) => {
            let kind = format!("{refusal:?}");
            let kind = kind.split([' ', '(']).next().unwrap_or_default().to_owned();
            if let Refusal::WrongNodeKind {
                each: Some(each), ..
            } = &*refusal
            {
                count("each member");
                (
                    each.label.clone(),
                    SessionOp::EachMember(each.creation.clone()),
                )
            } else {
                count(&format!("no button {kind}"));
                // A raw edit reads no free move, so it says nothing of one.
                if !matches!(&*refusal, Refusal::DrawnElsewhere { .. })
                    && would_work(session, spec, &was)
                {
                    count(&format!("no button {kind}, yet it works"));
                    faults.push(format!(
                        "WITHHELD {}: {refusal}\n   {log:#?}",
                        spelled(spec, &before, names)
                    ));
                }
                if let Refusal::Edit(_) = &*refusal {
                    faults.push(format!("EDIT {}: {refusal}", spelled(spec, &before, names)));
                }
                return;
            }
        }
    };
    let homes = homes_of(&before, spec);
    let into = match &op {
        SessionOp::AddBoolean { relates, .. }
        | SessionOp::EachMember(viewer::session::EachMember::Subtract { relates, .. }) => {
            relates.first().map(viewer::session::Relation::into_space)
        }
        _ => None,
    };
    if let Some(into) = into {
        let at = homes.iter().position(|&h| h == into);
        count(&format!("  into the space of number {at:?}"));
        let home = if into == VarId::WORLD {
            "the world".to_owned()
        } else {
            before
                .defined_by(into)
                .and_then(|(n, _)| names.get(&n).cloned())
                .unwrap_or_default()
        };
        if !words.contains(&home) || home.is_empty() {
            faults.push(format!("HOME {home} not in {words:?}"));
        }
        // An earlier space was passed over because nothing lands there:
        // put first, it is passed over again.
        if let (Some(at), BooleanSpec::Union(reads)) = (at, spec) {
            for &passed in &homes[..at] {
                let mut reads = reads.clone();
                reads.sort_by_key(|r| before.operand_space(&r.read) != Some(passed));
                if let Ok(SessionOp::AddBoolean { relates, .. }) =
                    session.combine_offer(&BooleanSpec::Union(reads)).op
                    && relates.iter().any(|r| r.into_space() == passed)
                {
                    faults.push(format!("ORDER {words:?} passed over a space that lands"));
                }
            }
        }
    }
    let related: Vec<RecipeNodeId> = spec
        .operands()
        .iter()
        .filter_map(|o| viewer::world::read_output(&before, &o.read).map(|(n, _)| n))
        .collect();
    let drawn: BTreeMap<_, _> = related.iter().map(|&n| (n, points(session, n))).collect();
    let out = session.perform(op);
    if let Some(refusal) = out.refusal {
        if words.is_empty() {
            let kind = format!("{refusal:?}");
            let kind = kind.split([' ', '(']).next().unwrap_or_default().to_owned();
            count(&format!("same space, refused {kind}"));
        } else {
            faults.push(format!("REFUSED {words}: {refusal}\n   {log:#?}"));
        }
        return;
    }
    session.pump();
    if !product_in_world(session.committed_doc()) {
        faults.push(format!(
            "PRODUCT out of the world under {words:?}\n   {log:#?}"
        ));
    }
    let (moved, placed) = wrote(&before, session.committed_doc());
    // "This relates them as they are drawn now": what is moved, and the
    // copy placed of what is placed, stand where the operand stood.
    let now_drawn = |n| points(session, n);
    for (&node, was) in &drawn {
        let copy = session.committed_doc().placements().into_iter().find(|p| {
            !before.placements().contains(p)
                && session.committed_doc().copied_read(*p).is_some_and(|read| {
                    let doc = session.committed_doc();
                    doc.defined_by(doc.through_sources(read).read)
                        .map(|(n, _)| n)
                        == Some(node)
                })
        });
        if !same_points(was, &now_drawn(node))
            || (copy.is_some_and(|copy| {
                let copy = now_drawn(copy);
                !copy.iter().all(|p| was.iter().any(|q| close(p, q)))
            }))
        {
            faults.push(format!("DRIFT {} under {words:?}", names[&node]));
        }
    }
    let (say_moved, say_placed) = named(&words);
    let sorted = |mut v: Vec<String>| {
        v.sort();
        v
    };
    let did_moved = sorted(moved.iter().map(|n| names[n].clone()).collect());
    let did_placed = sorted(
        placed
            .iter()
            .map(|n| names.get(n).cloned().unwrap_or_else(|| format!("{n:?}")))
            .collect(),
    );
    if did_moved != sorted(say_moved) || did_placed != sorted(say_placed) {
        faults.push(format!(
            "WROTE moved {did_moved:?} placed {did_placed:?} under {words:?}\n   {log:#?}"
        ));
    }
    let now = healthy(session);
    for (n, r) in &was {
        match now.get(n) {
            None if session.committed_doc().node(*n).is_none() => {
                count("node deleted by the press");
            }
            // A reader of a result whose own geometry failed.
            None if !out.made.is_some_and(|m| now.contains_key(&m)) => {
                count("a reader of a red result went red");
            }
            None => faults.push(format!("RED {} under {words:?}\n   {log:#?}", names[n])),
            Some(now) if now != r => {
                faults.push(format!("VERDICT {} {r} -> {now} under {words:?}", names[n]));
            }
            _ => {}
        }
    }
    // What goes along unnamed: a node that is no operand and changes
    // space.
    let after = session.committed_doc();
    let operands: BTreeSet<_> = spec
        .operands()
        .iter()
        .filter_map(|o| viewer::world::read_output(&before, &o.read).map(|(n, _)| n))
        .collect();
    let along: Vec<_> = before
        .ids()
        .into_iter()
        .filter(|n| {
            !moved.contains(n)
                && !operands.contains(n)
                && after.node(*n).is_some()
                && before.node_space(*n) != after.node_space(*n)
        })
        .map(|n| names[&n].clone())
        .collect();
    if !along.is_empty() {
        faults.push(format!("ALONG {along:?} under {words:?}"));
        count("a body goes along unnamed");
    }
    if !words.is_empty() && !out.made.is_some_and(|m| now.contains_key(&m)) {
        count("named, and its own result is red");
        if tally["named, and its own result is red"] < 4 {
            let made = out.made.expect("made");
            let row = session.node_row(made).map(|r| format!("{:?}", r.status));
            faults.push(format!("RESULT {words}: {row:?}\n   {log:#?}"));
        }
    }
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none());
    session.pump();
    if !session.committed_doc().bit_eq(&before) {
        faults.push(format!("UNDO {words}"));
    }
}

/// **Every combine offered over generated documents writes the
/// placements it names, no more and no fewer, leaves nothing healthy
/// red, and one undo restores the document; and no combine is withheld
/// that would land clean.**
#[test]
fn the_button_and_the_press_agree_over_generated_documents() {
    let seeds: u64 = std::env::var("REVIEW_SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(6);
    let from: u64 = std::env::var("REVIEW_FROM")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|info| {
        if !std::thread::current().name().unwrap_or("").is_empty()
            && std::env::var("REVIEW_LOUD").is_ok()
        {
            eprintln!("{info}");
        }
    }));
    let (mut tally, mut faults) = (BTreeMap::new(), Vec::new());
    for seed in from..from + seeds {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ (seed + 1).wrapping_mul(0x2545_F491_4F6C_DD1D));
        let mut log = Vec::new();
        let mut session = common::inline_without_door(
            Doc::empty_derived(&format!("review-named-press-{seed}"), tol),
            tol,
        );
        for s in [[0.04, 0.02, 0.01], [0.02, 0.011, 0.006]] {
            common::xy_box_in(&mut session, s);
        }
        session.pump();
        for _ in 0..9 {
            grow(&mut session, &mut rng, &mut log);
        }
        // Half the documents hold bodies in the product.
        if seed % 2 == 1 {
            for _ in 0..3 {
                let all = bodies(&session);
                if all.is_empty() {
                    break;
                }
                let node = all[rng.below(all.len())];
                attempt(
                    &mut session,
                    SessionOp::AddToProduct { node, body: None },
                    &mut log,
                    String::new(),
                );
            }
        }
        let (mut session, names) = labelled(&session);
        let all = bodies(&session);
        // One in four draws a body away from where the model has it.
        if seed % 4 == 1 && !all.is_empty() {
            let node = all[rng.below(all.len())];
            for op in [
                SessionOp::BeginFreeMove { node },
                SessionOp::PreviewFreeMove {
                    node,
                    frame: common::drawn::translated([0.05, 0.0, 0.0]).into(),
                },
                SessionOp::CommitFreeMove { node },
            ] {
                let _ = session.perform(op);
            }
        }
        let log = describe(&session, &names);
        for _ in 0..if all.is_empty() { 0 } else { 24 } {
            let n = 2 + rng.below(2);
            let reads: Vec<_> = (0..n)
                .map(|_| {
                    let b = all[rng.below(all.len())];
                    let doc = session.committed_doc();
                    if !doc.node_reach(b).chain().unwrap_or_default().is_empty()
                        && rng.below(3) == 0
                    {
                        pncad::document::BodyRead::indexed(
                            b,
                            vec![pncad::document::Formula::count(1)],
                        )
                    } else {
                        b.into()
                    }
                })
                .collect();
            let spec = match rng.below(3) {
                0 => BooleanSpec::Union(reads),
                1 => BooleanSpec::Intersect(reads),
                _ => BooleanSpec::Subtract {
                    from: reads[0].clone(),
                    tool: reads[1..].to_vec(),
                },
            };
            check(&mut session, &names, &spec, &mut tally, &mut faults, &log);
        }
    }
    let _ = std::panic::take_hook();
    eprintln!("{tally:#?}");
    for fault in &faults {
        eprintln!("{fault}\n");
    }
    let hard: Vec<_> = faults
        .iter()
        .filter(|f| !["RESULT", "ALONG"].iter().any(|k| f.starts_with(k)))
        .collect();
    assert!(hard.is_empty(), "{} faults", hard.len());
}

/// The plate and a pin from two free profiles, a row of four pins, all
/// named as the app names them.
fn plate_and_row(tag: &str) -> (DocSession, [RecipeNodeId; 3]) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
    let plate = common::xy_box_in(&mut session, [0.16, 0.04, 0.01]);
    let pin = common::xy_box_in(&mut session, [0.01, 0.01, 0.03]);
    let row = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: pin.into(),
            count: 4,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(TargetAxis::X),
                spacing: common::len(0.02),
            },
        },
    );
    let session = call(
        &session,
        &[(plate, "Extrude 1"), (pin, "Extrude 2"), (row, "Pattern 1")],
    );
    (session, [plate, pin, row])
}

fn call(session: &DocSession, labels: &[(RecipeNodeId, &str)]) -> DocSession {
    let tol = session.tol();
    let mut doc = session.committed_doc().clone();
    for (node, label) in labels {
        doc = doc
            .apply(
                &DocEdit::SetLabel {
                    node: *node,
                    label: Some(pncad::document::Label::new(*label).expect("a label")),
                },
                tol,
            )
            .expect("labelled")
            .doc;
    }
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}

fn subtract(from: RecipeNodeId, tool: RecipeNodeId) -> BooleanSpec {
    BooleanSpec::Subtract {
        from: from.into(),
        tool: vec![tool.into()],
    }
}

/// The plate, its row of pins in the product.
fn row_in_the_product(tag: &str) -> (DocSession, [RecipeNodeId; 3]) {
    let (mut session, nodes) = plate_and_row(tag);
    let out = session.perform(SessionOp::AddToProduct {
        node: nodes[2],
        body: None,
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    (session, nodes)
}

/// `body` copied twice in its own space, the second copy resting on the
/// first, which its own mate then holds there.
fn held_copy(session: &mut DocSession, body: RecipeNodeId) -> [RecipeNodeId; 2] {
    held_copy_as(session, body, "held")
}

/// [`held_copy`], the body's source named `name`.
fn held_copy_as(
    session: &mut DocSession,
    body: RecipeNodeId,
    name: &'static str,
) -> [RecipeNodeId; 2] {
    use pncad::prelude::{CapEnd, EntityKind, StableName};
    let place = |session: &mut DocSession| {
        let op = common::place_named(session.committed_doc(), body, name);
        let out = session.perform(op);
        session.pump();
        out.made.expect("a copy")
    };
    let copies = [place(session), place(session)];
    let cap = |end| StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            session.committed_doc(),
            body,
            end,
            geom_core::Tol::witness(),
        )],
    };
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copies[1],
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(body), vec![cap(CapEnd::Start)]),
                Operand::select(Operand::Node(copies[0]), vec![cap(CapEnd::End)]),
            )),
            values: Vec::new(),
        },
    );
    copies
}

/// **A row the document makes, cut from a plate it does not**: the
/// product holds the row in the world, so the commit brings the plate
/// there, by name, and the product is the cut plate.
#[test]
fn a_row_in_the_product_is_cut_from_a_plate_brought_to_it() {
    let (mut session, [plate, _, row]) = row_in_the_product("review-product-row");
    let before = session.committed_doc().clone();
    let offer = session.combine_offer(&subtract(plate, row));
    assert_eq!(
        offer.commit.as_deref(),
        Some("Place Extrude 1 into the world and subtract")
    );
    let out = session.perform(offer.op.expect("it lands in the world"));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let doc = session.committed_doc();
    let made = out.made.expect("the cut");
    assert_eq!(doc.node_space(made), Some(VarId::WORLD));
    assert_eq!(
        doc.product().and_then(|var| doc.operation_of(var)),
        Some(made)
    );
    session.perform(SessionOp::Undo);
    assert!(session.committed_doc().bit_eq(&before), "one undo");
}

/// **Where no operand's space will do, what is in the way is said in
/// the document's own words**: the row is held in the world by the
/// product, and the plate's copy out of it by its own mate.
#[test]
fn a_row_in_the_product_and_a_held_copy_say_what_is_in_the_way() {
    let (mut session, [plate, _, row]) = row_in_the_product("review-product-held");
    let [c1, c2] = held_copy(&mut session, plate);
    let session = call(&session, &[(c1, "Place 1"), (c2, "Place 2")]);
    let offer = session.combine_offer(&subtract(c2, row));
    assert_eq!(
        offer.op.expect_err("held both ways").to_string(),
        "Pattern 1 is in the product, which holds only bodies in the world"
    );
    assert_eq!(
        offer.commit.as_deref(),
        Some("Move Pattern 1 into the space of Extrude 1 and subtract"),
        "the row keeps the room of the first space's press"
    );
}

/// **A `⊔` that would read the result across spaces is named**, not the
/// edit door's refusal of it.
#[test]
fn a_body_gathered_with_another_says_what_reads_it() {
    let (mut session, [plate, pin, _]) = plate_and_row("review-gathered");
    let op = common::place_named(session.committed_doc(), pin, "pin");
    let copy = common::placed_by(&mut session, op);
    let [c1, c2] = held_copy(&mut session, plate);
    let (doc, both) = common::inserted(
        session.committed_doc(),
        Node::Assemble {
            members: pncad::document::Bodies::spelled(vec![pin.into(), copy.into()]),
        },
        session.tol(),
    );
    let mut session = common::inline_without_door(doc, session.tol());
    session.pump();
    let session = call(
        &session,
        &[(c1, "Place 1"), (c2, "Place 2"), (both, "Assemble 1")],
    );
    assert_eq!(
        session
            .combine_offer(&subtract(c2, pin))
            .op
            .expect_err("held both ways")
            .to_string(),
        "Assemble 1 reads Extrude 2 in the space it stands in, and would read this combine in its \
         place, in the space of Extrude 1"
    );
}

/// **An offer follows what it reads off the display**: a free move that
/// draws no operand apart from another leaves it as it stands, and one
/// that does is answered afresh.
#[test]
fn an_offer_is_kept_through_a_free_move_it_does_not_read() {
    let (mut session, [plate, _, row]) = row_in_the_product("review-kept");
    let [_, held] = held_copy(&mut session, plate);
    let other = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
    session.pump();
    let spec = subtract(held, row);
    let refused = |session: &DocSession| session.combine_offer(&spec).op.expect_err("held");
    let was = refused(&session);
    let shift = |session: &mut DocSession, node| {
        for op in [
            SessionOp::BeginFreeMove { node },
            SessionOp::PreviewFreeMove {
                node,
                frame: common::drawn::translated([0.05, 0.0, 0.0]).into(),
            },
            SessionOp::CommitFreeMove { node },
        ] {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
    };
    shift(&mut session, other);
    assert!(
        std::sync::Arc::ptr_eq(&was, &refused(&session)),
        "staged again for a move of neither operand"
    );
    shift(&mut session, held);
    assert!(
        !std::sync::Arc::ptr_eq(&was, &refused(&session)),
        "the operands are drawn apart now"
    );
}

/// **An offer of each member that a mate holds back says so**: the row
/// is the body kept, and the tool a copy its own mate holds.
#[test]
fn a_family_kept_and_a_held_tool_says_what_is_in_the_way() {
    let (mut session, [plate, _, row]) = row_in_the_product("review-each-held");
    let [c1, c2] = held_copy(&mut session, plate);
    let session = call(&session, &[(c1, "Place 1"), (c2, "Place 2")]);
    let refusal = session
        .combine_offer(&subtract(row, c2))
        .op
        .expect_err("held");
    assert!(
        refusal
            .to_string()
            .starts_with("Place 2 has 1 constraint of its own"),
        "it names what is in the way: {refusal}"
    );
}

fn readout(session: &DocSession, node: RecipeNodeId) -> String {
    let row = session.node_row(node).expect("a row");
    match &row.readout {
        Some(viewer::nodes::Readout::Empty(why)) => why.to_string(),
        other => format!("{:?} {other:?}", row.status),
    }
}

/// **An intersect with an operand that is itself empty** says that, as a
/// subtract does; and **each member's cut** that comes out empty says
/// so.
#[test]
fn every_way_a_combine_is_empty_says_why() {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("review-empty", tol), tol);
    let body = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    let op = |spec| SessionOp::AddBoolean {
        spec,
        relates: Vec::new(),
    };
    let gone = common::session_insert(&mut session, op(subtract(body, body)));
    let shared = common::session_insert(
        &mut session,
        op(BooleanSpec::Intersect(vec![body.into(), gone.into()])),
    );
    let copy_op = common::place_named(session.committed_doc(), gone, "gone");
    let copy = common::session_insert(&mut session, copy_op);
    let of_copy = common::session_insert(&mut session, op(subtract(copy, body)));
    let row = |session: &mut DocSession, input: RecipeNodeId| {
        common::session_insert(
            session,
            SessionOp::AddPattern {
                input: input.into(),
                count: 2,
                rule: PatternRuleSpec::Linear {
                    direction: viewer::PatternDirection::Axis(TargetAxis::X),
                    spacing: common::len(0.05),
                },
            },
        )
    };
    let empties = row(&mut session, gone);
    let of_member = common::session_insert(
        &mut session,
        op(BooleanSpec::Subtract {
            from: pncad::document::BodyRead::indexed(
                empties,
                vec![pncad::document::Formula::count(1)],
            ),
            tool: vec![body.into()],
        }),
    );
    let bodies = row(&mut session, body);
    let every = session.perform(op(subtract(bodies, bodies)));
    let Some(Refusal::WrongNodeKind {
        each: Some(each), ..
    }) = every.refusal
    else {
        panic!("each member is offered: {:?}", every.refusal)
    };
    let each = common::session_insert(&mut session, SessionOp::EachMember(each.creation.clone()));
    session.pump();
    let said = [
        ("intersect with an empty operand", shared),
        ("subtract from a copy of an empty body", of_copy),
        ("subtract from a member of a row of empty bodies", of_member),
        ("each member cut away whole", each),
        ("a row of empty bodies", empties),
        ("a copy of an empty body", copy),
    ]
    .map(|(what, node)| (what, readout(&session, node)));
    let nothing = "empty: the body it is made from is empty";
    assert_eq!(
        said.map(|(_, why)| why),
        [
            "empty: one of its operands is empty",
            "empty: the body it cuts is empty",
            "empty: the body it cuts is empty",
            "empty: the tools remove all of it",
            nothing,
            nothing,
        ]
    );
}

/// **Where several copies would move, the one a reader holds back is
/// the one named**, not the first: dropping `stage_creation`'s search
/// for it leaves the PR's own rows green.
#[test]
fn of_several_moves_the_one_in_the_way_is_named() {
    let (mut session, [plate, pin, _]) = plate_and_row("review-several");
    let mut place = |of| {
        let op = common::place_named(session.committed_doc(), of, "copy");
        common::placed_by(&mut session, op)
    };
    let (free, read) = (place(pin), place(pin));
    // Held in the plate's space, so no other will do. (A cut of it, whose
    // space is the first asked: a union's is that of the copy made first.)
    let [_, plate] = held_copy(&mut session, plate);
    // The union moves its copy into the pin's space, and reads it there.
    let union = common::named(&session, BooleanSpec::Union(vec![pin.into(), read.into()]));
    let reader = common::session_insert(&mut session, union);
    let session = call(
        &session,
        &[(free, "Place 1"), (read, "Place 2"), (reader, "Union 1")],
    );
    let refusal = session
        .combine_offer(&BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![free.into(), read.into()],
        })
        .op
        .expect_err("the union holds Place 2 where it is");
    let Refusal::SpaceStillRead { placement, .. } = refusal.as_ref() else {
        panic!("{refusal}")
    };
    assert_eq!(*placement, Some(read), "{refusal}");
}

/// A plate two copies of a pin are combined with, the second read by a
/// union with the pin through a shell of it. The plate is a copy its own
/// mate holds, so no other space will do.
fn read_through_a_shell(tag: &str, reads: bool) -> (DocSession, [RecipeNodeId; 3]) {
    let (mut session, [plate, pin, _]) = plate_and_row(tag);
    let [_, plate] = held_copy(&mut session, plate);
    let mut place = |of| {
        let op = common::place_named(session.committed_doc(), of, "copy");
        common::placed_by(&mut session, op)
    };
    let (free, read) = (place(pin), place(pin));
    let own = session.committed_doc().node_space(pin).expect("a space");
    let (doc, shell) = common::inserted(
        session.committed_doc(),
        Node::shell(Operand::Node(read), common::len(0.001), Vec::new()),
        session.tol(),
    );
    let doc = [free, read]
        .into_iter()
        .filter(|&copy| doc.node_space(copy) != Some(own))
        .fold(doc.clone(), |doc, copy| {
            doc.apply(
                &DocEdit::SetParam {
                    node: copy,
                    slot: SlotId::Operand(OperandSlot::Space),
                    value: SlotValue::from(Operand::Var(own)),
                    fresh: Vec::new(),
                },
                session.tol(),
            )
            .expect("moved")
            .doc
        });
    let mut session = common::inline_without_door(doc, session.tol());
    session.pump();
    if reads {
        common::session_insert(
            &mut session,
            SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![pin.into(), shell.into()]),
                relates: Vec::new(),
            },
        );
    }
    let session = call(
        &session,
        &[(free, "Place 1"), (read, "Place 2"), (shell, "Shell 1")],
    );
    (session, [plate, free, read])
}

/// **Where several copies would move and the reader reads the second
/// through a body built on it**, the second is still the one in the way.
#[test]
fn of_several_moves_the_one_read_through_a_shell_is_named() {
    let (free_of_readers, ops) = read_through_a_shell("review-shell-free", false);
    let spec = |[plate, free, read]: [RecipeNodeId; 3]| {
        BooleanSpec::Union(vec![plate.into(), free.into(), read.into()])
    };
    assert!(
        free_of_readers.combine_offer(&spec(ops)).op.is_ok(),
        "the premise: with no reader both copies move"
    );
    let (session, ops) = read_through_a_shell("review-shell-read", true);
    let refusal = session
        .combine_offer(&spec(ops))
        .op
        .expect_err("a union reads the shell of Place 2");
    let Refusal::SpaceStillRead { placement, .. } = refusal.as_ref() else {
        panic!("{refusal}")
    };
    assert_eq!(*placement, Some(ops[2]), "{refusal}");
}

/// **What is said to be in the product is in it**: the product reads a
/// shell of the copy, and the copy itself is not in it.
#[test]
fn what_is_said_to_be_in_the_product_is_in_it() {
    let (mut session, [plate, pin, _]) = plate_and_row("review-shell-product");
    let [_, plate] = held_copy(&mut session, plate);
    let op = common::place_named(session.committed_doc(), pin, "copy");
    let copy = common::placed_by(&mut session, op);
    let add = |session: &mut DocSession, node| {
        let out = session.perform(SessionOp::AddToProduct { node, body: None });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
    };
    let world = session
        .committed_doc()
        .apply(
            &DocEdit::SetParam {
                node: copy,
                slot: SlotId::Operand(OperandSlot::Space),
                value: SlotValue::from(Operand::Var(VarId::WORLD)),
                fresh: Vec::new(),
            },
            session.tol(),
        )
        .expect("into the world")
        .doc;
    let (doc, shell) = common::inserted(
        &world,
        Node::shell(Operand::Node(copy), common::len(0.001), Vec::new()),
        session.tol(),
    );
    let mut session = common::inline_without_door(doc, session.tol());
    session.pump();
    add(&mut session, shell);
    let session = call(
        &session,
        &[(plate, "Place 4"), (copy, "Place 1"), (shell, "Shell 1")],
    );
    let doc = session.committed_doc();
    let product = doc.product().and_then(|var| doc.operation_of(var));
    let refusal = session
        .combine_offer(&subtract(plate, copy))
        .op
        .expect_err("held both ways");
    let said = refusal.to_string();
    assert_eq!(product, Some(shell), "the premise: {said}");
    assert!(
        said.contains("Shell 1"),
        "it names what the product holds: {said}"
    );
}

/// **"Each member" brings the family whole to a tool that cannot
/// move**: relating the one member read instead leaves the offer out,
/// and the PR's own rows green.
#[test]
fn each_member_moves_the_family_to_a_held_tool() {
    let (mut session, [plate, _, row]) = plate_and_row("review-each-moves");
    let [_, held] = held_copy(&mut session, plate);
    let home = session.committed_doc().node_space(held);
    let refusal = session
        .combine_offer(&subtract(row, held))
        .op
        .expect_err("a family at the body kept");
    let Refusal::WrongNodeKind {
        each: Some(each), ..
    } = refusal.as_ref()
    else {
        panic!("each member is offered: {refusal}")
    };
    assert_eq!(
        each.label,
        "Each member: Move Pattern 1 into the space of Extrude 1 and subtract"
    );
    common::session_insert(&mut session, SessionOp::EachMember(each.creation.clone()));
    assert_eq!(session.committed_doc().node_space(row), home);
}

/// **The boolean tool waiting behind the placement editor is not let go
/// of without a word**: another door opened over the editor either keeps
/// it waiting or says its picks went.
#[test]
fn a_boolean_tool_waiting_is_not_lost_without_a_word() {
    use viewer::placement::PlacementEditor;
    use viewer::tools::{ToolKind, Tools};
    let (mut session, [plate, pin, _]) = plate_and_row("review-waiting");
    let mut place = |of| {
        let op = common::place_named(session.committed_doc(), of, "copy");
        common::placed_by(&mut session, op)
    };
    let (one, two) = (place(pin), place(pin));
    let doc = session.committed_doc();
    let edit =
        |tools: &mut Tools, node| tools.open_placement_or_news(PlacementEditor::edit(doc, node));
    type Door<'a> = (&'a str, &'a dyn Fn(&mut Tools));
    let doors: [Door; 3] = [
        ("the same placement again", &|tools| {
            let _ = edit(tools, one);
        }),
        ("another placement", &|tools| {
            let _ = edit(tools, two);
        }),
        ("another tool", &|tools| tools.open(ToolKind::Shell)),
    ];
    let mut lost = Vec::new();
    for (door, open) in doors {
        let mut tools = Tools::new();
        tools.open(ToolKind::Boolean);
        for pick in [plate, one] {
            tools.boolean_mut().expect("open").pick(doc, pick);
        }
        let _ = tools.edit_in_the_way(|tools| edit(tools, one));
        open(&mut tools);
        let said = tools.has_dropped();
        tools.close();
        if tools.boolean().is_none() && !said {
            lost.push(door);
        }
    }
    assert!(lost.is_empty(), "picks lost without a word: {lost:?}");
}

/// The cost of one offer over every corpus document and over a wide
/// one, in the profile this is built in.
#[test]
#[ignore = "a measurement"]
fn what_an_offer_costs() {
    let tol = Tol::witness();
    let time = |name: &str, session: &DocSession, spec: &BooleanSpec| {
        let at = std::time::Instant::now();
        let offer = session.combine_offer(spec);
        let first = at.elapsed();
        let at = std::time::Instant::now();
        for _ in 0..100 {
            let _ = session.combine_offer(spec);
        }
        println!(
            "{name}: {} nodes, first {first:?}, held {:?}, {:?}",
            session.committed_doc().ids().len(),
            at.elapsed() / 100,
            offer.commit
        );
    };
    for doc in crate::corpus::documents() {
        let mut session = common::inline_without_door(doc.doc.clone(), tol);
        let loose = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
        session.pump();
        let doc_nodes = session.committed_doc().clone();
        let Some(first) = bodies(&session)
            .into_iter()
            .rev()
            .find(|&b| b != loose && doc_nodes.node_space(b).is_some())
        else {
            continue;
        };
        time(
            &format!("{:?}", doc.name),
            &session,
            &BooleanSpec::Subtract {
                from: first.into(),
                tool: vec![loose.into()],
            },
        );
        // Every operand held where it is: each one's space is staged,
        // and none lands.
        for names in [&["a1", "a2"][..], &["b1", "b2", "b3", "b4"]] {
            let held = names.len();
            let copies: Vec<_> = names
                .iter()
                .map(|name| {
                    let b = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
                    held_copy_as(&mut session, b, name)[1].into()
                })
                .collect();
            let spec = BooleanSpec::Union(copies);
            assert!(session.combine_offer(&spec).op.is_err());
            session.pump();
            let fresh = common::inline_without_door(session.committed_doc().clone(), tol);
            time(&format!("{:?}, {held} held", doc.name), &fresh, &spec);
        }
    }
    for wide in [50, 200, 400] {
        let mut session = common::inline_without_door(Doc::empty_derived("wide", tol), tol);
        let mut boxes = Vec::new();
        for _ in 0..wide {
            let b = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
            let op = common::place_named(session.committed_doc(), b, "x");
            boxes.push(common::session_insert(&mut session, op));
        }
        for picks in [2, 12] {
            time(
                &format!("wide, {picks} picks"),
                &session,
                &BooleanSpec::Union(boxes[..picks].iter().map(|&b| b.into()).collect()),
            );
        }
    }
}
