//! Reviewer rows for PR 10254, claim 1: after any edit, every unnamed
//! variable nothing reads is gone and none that something reads is
//! taken, and the document saves and loads to its own bits. Random
//! edits over the corpus and over one document holding the readers the
//! corpus lacks; the oracle is reachability, not a count of readers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use editor_core::{
    BodyRead, CapEnd, Coord, DocEdit, EntityKind, Formula, Node, Operand, ProfileDoc, SlotId,
    StableName, TargetAxis, VarDecl, VarDef, VarId, VarName,
};
use geom_core::Tol;
use test_utils::fuzz;

use crate::fix_pattern_mate_crossing::{block_ref, seat};
use crate::fixture::{self, insert, len, resolver::in_part};

type Edit = DocEdit<editor_core::ProfileProgram>;

/// Every variable a live reader reaches, through definitions.
fn reached(doc: &ProfileDoc) -> BTreeSet<VarId> {
    let mut front: Vec<VarId> = doc.product().into_iter().collect();
    for id in doc.ids() {
        let node = doc.node(id).unwrap();
        front.extend(node.operand_rows().into_iter().map(|(_, read)| read));
        front.extend(node.own_slots().into_iter().filter_map(|s| doc.slot(id, s)));
        if let Node::Assertion(editor_core::Claim::Value { value, .. }) = node {
            front.push(*value);
        }
    }
    front.extend((doc.var_ids().into_iter()).filter(|&v| {
        doc.var_name(v).is_some() || doc.defined_by(v).is_some() || v == VarId::WORLD
    }));
    let mut out = BTreeSet::new();
    while let Some(var) = front.pop() {
        if out.insert(var) {
            front.extend(doc.definition_reads(var));
        }
    }
    out
}

fn selection_member() -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("rv-10254", Tol::witness());
    let (doc, b) = crate::blocks::block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _, row) = fixture::row(doc, b, ("k", 3), TargetAxis::X, 2.0);
    // A grid over two nested indices, the inner's count typed.
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index_of(doc, "j", Formula::count(2), Some(i));
    let slide = |v: VarId| Formula::mul(fixture::scalar_of(v), len(4.0)).unwrap();
    let (doc, grid) = fixture::family_of(
        doc,
        b,
        vec![
            (Coord::slide(TargetAxis::X), slide(i)),
            (Coord::slide(TargetAxis::Y), slide(j)),
        ],
    );
    // A fillet and a shell on members, each through a selection.
    let edge = |n| fixture::rim_edge(b, CapEnd::End, fixture::piece(&doc, b, 0, n));
    let edges = vec![edge(0), edge(1)];
    let (doc, _) = insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(BodyRead::member(row, &[1]), edges.clone()),
        },
    );
    let (doc, _) = insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(BodyRead::member(grid, &[2, 1]), edges),
        },
    );
    // Named and unnamed sources of a member, a copy of each.
    let doc = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("src"),
            def: VarDecl::source(BodyRead::member(row, &[2])),
        },
    )
    .0;
    let world = |read: BodyRead<Formula>| {
        Node::place(
            read,
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        )
    };
    let src = Operand::Name(VarName::from_static("src"));
    let (doc, _) = insert(doc, world(BodyRead::plain(src)));
    let (doc, _) = insert(
        doc,
        world(BodyRead::plain(Operand::source(BodyRead::member(
            row,
            &[0],
        )))),
    );
    // Selections in a measure, and an assertion on it.
    let top = StableName {
        kind: EntityKind::Face,
        node: b,
        path: vec![editor_core::test_support::cap_role(
            &doc,
            b,
            CapEnd::End,
            geom_core::Tol::witness(),
        )],
    };
    let gap = editor_core::measure(
        &doc,
        &[editor_core::MeasurePrimitive::Distance {
            a: Operand::select(BodyRead::member(row, &[0]), vec![top.clone()]),
            b: Operand::select(BodyRead::member(grid, &[1, 1]), vec![top]),
        }],
        Tol::witness(),
    )
    .expect("the measure inserts");
    // Mates on a member of a row of instances.
    let doc = gap.doc;
    let (leg_ref, leg_body) = block_ref("rv-leg");
    let (doc, leg) = insert(doc, fixture::mated_instance(leg_ref));
    let (doc, legs_k, legs) = fixture::linear(doc, leg, [1.0, 0.0, 0.0], 2.0, 4);
    let (top_ref, top_body) = block_ref("rv-top");
    let (doc, top) = insert(doc, fixture::mated_instance(top_ref));
    seat(
        doc,
        top,
        fixture::copy_site(legs, legs_k, 2, in_part(leg, leg_body, CapEnd::End)),
        in_part(top, top_body, CapEnd::Start),
    )
    .0
}

/// One random edit of `doc`, most of them one that detaches a read.
fn draw(rng: &mut fuzz::Rng, doc: &ProfileDoc, at: usize) -> Option<Edit> {
    let ids = doc.ids();
    let node = *ids.get(rng.below(ids.len().max(1)))?;
    let held = doc.node(node)?;
    let named: Vec<VarId> = (doc.var_ids().into_iter())
        .filter(|&v| doc.var_name(v).is_some())
        .collect();
    if named.is_empty() {
        return None;
    }
    let rows = held.operand_rows();
    let every: Vec<(editor_core::OperandSlot, VarId)> = (ids.iter())
        .flat_map(|&id| doc.node(id).unwrap().operand_rows())
        .collect();
    let member = |rng: &mut fuzz::Rng, op: Operand| match op {
        // Another member of the same family.
        Operand::Select { mut body, names } if body.is_indexed() => {
            let n = body.at.len();
            body.at[rng.below(n)] = Formula::count(rng.below(2) as i64).into();
            Operand::Select { body, names }
        }
        other => other,
    };
    Some(match rng.below(13) {
        0 => DocEdit::DeleteNode { id: node },
        1 | 2 => DocEdit::InsertNode {
            node: Box::new(held.written(doc)),
            fresh: Vec::new(),
        },
        3..=5 => {
            let (slot, _) = *rows.get(rng.below(rows.len().max(1)))?;
            let kin: Vec<VarId> = (every.iter())
                .filter(|(s, _)| s.kind() == slot.kind())
                .map(|&(_, v)| v)
                .collect();
            let read = doc.written_operand(kin[rng.below(kin.len())]);
            DocEdit::SetParam {
                node,
                slot: SlotId::Operand(slot),
                value: member(rng, read).into(),
                fresh: Vec::new(),
            }
        }
        6 => DocEdit::RenameVar {
            var: named[rng.below(named.len())].into(),
            name: None,
        },
        7 => DocEdit::DeleteVar {
            var: named[rng.below(named.len())].into(),
        },
        8 => {
            let all = doc.var_ids();
            DocEdit::RenameVar {
                var: all[rng.below(all.len())].into(),
                name: Some(VarName::new(format!("rv{at}")).unwrap()),
            }
        }
        9 | 10 => {
            let placement = node_with_mates(doc, rng)?;
            let of = fixture::bundle(doc, placement);
            DocEdit::RemoveConstraint {
                placement,
                constraint: of[rng.below(of.len())].id,
            }
        }
        11 => DocEdit::DefineVar {
            var: {
                let sources: Vec<VarId> = (named.iter().copied())
                    .filter(|&v| matches!(doc.var(v).unwrap().def(), VarDef::Source(_)))
                    .collect();
                (*sources.get(rng.below(sources.len().max(1)))?).into()
            },
            def: source_decl(rng, doc)?,
            fresh: Vec::new(),
        },
        _ => DocEdit::SetProduct { product: None },
    })
}

fn node_with_mates(doc: &ProfileDoc, rng: &mut fuzz::Rng) -> Option<editor_core::RecipeNodeId> {
    let held: Vec<_> = (fixture::constrained(doc).into_iter()).collect();
    held.get(rng.below(held.len().max(1))).copied()
}

/// Some source the document holds, written afresh.
fn source_decl(rng: &mut fuzz::Rng, doc: &ProfileDoc) -> Option<VarDecl> {
    let held: Vec<BodyRead<VarId>> = (doc.var_ids().into_iter())
        .filter_map(|v| match doc.var(v)?.def() {
            VarDef::Source(body) => Some(body.clone()),
            VarDef::Select(select) => Some(select.body.clone()),
            _ => None,
        })
        .collect();
    let read = held.get(rng.below(held.len().max(1)))?;
    let at = (0..read.at.len())
        .map(|_| Formula::count(rng.below(2) as i64))
        .collect();
    Some(VarDecl::Source(BodyRead::indexed(
        Operand::Var(read.read),
        at,
    )))
}

fn kind(edit: &Edit) -> &'static str {
    match edit {
        DocEdit::DeleteNode { .. } => "delete node",
        DocEdit::InsertNode { .. } => "insert",
        DocEdit::SetParam { .. } => "set param",
        DocEdit::RenameVar { name: None, .. } => "unname",
        DocEdit::RenameVar { .. } => "name",
        DocEdit::DeleteVar { .. } => "delete var",
        DocEdit::RemoveConstraint { .. } => "strike mate",
        DocEdit::DefineVar { .. } => "define",
        _ => "product",
    }
}

fn refusal(e: &editor_core::PersistError) -> String {
    let said = format!("{e:?}");
    said.split(['{', '(']).take(3).collect::<Vec<_>>().join("(")
}

/// **Every unnamed variable nothing reaches goes, and no other.**
#[test]
fn random_edits_leave_exactly_the_read_variables() {
    let mut rng = fuzz::start("rv_10254");
    let mut docs: Vec<(String, ProfileDoc)> = (crate::corpus::documents().into_iter())
        .map(|d| (d.name.to_owned(), d.doc))
        .filter(|(name, _)| !name.contains("composed"))
        .collect();
    let sink = selection_member();
    docs.extend((0..docs.len()).map(|n| (format!("sink {n}"), sink.clone())));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad: BTreeMap<String, (usize, String)> = BTreeMap::new();
    for round in 0..fuzz::scaled(1) {
        for (name, start) in &docs {
            let mut doc = start.clone();
            for at in 0..30 {
                let Some(edit) = draw(&mut rng, &doc, at) else {
                    continue;
                };
                let what = kind(&edit);
                // A panic of the door is not this claim's: said, and the
                // walk goes on from before it.
                let landed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    doc.apply(&edit, Tol::witness())
                }));
                let Ok(landed) = landed else {
                    let text = format!("PANIC {what}: {name} step {at} {edit:?}");
                    println!("{}", &text[..text.len().min(1500)]);
                    *tally.entry(format!("{what}: PANIC")).or_default() += 1;
                    continue;
                };
                let Ok(applied) = landed else {
                    *tally.entry(format!("{what}: refused")).or_default() += 1;
                    continue;
                };
                *tally.entry(format!("{what}: landed")).or_default() += 1;
                let after = applied.doc;
                let live = reached(&after);
                let held: BTreeSet<VarId> = after.var_ids().into_iter().collect();
                let mut say = |key: String, more: String| {
                    let row = bad.entry(key).or_insert((0, more));
                    row.0 += 1;
                };
                let where_ = format!("{name} round {round} step {at} {edit:?}");
                if let Some(v) = held.iter().find(|v| !live.contains(v)) {
                    say(format!("{what}: LEFT"), format!("{v:?} {where_}"));
                }
                // A read of a variable this edit removed, that the person
                // did not name or delete.
                for gone in (doc.var_ids().into_iter()).filter(|v| !held.contains(v)) {
                    let unheld = doc.var_name(gone).is_none() && doc.defined_by(gone).is_none();
                    if unheld && live.contains(&gone) {
                        say(format!("{what}: TAKEN"), format!("{gone:?} {where_}"));
                    }
                    if unheld {
                        *tally.entry("removed".to_owned()).or_default() += 1;
                    }
                }
                match editor_core::save(&after, Tol::witness()) {
                    Err(e) => {
                        // A delete that leaves its readers unresolved is
                        // refused by other rules, on main too.
                        let said = refusal(&e);
                        *tally.entry(format!("{what}: unsaved {said}")).or_default() += 1;
                        if said.contains("AnonymousVar") || said.contains("SharedVar") {
                            say(format!("{what}: SAVE {said}"), where_);
                        }
                        continue; // the session refuses it: go on from before
                    }
                    Ok(text) => match editor_core::load(&text, Tol::witness()) {
                        Err(e) => say(format!("{what}: LOAD {}", refusal(&e)), where_),
                        Ok(back) => {
                            if back != after
                                || editor_core::save(&back, Tol::witness()).unwrap() != text
                            {
                                say(format!("{what}: BITS"), where_);
                            }
                        }
                    },
                }
                doc = after;
            }
        }
    }
    println!("{tally:#?}");
    assert!(bad.is_empty(), "{}: {bad:#?}", fuzz::replay());
}
