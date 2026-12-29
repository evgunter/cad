//! **Readers read ids** — INTENT-VARS-1 PR 3's rows of the spec's §4
//! test plan (`docs/doc-ledger/intent-vars-1-spec.md`).
//!
//! Rows here: 1 (a rename moves nothing that identifies), 2 (a delete
//! leaves its readers unresolved), 3's rename half (a name stays
//! unique), 4's delete half (the mint never reuses an id), 5 (equal
//! values are not one variable), 6's rename half (the symbol survives a
//! rename), 7 (lowering), 9 (the anonymous lifecycle), 10's reader half
//! (the round trip and the named-reader refusal), 11's rename half
//! (analysis keyed by the same id across a rename, and a seed on an
//! unresolved variable) and 12 (split and inline carry readers by id).
//! Row 13 is the bindings': `crates/pncad-py/tests/test_variables.py`
//! and the viewer's headless rows.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::corpus::failures;
use crate::fixture::resolver::PartStore;
use crate::fixture::round_trip::{composed, identity, same_up_to_ids};
use crate::fixture::{desc, insert, len, on_frame, prism_edges, square};
use editor_core::analysis::{AnalysisPolicy, analyzed_box, seed_env};
use editor_core::persist::SnapshotError;
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, Dimension, Distribution, DocEdit, DocumentId, EditError, EvalError, EvalOptions,
    Evaluation, Formula, FreeVar, InlineError, Maintenance, Node, NodeErrorKind, NodeStanding,
    PersistError, ProfileDoc, ProfileProgram, RecipeNodeId, SlotId, SplitError, VarDecl, VarId,
    VarName, apply, inline, load, save, split,
};
use geom_core::predicate::{Band, Margin, Sign};
use geom_core::{ParamSymbol, Real, Sym, SymBudget, SymRules, Tol};

/// The blend radius, metres (dyadic).
const R: f64 = 0.125;

fn n(name: &'static str) -> VarName {
    VarName::from_static(name)
}

fn named(name: &'static str) -> Formula {
    Formula::named(n(name), Dimension::Length)
}

fn try_step(
    doc: &ProfileDoc,
    edit: DocEdit<ProfileProgram>,
) -> Result<editor_core::Applied<ProfileProgram>, EditError> {
    apply(doc, &edit, Tol::witness())
}

fn step(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> editor_core::Applied<ProfileProgram> {
    try_step(doc, edit).expect("the edit applies")
}

fn declare(doc: &ProfileDoc, name: &'static str, value: f64) -> ProfileDoc {
    step(
        doc,
        DocEdit::DeclareVar {
            name: n(name),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, value)),
        },
    )
    .doc
}

fn id(doc: &ProfileDoc, name: &str) -> VarId {
    doc.var_named(name).expect("declared")
}

/// A unit cube at `cx` with every edge blended by `radius`: the cube's
/// id and the blend's.
fn filleted(doc: ProfileDoc, cx: f64, radius: Formula) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(cx, 0.0, 0.5)],
    );
    let (doc, cube) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let edges = prism_edges(&doc, cube, 4);
    let (doc, blend) = insert(doc, Node::fillet(cube, radius, edges));
    (doc, cube, blend)
}

/// `w` declared, and a cube blended by `w`: the blend's id.
fn blended_by_w() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3"), Tol::witness());
    let doc = declare(&doc, "w", R);
    filleted(doc, 0.0, named("w"))
}

fn eval_after(doc: &ProfileDoc, prev: Option<&Evaluation<f64>>) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        prev,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

/// The spelling the content key writes for a blend's radius.
fn radius_spelling(doc: &ProfileDoc, blend: RecipeNodeId) -> Vec<u8> {
    editor_core::test_support::slot_spelling(doc, blend, editor_core::SlotId::Radius)
        .expect("a blend has a radius slot")
}

/// What `node`'s `slot` reads, as written (`Doc::slot_expansion`).
fn slot(doc: &ProfileDoc, node: RecipeNodeId, slot: SlotId) -> editor_core::Formula {
    doc.slot_expansion(node, slot).expect("the slot is there")
}

/// Runs `f` inside one symbolic session, answering its value and the
/// session's counts.
fn session<R>(f: impl FnOnce() -> R) -> (R, geom_core::SymCounts) {
    geom_core::sym::with_session_rules(
        SymBudget {
            max_terms: 4096,
            max_degree: 128,
        },
        SymRules::shipped(),
        f,
    )
}

// --------------------------------------------------------------- row 1

/// Row 1: a rename writes the name and nothing else. The blend's radius
/// spells the same bytes, every node is a memo hit, the diff is
/// empty, the edit is not structural, and the slot reads back under the
/// new name.
#[test]
fn a_rename_moves_nothing_that_identifies() {
    let (doc, _, blend) = blended_by_w();
    let w = id(&doc, "w");
    let ev = eval_after(&doc, None);
    assert!(failures(&ev).is_empty(), "{:?}", failures(&ev));
    let before = radius_spelling(&doc, blend);

    let renamed = step(
        &doc,
        DocEdit::RenameVar {
            var: n("w").into(),
            name: Some(n("v")),
        },
    );
    assert!(!renamed.record.structural, "a rename is not structural");
    assert!(renamed.maintenance.is_empty());
    assert!(doc.diff(&renamed.doc).is_empty(), "a name is in no diff");
    assert_eq!(renamed.doc.var_named("v"), Some(w), "one identity, renamed");
    assert_eq!(renamed.doc.var_named("w"), None);

    let ev2 = eval_after(&renamed.doc, Some(&ev));
    assert_eq!(ev2.recomputed, 0, "every node is a memo hit");
    assert_eq!(
        radius_spelling(&renamed.doc, blend),
        before,
        "the spelling moved"
    );
    assert_eq!(
        renamed
            .doc
            .unparse(&slot(&renamed.doc, blend, SlotId::Radius)),
        "v"
    );
    assert_eq!(doc.unparse(&slot(&doc, blend, SlotId::Radius)), "w");
}

// --------------------------------------------------------------- row 2

/// Row 2: a delete removes the variable and leaves its reader holding
/// the old id, unresolved. Evaluation refuses at the reader, the node
/// below it still builds, a re-declare of the name is a new identity
/// the reader does not read, and the unresolved document round-trips.
#[test]
fn a_delete_leaves_its_readers_unresolved() {
    let (doc, cube, blend) = blended_by_w();
    let old = id(&doc, "w");
    let deleted = step(&doc, DocEdit::DeleteVar { var: n("w").into() });
    assert!(deleted.record.structural, "the variable had a reader");
    let doc = deleted.doc;
    assert!(doc.var(old).is_none() && doc.var_named("w").is_none());
    assert!(doc.has_minted_var(old), "the log keeps the id");
    assert_eq!(
        slot(&doc, blend, SlotId::Radius),
        Formula::var(old, Dimension::Length),
        "the reader is untouched"
    );

    let ev = eval_after(&doc, None);
    match crate::fixture::own_failure(&ev, blend) {
        Some(e) => assert!(
            matches!(
                &e.kind,
                NodeErrorKind::Expr {
                    slot: SlotId::Radius,
                    source: EvalError::UnresolvedVar { var },
                } if *var == old
            ),
            "{e:?}"
        ),
        None => panic!("the reader refuses, got {:?}", ev.stand(blend)),
    }
    assert!(ev.value(cube).is_some(), "a node that reads nothing builds");

    let redeclared = declare(&doc, "w", R);
    let new = id(&redeclared, "w");
    assert_ne!(new, old, "a re-declare mints a new identity");
    assert_eq!(
        slot(&redeclared, blend, SlotId::Radius),
        Formula::var(old, Dimension::Length),
        "the reader stays on the deleted variable"
    );

    let text = save(&doc, Tol::witness()).expect("an unresolved document saves");
    let loaded = load(&text, Tol::witness()).expect("and loads");
    assert!(loaded.bit_eq(&doc), "the round trip is exact");

    // A reader of an id the document never minted is a file fault.
    let forged = crate::wire::doctored(&text, |wire| {
        let radius = &mut wire["snapshot"]["nodes"][blend.0.to_string()]["Fillet"]["radius"];
        assert_eq!(
            *radius,
            serde_json::json!(old.0),
            "the surgery is aimed at the reader"
        );
        *radius = serde_json::json!("0:0000000000000001");
    });
    match load(&forged, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::ReaderOfUnmintedVar { node, var })) => {
            assert_eq!((node.id(), var), (blend, VarId::new(0, 1)));
        }
        other => panic!("a reader of an unminted id refuses, got {other:?}"),
    }
}

// --------------------------------------------------------------- row 3

/// Row 3's rename half: a name stays unique, and a rename that writes
/// the name already held refuses.
#[test]
fn a_rename_keeps_a_name_unique() {
    let (doc, _, _) = blended_by_w();
    let doc = declare(&doc, "v", R);
    match try_step(
        &doc,
        DocEdit::RenameVar {
            var: n("w").into(),
            name: Some(n("v")),
        },
    ) {
        Err(EditError::VarNameTaken { name, holder }) => {
            assert_eq!(name, n("v"));
            assert_eq!(holder.id(), id(&doc, "v"));
        }
        other => panic!("a taken name refuses, got {other:?}"),
    }
    match try_step(
        &doc,
        DocEdit::RenameVar {
            var: n("w").into(),
            name: Some(n("w")),
        },
    ) {
        Err(EditError::VarNameUnchanged { var }) => assert_eq!(var.id(), id(&doc, "w")),
        other => panic!("a no-op rename refuses, got {other:?}"),
    }
}

// --------------------------------------------------------------- row 4

/// Row 4's delete half: declare, delete, declare the identical
/// statement — two ids, both in the log.
#[test]
fn the_mint_never_reuses_a_deleted_id() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-mint"), Tol::witness());
    let first = declare(&doc, "w", R);
    let a = id(&first, "w");
    let gone = step(&first, DocEdit::DeleteVar { var: a.into() }).doc;
    let again = declare(&gone, "w", R);
    let b = id(&again, "w");
    assert_ne!(a, b);
    assert!(again.has_minted_var(a) && again.has_minted_var(b));
    assert_eq!(again.mint().vars().collect::<Vec<_>>().len(), 2);
}

// --------------------------------------------------------------- row 5

/// Row 5: `w` and `v` at the same value are two variables. Blends
/// reading the two spell distinct; two blends reading `w` spell one.
#[test]
fn equal_values_are_not_one_variable() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-twins"), Tol::witness());
    let doc = declare(&doc, "w", R);
    let doc = declare(&doc, "v", R);
    let (doc, _, by_w) = filleted(doc, 0.0, named("w"));
    let (doc, _, by_v) = filleted(doc, 4.0, named("v"));
    let (doc, _, by_w_again) = filleted(doc, 8.0, named("w"));
    let ev = eval_after(&doc, None);
    assert!(failures(&ev).is_empty(), "{:?}", failures(&ev));
    let (a, b, c) = (
        radius_spelling(&doc, by_w),
        radius_spelling(&doc, by_v),
        radius_spelling(&doc, by_w_again),
    );
    assert_ne!(a, b);
    assert_eq!(a, c);
}

// --------------------------------------------------------------- row 6

/// Row 6's rename half: the symbol a toleranced variable binds to in
/// the symbolic tier is its id's, so the binding before a rename and the
/// one after subtract to a theorem. (An untoleranced one binds its
/// nominal, VR8.)
#[test]
fn the_symbol_survives_a_rename() {
    let (doc, _, _) = blended_by_w();
    let w = id(&doc, "w");
    let doc = step(
        &doc,
        DocEdit::SetVarDistribution {
            var: w.into(),
            distribution: Some(Distribution::Normal { sigma: 1e-4 }),
        },
    )
    .doc;
    let renamed = step(
        &doc,
        DocEdit::RenameVar {
            var: w.into(),
            name: Some(n("v")),
        },
    )
    .doc;
    let leaf = editor_core::ParamBox::from_axes(std::collections::BTreeMap::new());
    let bound =
        |doc: &ProfileDoc| match *editor_core::analysis::var_env_over::<Sym<f64>, _>(doc, &leaf)
            .expect("binds")
            .binding(w)
            .expect("bound")
        {
            editor_core::expr::ParamValue::Continuous { value, .. } => value,
            ref other => panic!("{other:?}"),
        };
    let (sign, counts) = session(|| {
        geom_core::k_stats::decide(
            geom_core::test_support::StandIn::Reading,
            Margin::of(bound(&doc) - bound(&renamed)),
            Band::new(1.0e-9, 1.0e-8).unwrap(),
        )
    });
    assert_eq!(sign, Ok(Sign::Zero));
    assert_eq!(counts.symbolic, 1, "one symbol before and after");
    let by_hand =
        Sym::<f64>::from_f64(R) + Sym::param_over(ParamSymbol::new(w.0.digest()), 0.0, 0.0, 0.0);
    let (_, counts) = session(|| {
        geom_core::k_stats::decide(
            geom_core::test_support::StandIn::Reading,
            Margin::of(bound(&renamed) - by_hand),
            Band::new(1.0e-9, 1.0e-8).unwrap(),
        )
    });
    assert_eq!(counts.symbolic, 1, "the symbol is the id's");
}

// --------------------------------------------------------------- row 7

/// Row 7: the edit door lowers a name to the id it names before
/// minting, so a node authored by name and the same node authored by id
/// mint one id and store one node; an unknown name and a name read at
/// the wrong kind refuse at the slot; and a log of authored edits
/// replays to the same document.
#[test]
fn the_door_lowers_names_before_it_mints() {
    let (doc, _, blend) = blended_by_w();
    let w = id(&doc, "w");
    let Some(Node::Fillet { selection, .. }) = doc.node(blend).cloned() else {
        panic!("a fillet");
    };
    let picked = doc.selection(selection).cloned().expect("a selection");
    let (target, selection) = (picked.body.read, picked.names);
    let by_name = Node::fillet(target, named("w"), selection.clone());
    let by_id = Node::fillet(
        target,
        Formula::var(w, Dimension::Length),
        selection.clone(),
    );
    let a = step(
        &doc,
        DocEdit::InsertNode {
            node: Box::new(by_name),
            fresh: Vec::new(),
        },
    );
    let b = step(
        &doc,
        DocEdit::InsertNode {
            node: Box::new(by_id),
            fresh: Vec::new(),
        },
    );
    let (ia, ib) = (a.record.minted.unwrap(), b.record.minted.unwrap());
    assert_eq!(ia, ib, "one node, one id");
    assert!(a.doc.node(ia).unwrap().bit_eq(b.doc.node(ib).unwrap()));
    assert!(a.doc.bit_eq(&b.doc));

    match try_step(
        &doc,
        DocEdit::SetParam {
            node: blend,
            slot: SlotId::Radius,
            value: named("nowhere").into(),
            fresh: Vec::new(),
        },
    ) {
        Err(EditError::SlotUnknownVarName { name, node, slot }) => {
            assert_eq!(
                (name, node.id(), slot),
                (n("nowhere"), blend, SlotId::Radius)
            );
        }
        other => panic!("an unknown name refuses at the slot, got {other:?}"),
    }
    let with_angle = step(
        &doc,
        DocEdit::DeclareVar {
            name: n("a"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Angle, 0.5)),
        },
    )
    .doc;
    // The name is read at a length and held at an angle.
    match try_step(
        &with_angle,
        DocEdit::SetParam {
            node: blend,
            slot: SlotId::Radius,
            value: named("a").into(),
            fresh: Vec::new(),
        },
    ) {
        Err(EditError::SlotVarKind {
            var,
            node,
            slot,
            found: declared,
            expected: editor_core::SlotKind::Is(referenced),
        }) => {
            assert_eq!(var.id(), id(&with_angle, "a"));
            assert_eq!((node.id(), slot), (blend, SlotId::Radius));
            assert_eq!(
                (declared, referenced),
                (editor_core::VarKind::Angle, editor_core::VarKind::Length)
            );
        }
        other => panic!("a name of the wrong kind refuses at the slot, got {other:?}"),
    }

    // A log holding authored names replays to the same ids.
    let mut log = vec![DocEdit::DeclareVar {
        name: n("w"),
        def: VarDecl::Free(FreeVar::continuous(editor_core::Dimension::Length, R)),
    }];
    let mut recorded = ProfileDoc::empty(DocumentId::derive("intent-vars-3-log"), Tol::witness());
    recorded = step(&recorded, log[0].clone()).doc;
    let (next, profile) = on_frame(
        recorded,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 0.5)],
    );
    log.push(DocEdit::InsertNode {
        node: Box::new(Node::Profile(desc(vec![square(0.0, 0.0, 0.5)]))),
        fresh: Vec::new(),
    });
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: named("w"),
        slide: editor_core::straight(),
    };
    let recorded = step(
        &next,
        DocEdit::InsertNode {
            node: Box::new(extrude.clone()),
            fresh: Vec::new(),
        },
    )
    .doc;
    log.push(DocEdit::InsertNode {
        node: Box::new(extrude),
        fresh: Vec::new(),
    });
    let replayed = ProfileDoc::replay(recorded.id(), &log, Tol::witness()).expect("replays");
    assert!(
        replayed.bit_eq(&recorded),
        "an authored log replays exactly"
    );
}

// --------------------------------------------------------------- row 9

/// Row 9: a variable with no name is one something reads. Clearing the
/// name of an unread variable refuses; deleting an anonymous one
/// refuses; and the edit that replaces its one reader removes it,
/// reporting so, with the mint log keeping its id.
#[test]
fn an_anonymous_variable_lives_as_long_as_its_readers() {
    let (doc, _, blend) = blended_by_w();
    let w = id(&doc, "w");
    let lonely = declare(&doc, "u", R);
    match try_step(
        &lonely,
        DocEdit::RenameVar {
            var: n("u").into(),
            name: None,
        },
    ) {
        Err(EditError::AnonymousVarUnread { var }) => assert_eq!(var.name(), Some(&n("u"))),
        other => panic!("an unread variable keeps its name, got {other:?}"),
    }

    let anonymous = step(
        &doc,
        DocEdit::RenameVar {
            var: n("w").into(),
            name: None,
        },
    )
    .doc;
    assert_eq!(anonymous.var_name(w), None);
    assert!(anonymous.var(w).is_some(), "read, so it stays");
    assert_eq!(anonymous.slot(blend, SlotId::Radius), Some(w));
    assert_eq!(
        anonymous.unparse(&editor_core::Expr::var(w, Dimension::Length)),
        "0.125 m",
        "an anonymous reader writes what it holds"
    );
    assert_eq!(
        editor_core::unparse(&editor_core::Expr::var(w, Dimension::Length), &|_| None),
        format!("#{}", w.full()),
        "and its full id where no document speaks it"
    );
    match try_step(&anonymous, DocEdit::DeleteVar { var: w.into() }) {
        Err(EditError::DeleteAnonymousVar { var }) => assert_eq!(var.id(), w),
        other => panic!("an anonymous variable is not deleted by hand, got {other:?}"),
    }

    let replaced = step(
        &anonymous,
        DocEdit::SetParam {
            node: blend,
            slot: SlotId::Radius,
            value: len(R).into(),
            fresh: Vec::new(),
        },
    );
    assert_eq!(
        replaced.maintenance,
        vec![Maintenance::AnonymousVarRemoved {
            var: anonymous.spoken_var(w),
            distribution: None,
        }]
    );
    assert!(replaced.doc.var(w).is_none() && !replaced.doc.var_ids().contains(&w));
    assert!(replaced.doc.has_minted_var(w), "the log keeps the id");
}

// -------------------------------------------------------------- row 10

/// Row 10's reader half: a document holding a named variable, an
/// anonymous one and an unresolved reader saves and loads bit for bit;
/// a snapshot holding a name in a slot refuses.
#[test]
fn readers_round_trip_and_a_stored_name_refuses() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-wire"), Tol::witness());
    let doc = declare(&doc, "w", R);
    let doc = declare(&doc, "gone", R);
    let doc = declare(&doc, "nameless", R);
    let (doc, _, _) = filleted(doc, 0.0, named("w"));
    let (doc, _, _) = filleted(doc, 4.0, named("gone"));
    let (doc, _, by_nameless) = filleted(doc, 8.0, named("nameless"));
    let doc = step(
        &doc,
        DocEdit::DeleteVar {
            var: n("gone").into(),
        },
    )
    .doc;
    let doc = step(
        &doc,
        DocEdit::RenameVar {
            var: n("nameless").into(),
            name: None,
        },
    )
    .doc;
    let text = save(&doc, Tol::witness()).expect("saves");
    let loaded = load(&text, Tol::witness()).expect("loads");
    assert!(loaded.bit_eq(&doc));
    assert_eq!(loaded.var_names().len(), 1);
    assert_eq!(loaded.vars().len(), doc.vars().len());

    let nameless = doc
        .slot(by_nameless, SlotId::Radius)
        .expect("the blend reads the once-named variable");
    let corrupt = crate::wire::doctored(&text, |wire| {
        let radius = &mut wire["snapshot"]["nodes"][by_nameless.0.to_string()]["Fillet"]["radius"];
        assert_eq!(
            *radius,
            serde_json::json!(nameless.0),
            "the surgery is aimed at the anonymous reader"
        );
        *radius = serde_json::json!({ "Name": { "name": "nameless", "dim": "Length" } });
    });
    // A stored slot holds a variable's id, so a name there is no slot
    // the wire can read.
    match load(&corrupt, Tol::witness()) {
        Err(PersistError::Unreadable { detail, .. }) => {
            assert!(
                detail.contains("invalid type: map, expected an id"),
                "{detail}"
            );
        }
        other => panic!("a stored name refuses, got {other:?}"),
    }
}

// -------------------------------------------------------------- row 11

/// Row 11's rename half: the analysis box is keyed by the same id, and
/// equal, across a rename; a seed on a deleted variable refuses typed.
#[test]
fn analysis_keeps_its_ids_across_a_rename() {
    let (doc, _, _) = blended_by_w();
    let w = id(&doc, "w");
    let lawed = step(
        &doc,
        DocEdit::SetVarDistribution {
            var: w.into(),
            distribution: Some(Distribution::Normal { sigma: 1e-4 }),
        },
    )
    .doc;
    let renamed = step(
        &lawed,
        DocEdit::RenameVar {
            var: w.into(),
            name: Some(n("v")),
        },
    )
    .doc;
    let policy = AnalysisPolicy::default();
    let (before, after) = (
        analyzed_box(&lawed, &policy),
        analyzed_box(&renamed, &policy),
    );
    assert_eq!(after.params().keys().copied().collect::<Vec<_>>(), vec![w]);
    assert_eq!(before, after, "a rename moves no analysis");
    assert_eq!(editor_core::test_support::var_text(&after.spoken(w)), "v");

    let deleted = step(&renamed, DocEdit::DeleteVar { var: w.into() }).doc;
    match seed_env::<geom_core::Dual64, _>(
        &deleted,
        deleted.var_env(),
        &editor_core::Seeding::one(w),
    ) {
        Err(editor_core::analysis::SeedError::UnknownVar { var }) => {
            assert_eq!(var.id(), w);
        }
        other => panic!("a seed on a deleted variable refuses, got {other:?}"),
    }
}

// -------------------------------------------------------------- row 12

/// A square and an extrude of depth `depth`, at `cx`, the extrude
/// placed in the world: the three ids.
fn block(doc: ProfileDoc, cx: f64, depth: Formula) -> (ProfileDoc, [RecipeNodeId; 3]) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(cx, 0.0, 0.5)],
    );
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: depth,
            slide: editor_core::straight(),
        },
    );
    let (doc, placed) = crate::fixture::place(doc, extrude);
    (doc, [profile, extrude, placed])
}

/// The one extrude a part carried.
fn carried_extrude(part: &ProfileDoc) -> RecipeNodeId {
    part.ids()
        .into_iter()
        .rfind(|&id| matches!(part.node(id), Some(Node::Extrude { .. })))
        .expect("the carried extrude")
}

/// Row 12: a split declares each variable the cut reads in the part and
/// re-points the carried readers at the part's own ids, and the part
/// loads; an anonymous variable crosses either cut as the other
/// document's own anonymous variable.
#[test]
fn split_and_inline_carry_readers_by_id() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-split"), Tol::witness());
    // `kept` first, so `h`'s id here is not the one the part mints.
    let doc = declare(&doc, "kept", 1.0);
    let doc = declare(&doc, "h", 1.5);
    let (doc, cut) = block(doc, 0.0, named("h"));
    let (doc, _) = block(doc, 10.0, named("kept"));
    let out = split(
        &doc,
        &BTreeSet::from(cut),
        DocumentId::derive("intent-vars-3-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .expect("the cut alone reads h");
    let part_h = id(&out.part, "h");
    assert_ne!(part_h, id(&doc, "h"), "the part mints its own id");
    let extrude = carried_extrude(&out.part);
    assert_eq!(
        slot(&out.part, extrude, SlotId::Distance),
        Formula::var(part_h, Dimension::Length),
        "the carried reader reads the part's id"
    );
    let text = save(&out.part, Tol::witness()).expect("the part saves");
    assert!(
        load(&text, Tol::witness())
            .expect("and loads")
            .bit_eq(&out.part)
    );

    // An anonymous variable crosses a split as the part's own anonymous
    // variable, its definition bit for bit, read where it was read.
    let anonymous = step(
        &doc,
        DocEdit::RenameVar {
            var: n("h").into(),
            name: None,
        },
    )
    .doc;
    let out = split(
        &anonymous,
        &BTreeSet::from(cut),
        DocumentId::derive("intent-vars-3-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .expect("an anonymous variable crosses a split");
    let carried = out
        .part
        .slot(carried_extrude(&out.part), SlotId::Distance)
        .expect("the carried extrude's depth");
    assert!(out.part.var_name(carried).is_none(), "it stays anonymous");
    assert!(
        out.part
            .var(carried)
            .expect("the part holds it")
            .bit_eq(anonymous.var(id(&doc, "h")).expect("the source holds it")),
        "its definition crosses bit for bit"
    );
    let text = save(&out.part, Tol::witness()).expect("the part saves");
    assert!(
        load(&text, Tol::witness())
            .expect("and loads")
            .bit_eq(&out.part)
    );

    // And an inline: the part's anonymous variable lands in the host as
    // the host's own, anonymous, bit for bit.
    let part = ProfileDoc::empty(DocumentId::derive("intent-vars-3-ref"), Tol::witness());
    let part = declare(&part, "d", 1.0);
    let (part, _) = block(part, 0.0, named("d"));
    let part = step(
        &part,
        DocEdit::RenameVar {
            var: n("d").into(),
            name: None,
        },
    )
    .doc;
    let mut store = PartStore::default();
    let part = crate::fixture::assemble_world_copies(part);
    let doc_ref = store.insert(part.clone(), Tol::witness());
    let host = ProfileDoc::empty(DocumentId::derive("intent-vars-3-host"), Tol::witness());
    let (host, instance) = crate::fixture::insert_pinned(
        host,
        crate::fixture::mated_instance(doc_ref),
        &crate::fixture::resolver::with_resolver(store.clone()),
    );
    let inlined = inline(
        &host,
        instance,
        &(Arc::new(store) as Arc<dyn editor_core::PartResolver>),
        Tol::witness(),
    )
    .expect("an anonymous variable crosses an inline");
    let [source] = extrude_reads(&part).into_iter().collect::<Vec<_>>()[..] else {
        panic!("one extrude depth in the part")
    };
    let landed: Vec<VarId> = extrude_reads(&inlined.doc).into_iter().collect();
    let [landed] = landed[..] else {
        panic!("one extrude depth, got {landed:?}")
    };
    assert!(inlined.doc.var_name(landed).is_none(), "it stays anonymous");
    assert!(
        inlined
            .doc
            .var(landed)
            .expect("the host holds it")
            .bit_eq(part.var(source).expect("the part")),
        "its definition crosses bit for bit"
    );
}

// ---- A variable moves with its readers (FORK-6) ----

/// `doc` with `name` declared as `def`.
fn declare_as(doc: &ProfileDoc, name: &'static str, def: VarDecl) -> ProfileDoc {
    step(doc, DocEdit::DeclareVar { name: n(name), def }).doc
}

/// `doc` split at `cut` into a part, the part published to a store.
fn split_into_store(
    doc: &ProfileDoc,
    cut: [RecipeNodeId; 3],
    seed: &str,
) -> (
    editor_core::SplitOutcome,
    Arc<dyn editor_core::PartResolver>,
) {
    let out = split(
        doc,
        &BTreeSet::from(cut),
        DocumentId::derive(seed),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .unwrap_or_else(|e| panic!("the split admits the cut: {e}"));
    let mut store = PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    (out, Arc::new(store))
}

/// A named variable only the cut reads leaves the remainder and lives
/// in the part: one recorded `DeleteVar`, which strands nothing.
#[test]
fn a_cut_only_named_variable_moves_into_the_part() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-moves"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let (doc, cut) = block(doc, 0.0, named("w"));
    let (doc, _) = block(doc, 10.0, len(1.0));
    let (out, _) = split_into_store(&doc, cut, "fork6-moves-part");
    assert_eq!(out.remainder.var_named("w"), None, "w left the remainder");
    assert!(
        out.part
            .var(id(&out.part, "w"))
            .expect("held")
            .bit_eq(doc.var(id(&doc, "w")).expect("held")),
        "and the part holds it, bit for bit"
    );
    assert!(
        out.remainder_edits
            .iter()
            .any(|edit| matches!(edit, DocEdit::DeleteVar { var } if *var == id(&doc, "w").into())),
        "the move is a recorded DeleteVar: {:?}",
        out.remainder_edits
    );
    assert!(
        !out.remainder_maintenance
            .iter()
            .any(|m| matches!(m, Maintenance::Strand { .. })),
        "the move strands nothing: {:?}",
        out.remainder_maintenance
    );
}

/// `w` read only by the cut, and `k = w + 1 mm` read by nothing: `k`
/// follows its one read, both move, and inlining the part back gives
/// the document split was given, up to minted ids.
#[test]
fn an_unread_definition_moves_with_what_it_reads_and_comes_back() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-follows"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let doc = declare_as(
        &doc,
        "k",
        VarDecl::defined(Formula::add(named("w"), len(0.001)).expect("lengths add")),
    );
    // The kept block goes first: split appends its instance and inline
    // its splice, so a cut whose placements come last comes back in
    // document order (A4 promises the round trip up to order).
    let (doc, _) = block(doc, 10.0, len(1.0));
    let (doc, cut) = block(doc, 0.0, named("w"));
    let (out, store) = split_into_store(&doc, cut, "fork6-follows-part");
    for name in ["w", "k"] {
        assert_eq!(out.remainder.var_named(name), None, "{name} left");
        assert!(out.part.var_named(name).is_some(), "{name} is the part's");
    }
    let back = inline(&out.remainder, out.instance, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("the round trip inlines: {e}"));
    let (nodes, steps) = composed(&doc, &out, &back);
    same_up_to_ids(
        &doc,
        &crate::fixture::round_trip::flat(&back),
        &nodes,
        &steps,
    )
    .unwrap_or_else(|problems| panic!("inline(split(d)) is d up to ids:\n{problems}"));
}

/// `k = w + j`, read by nothing, with `w` read only by the cut and `j`
/// by a kept node: `k` is tied to both sides and refuses, named.
#[test]
fn a_definition_reading_both_sides_refuses() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-mixed"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let doc = declare(&doc, "j", 0.5);
    let doc = declare_as(
        &doc,
        "k",
        VarDecl::defined(Formula::add(named("w"), named("j")).expect("lengths add")),
    );
    let (doc, cut) = block(doc, 0.0, named("w"));
    let (doc, _) = block(doc, 10.0, named("j"));
    match split(
        &doc,
        &BTreeSet::from(cut),
        DocumentId::derive("fork6-mixed-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    ) {
        Err(SplitError::DefinitionStraddlesCut {
            var,
            moving,
            staying,
            staying_held,
        }) => {
            assert_eq!(var.name(), Some(&n("k")), "the tied definition");
            assert_eq!(moving.name(), Some(&n("w")), "what moves");
            assert_eq!(staying.name(), Some(&n("j")), "what stays");
            assert!(staying_held, "j is held");
        }
        other => panic!("expected DefinitionStraddlesCut on k, got {other:?}"),
    }
}

/// `w` read only by the cut, `k = w + 1 mm` and `m = k + k` read by
/// nothing: the closure follows the chain to its end, all three move,
/// and the round trip is exact.
#[test]
fn a_chain_of_definitions_moves_whole_and_comes_back() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-chain"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let doc = declare_as(
        &doc,
        "k",
        VarDecl::defined(Formula::add(named("w"), len(0.001)).expect("lengths add")),
    );
    let doc = declare_as(
        &doc,
        "m",
        VarDecl::defined(Formula::add(named("k"), named("k")).expect("lengths add")),
    );
    // The kept block goes first: split appends its instance and inline
    // its splice, so a cut whose placements come last comes back in
    // document order (A4 promises the round trip up to order).
    let (doc, _) = block(doc, 10.0, len(1.0));
    let (doc, cut) = block(doc, 0.0, named("w"));
    let (out, store) = split_into_store(&doc, cut, "fork6-chain-part");
    for name in ["w", "k", "m"] {
        assert_eq!(out.remainder.var_named(name), None, "{name} left");
        assert!(out.part.var_named(name).is_some(), "{name} is the part's");
    }
    let back = inline(&out.remainder, out.instance, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("the round trip inlines: {e}"));
    let (nodes, steps) = composed(&doc, &out, &back);
    same_up_to_ids(
        &doc,
        &crate::fixture::round_trip::flat(&back),
        &nodes,
        &steps,
    )
    .unwrap_or_else(|problems| panic!("inline(split(d)) is d up to ids:\n{problems}"));
}

/// `k = w + u` read by nothing, with `w` read only by the cut and `u`
/// free and read by nothing else: the tie to `k` is `u`'s one reader,
/// so `u` moves with the group, and the round trip is exact.
#[test]
fn a_free_variable_tied_to_a_moving_definition_moves_with_it() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-tied"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let doc = declare(&doc, "u", 0.25);
    let doc = declare_as(
        &doc,
        "k",
        VarDecl::defined(Formula::add(named("w"), named("u")).expect("lengths add")),
    );
    // The kept block goes first: split appends its instance and inline
    // its splice, so a cut whose placements come last comes back in
    // document order (A4 promises the round trip up to order).
    let (doc, _) = block(doc, 10.0, len(1.0));
    let (doc, cut) = block(doc, 0.0, named("w"));
    let (out, store) = split_into_store(&doc, cut, "fork6-tied-part");
    for name in ["w", "u", "k"] {
        assert_eq!(out.remainder.var_named(name), None, "{name} left");
        assert!(out.part.var_named(name).is_some(), "{name} is the part's");
    }
    let back = inline(&out.remainder, out.instance, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("the round trip inlines: {e}"));
    let (nodes, steps) = composed(&doc, &out, &back);
    same_up_to_ids(
        &doc,
        &crate::fixture::round_trip::flat(&back),
        &nodes,
        &steps,
    )
    .unwrap_or_else(|problems| panic!("inline(split(d)) is d up to ids:\n{problems}"));
}

/// `k = w + z` read by nothing, `w` read only by the cut and `z`
/// deleted: the refusal says `z` is gone, by its id, rather than that
/// it stays, and its recourse is to redefine `k` without it.
#[test]
fn a_definition_reading_a_deleted_variable_says_it_is_gone() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-deleted"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let doc = declare(&doc, "z", 0.5);
    let doc = declare_as(
        &doc,
        "k",
        VarDecl::defined(Formula::add(named("w"), named("z")).expect("lengths add")),
    );
    let z = id(&doc, "z");
    let doc = step(&doc, DocEdit::DeleteVar { var: z.into() }).doc;
    let (doc, cut) = block(doc, 0.0, named("w"));
    let refusal = split(
        &doc,
        &BTreeSet::from(cut),
        DocumentId::derive("fork6-deleted-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .expect_err("k reads a variable the document no longer holds");
    let SplitError::DefinitionStraddlesCut {
        ref staying,
        staying_held,
        ..
    } = refusal
    else {
        panic!("expected DefinitionStraddlesCut on k, got {refusal:?}")
    };
    assert!(!staying_held, "z is deleted");
    assert_eq!(staying.name(), None, "a deleted variable has no name");
    let said = refusal.to_string();
    for words in [
        format!(
            "to {staying}, which this document no longer holds",
            staying = editor_core::test_support::var_text(staying)
        ),
        format!(
            "redefine k without {staying} (DefineVar)",
            staying = editor_core::test_support::var_text(staying)
        ),
    ] {
        assert!(said.contains(&words), "{words:?} not in {said:?}");
    }
    assert!(!said.contains("which stays"), "{said:?}");
}

/// A named definition reading the cut extrude's depth moves with it,
/// and the round trip is exact. The depth is anonymous, so the
/// definition's read refuses until the depth is named (VR2): a variable
/// two readers share has a name.
#[test]
fn a_named_definition_reading_the_depth_comes_back() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-anon-read"), Tol::witness());
    // The kept block goes first, so the cut's placement comes last and
    // the round trip keeps the placements' order.
    let (doc, _) = block(doc, 10.0, len(1.0));
    let (doc, cut) = block(doc, 0.0, len(0.5));
    let depth = doc
        .slot(cut[1], SlotId::Distance)
        .expect("the extrude reads its depth");
    assert_eq!(doc.var_name(depth), None, "the depth is anonymous");
    let k = DocEdit::DeclareVar {
        name: n("k"),
        def: VarDecl::defined(
            Formula::add(Formula::var(depth, Dimension::Length), len(0.001)).expect("lengths add"),
        ),
    };
    match try_step(&doc, k.clone()) {
        Err(EditError::SharedVarNeedsName { var }) => assert_eq!(var.id(), depth),
        other => panic!("a definition sharing the depth refuses until it is named, got {other:?}"),
    }
    let doc = step(
        &doc,
        DocEdit::RenameVar {
            var: depth.into(),
            name: Some(n("depth")),
        },
    )
    .doc;
    let doc = step(&doc, k).doc;
    let (out, store) = split_into_store(&doc, cut, "fork6-anon-read-part");
    assert_eq!(out.remainder.var_named("k"), None, "k left");
    let back = inline(&out.remainder, out.instance, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("the round trip inlines: {e}"));
    let (nodes, steps) = composed(&doc, &out, &back);
    same_up_to_ids(
        &doc,
        &crate::fixture::round_trip::flat(&back),
        &nodes,
        &steps,
    )
    .unwrap_or_else(|problems| panic!("inline(split(d)) is d up to ids:\n{problems}"));
}

/// The round-trip comparator is not blind to variables: a document
/// agrees with itself, and not with one whose variable differs by one
/// ulp of value, a distribution, a unit, a name or a definition.
#[test]
fn the_comparator_rejects_each_kind_of_variable_difference() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-comparator"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let doc = declare_as(
        &doc,
        "k",
        VarDecl::defined(Formula::add(named("w"), len(0.001)).expect("lengths add")),
    );
    let (doc, _) = block(doc, 0.0, named("w"));
    let (nodes, steps) = identity(&doc);
    same_up_to_ids(&doc, &doc, &nodes, &steps)
        .unwrap_or_else(|problems| panic!("a document is itself:\n{problems}"));
    let (w, k) = (id(&doc, "w"), id(&doc, "k"));
    let mm = editor_core::UnitSym::from_def(&quantity::MM.def());
    for (what, edit) in [
        (
            "value",
            DocEdit::SetVarValue {
                var: w.into(),
                value: editor_core::FreeValue::Continuous(1.5f64.next_up()),
            },
        ),
        (
            "distribution",
            DocEdit::SetVarDistribution {
                var: w.into(),
                distribution: Some(Distribution::Normal { sigma: 0.001 }),
            },
        ),
        (
            "unit",
            DocEdit::SetVarUnit {
                var: w.into(),
                unit: mm,
            },
        ),
        (
            "name",
            DocEdit::RenameVar {
                var: w.into(),
                name: Some(n("w2")),
            },
        ),
        (
            "definition",
            DocEdit::DefineVar {
                var: k.into(),
                def: VarDecl::defined(Formula::add(named("w"), len(0.002)).expect("lengths add")),
                fresh: Vec::new(),
            },
        ),
    ] {
        let other = step(&doc, edit).doc;
        assert!(
            same_up_to_ids(&doc, &other, &nodes, &steps).is_err(),
            "the comparator missed a {what} difference"
        );
    }
}

/// A name declared in the remainder between the split and the inline
/// is a second variable under the part's name: the inline refuses.
#[test]
fn a_name_redeclared_after_the_split_refuses_the_inline() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-redeclared"), Tol::witness());
    let doc = declare(&doc, "w", 1.5);
    let (doc, cut) = block(doc, 0.0, named("w"));
    let (out, store) = split_into_store(&doc, cut, "fork6-redeclared-part");
    let remainder = declare(&out.remainder, "w", 1.5);
    match inline(&remainder, out.instance, &store, Tol::witness()) {
        Err(InlineError::VarNameConflict { name }) => assert_eq!(name, n("w")),
        other => panic!("expected VarNameConflict on w, got {other:?}"),
    }
}

/// An unread free named variable has no reader to follow and stays in
/// the remainder (VR7); the part does not hold it.
#[test]
fn an_unread_free_variable_stays() {
    let doc = ProfileDoc::empty(DocumentId::derive("fork6-stays"), Tol::witness());
    let doc = declare(&doc, "spare", 2.0);
    let doc = declare(&doc, "w", 1.5);
    let (doc, cut) = block(doc, 0.0, named("w"));
    let (out, _) = split_into_store(&doc, cut, "fork6-stays-part");
    assert_eq!(
        out.remainder.var_named("spare"),
        doc.var_named("spare"),
        "spare stays, same id"
    );
    assert_eq!(
        out.part.var_named("spare"),
        None,
        "the part does not take it"
    );
}

// ---- The review's rows (PR 3's dual review: each pins a mechanism a
// mutant of the shipped suite survived, or a refusal the review drove).

/// The NAMED variables' names, in the order `doc` declares them (the
/// typed values' anonymous variables have none).
fn declared_names(doc: &ProfileDoc) -> Vec<String> {
    doc.var_ids()
        .iter()
        .filter_map(|&var| Some(doc.var_name(var)?.as_str().to_owned()))
        .collect()
}

/// A part that declares `d` and `e` and reads both, published to a
/// store: the part and its reference.
fn part_reading_d_and_e() -> (ProfileDoc, PartStore, editor_core::DocRef) {
    let part = ProfileDoc::empty(DocumentId::derive("intent-vars-3-inline"), Tol::witness());
    let part = declare(&part, "d", 1.0);
    let part = declare(&part, "e", 0.5);
    let (part, _) = block(part, 0.0, named("d"));
    let (part, _) = block(part, 4.0, named("e"));
    let mut store = PartStore::default();
    let part = crate::fixture::assemble_world_copies(part);
    let doc_ref = store.insert(part.clone(), Tol::witness());
    (part, store, doc_ref)
}

/// Every variable the extrudes of `doc` read.
fn extrude_reads(doc: &ProfileDoc) -> BTreeSet<VarId> {
    let mut seen = BTreeSet::new();
    for node in doc.ids() {
        if let Some(Node::Extrude { distance, .. }) = doc.node(node) {
            seen.insert(*distance);
        }
    }
    seen
}

/// The variables a carried variable's definition reads, in `doc`.
fn definition_reads(doc: &ProfileDoc, var: VarId) -> BTreeSet<VarId> {
    let mut reads = Vec::new();
    doc.var(var)
        .and_then(|held| held.def().defined())
        .expect("a defined variable")
        .var_reads(&mut reads);
    reads.into_iter().map(|(read, _)| read).collect()
}

/// Row 12's inline half: every part variable crosses as an id the host
/// mints, never one it already holds, and the carried readers read
/// those ids; the host loads and builds.
#[test]
fn inline_repoints_readers_at_the_hosts_ids() {
    let (part, store, doc_ref) = part_reading_d_and_e();
    let store: Arc<dyn editor_core::PartResolver> = Arc::new(store);
    let host = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-inline-host"),
        Tol::witness(),
    );
    let host = declare(&host, "pad", 1.0);
    let (host, instance) = crate::fixture::insert_pinned(
        host,
        crate::fixture::mated_instance(doc_ref),
        &editor_core::EvalOptions {
            resolver: Some(store.clone()),
            ..editor_core::EvalOptions::default()
        },
    );
    let out = inline(&host, instance, &store, Tol::witness()).expect("the part inlines");
    let (host_d, host_e) = (id(&out.doc, "d"), id(&out.doc, "e"));
    assert_ne!(host_d, id(&part, "d"), "the host mints its own d");
    assert_ne!(host_d, id(&host, "pad"), "d is not the equal-valued pad");
    assert_ne!(host_e, id(&part, "e"), "the host mints its own e");
    assert_eq!(
        extrude_reads(&out.doc),
        BTreeSet::from([host_d, host_e]),
        "every carried reader reads a host id"
    );
    let text = save(&out.doc, Tol::witness()).expect("the host saves");
    assert!(
        load(&text, Tol::witness())
            .expect("and loads")
            .bit_eq(&out.doc)
    );
    assert!(failures(&eval_after(&out.doc, None)).is_empty());
}

/// A host already holding the part's `d` at the same value, bit for
/// bit, is a second variable under the same name: inline refuses
/// rather than merging the two, and names the clash.
#[test]
fn an_equal_valued_name_the_host_holds_refuses() {
    let (part, store, doc_ref) = part_reading_d_and_e();
    let store: Arc<dyn editor_core::PartResolver> = Arc::new(store);
    let host = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-inline-clash"),
        Tol::witness(),
    );
    let host = declare(&host, "d", 1.0);
    assert!(
        host.var(id(&host, "d"))
            .expect("held")
            .bit_eq(part.var(id(&part, "d")).expect("held")),
        "the premise: the two d are bit-equal"
    );
    let (host, instance) = crate::fixture::insert_pinned(
        host,
        crate::fixture::mated_instance(doc_ref),
        &editor_core::EvalOptions {
            resolver: Some(store.clone()),
            ..editor_core::EvalOptions::default()
        },
    );
    match inline(&host, instance, &store, Tol::witness()) {
        Err(InlineError::VarNameConflict { name }) => assert_eq!(name, n("d")),
        other => panic!("expected VarNameConflict on d, got {other:?}"),
    }
}

/// An anonymous variable crosses as the host's own, its value, unit and
/// distribution bit for bit; an anonymous definition reads the carried
/// named variable, not the part's.
#[test]
fn inline_carries_an_anonymous_variable_whole() {
    let part = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-inline-anon"),
        Tol::witness(),
    );
    let part = declare(&part, "d", 1.0);
    let (part, [_, toleranced, _]) = block(part, 0.0, len(0.75));
    let Some(Node::Extrude { distance, .. }) = part.node(toleranced) else {
        unreachable!("block's third node is its extrude")
    };
    let anonymous = *distance;
    let part = step(
        &part,
        DocEdit::SetVarDistribution {
            var: anonymous.into(),
            distribution: Some(Distribution::Normal { sigma: 0.001 }),
        },
    )
    .doc;
    let (part, [_, offset, _]) = block(
        part,
        4.0,
        Formula::add(named("d"), len(0.25)).expect("lengths add"),
    );
    let Some(Node::Extrude { distance, .. }) = part.node(offset) else {
        unreachable!("block's third node is its extrude")
    };
    let defined = *distance;
    let mut store = PartStore::default();
    let part = crate::fixture::assemble_world_copies(part);
    let doc_ref = store.insert(part.clone(), Tol::witness());
    let store: Arc<dyn editor_core::PartResolver> = Arc::new(store);
    let host = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-inline-anon-host"),
        Tol::witness(),
    );
    let (host, instance) = crate::fixture::insert_pinned(
        host,
        crate::fixture::mated_instance(doc_ref),
        &editor_core::EvalOptions {
            resolver: Some(store.clone()),
            ..editor_core::EvalOptions::default()
        },
    );
    let out = inline(&host, instance, &store, Tol::witness()).expect("the part inlines");
    let carried = |old: RecipeNodeId| match out.doc.node(out.node_map[&old]) {
        Some(Node::Extrude { distance, .. }) => *distance,
        other => panic!("the carried extrude, got {other:?}"),
    };
    let (host_toleranced, host_defined) = (carried(toleranced), carried(offset));
    assert_ne!(host_toleranced, anonymous, "a fresh id");
    assert!(
        out.doc
            .var(host_toleranced)
            .expect("held")
            .bit_eq(part.var(anonymous).expect("held")),
        "value, unit and distribution cross bit for bit"
    );
    assert!(
        out.doc
            .var(host_toleranced)
            .and_then(|held| held.free())
            .and_then(|free| free.distribution())
            .is_some(),
        "the distribution is carried"
    );
    let reads = definition_reads(&out.doc, host_defined);
    let part_reads = definition_reads(&part, defined);
    let host_d = id(&out.doc, "d");
    assert!(
        reads.contains(&host_d),
        "the definition reads the carried d"
    );
    let quantity: Vec<_> = reads.iter().copied().filter(|&v| v != host_d).collect();
    assert_eq!(
        quantity.len(),
        1,
        "and its own typed 0.25, a variable (VR6)"
    );
    assert!(
        out.doc.is_typed_value(quantity[0]),
        "carried anonymous: {quantity:?}"
    );
    assert!(
        reads.is_disjoint(&part_reads),
        "and no id of the part's: {reads:?} vs {part_reads:?}"
    );
    assert!(failures(&eval_after(&out.doc, None)).is_empty());
}

/// Split declares in the PARENT's declaration order and inline in the
/// PART's, so each document lists its variables as its author did, not
/// in digest order.
#[test]
fn split_and_inline_declare_in_declaration_order() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-order"), Tol::witness());
    let doc = ["p", "q", "r", "s"]
        .into_iter()
        .fold(doc, |doc, name| declare(&doc, name, 0.25));
    let mut by_digest = doc.var_ids();
    by_digest.sort_unstable_by_key(|id| id.0.digest());
    assert_ne!(
        doc.var_ids(),
        by_digest,
        "the fixture's premise: declaration order is not digest order"
    );
    let sum = ["q", "r", "s"].into_iter().fold(named("p"), |sum, name| {
        Formula::add(sum, named(name)).expect("lengths add")
    });
    let (doc, cut) = block(doc, 0.0, sum);
    let (doc, _) = block(doc, 10.0, len(1.0));
    let out = split(
        &doc,
        &BTreeSet::from(cut),
        DocumentId::derive("intent-vars-3-order-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .expect("the cut alone reads the four");
    assert_eq!(declared_names(&out.part), declared_names(&doc));

    let mut store = PartStore::default();
    let doc_ref = store.insert(out.part.clone(), Tol::witness());
    let host = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-order-host"),
        Tol::witness(),
    );
    let (host, instance) = crate::fixture::insert_pinned(
        host,
        crate::fixture::mated_instance(doc_ref),
        &crate::fixture::resolver::with_resolver(store.clone()),
    );
    let inlined = inline(
        &host,
        instance,
        &(Arc::new(store) as Arc<dyn editor_core::PartResolver>),
        Tol::witness(),
    )
    .expect("the part inlines");
    let mut part_by_digest = out.part.var_ids();
    part_by_digest.sort_unstable_by_key(|id| id.0.digest());
    assert_ne!(out.part.var_ids(), part_by_digest, "the premise again");
    assert_eq!(declared_names(&inlined.doc), declared_names(&out.part));
}

/// A split or an inline across a reader of a DELETED variable refuses
/// at its own door, naming the reader: the document is legal (VR7), and
/// there is no variable to carry.
#[test]
fn a_reader_of_a_deleted_variable_does_not_cross_a_cut() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-dead-cut"), Tol::witness());
    let doc = declare(&doc, "h", 1.5);
    let (doc, cut) = block(doc, 0.0, named("h"));
    let (doc, _) = block(doc, 10.0, len(1.0));
    let h = id(&doc, "h");
    let doc = step(&doc, DocEdit::DeleteVar { var: h.into() }).doc;
    match split(
        &doc,
        &BTreeSet::from(cut),
        DocumentId::derive("intent-vars-3-dead-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    ) {
        Err(e @ SplitError::UnresolvedVarCrossesCut { .. }) => {
            let SplitError::UnresolvedVarCrossesCut { var, node } = &e else {
                unreachable!()
            };
            assert_eq!((var.id(), node.id()), (h, cut[1]));
            let said = e.to_string();
            assert!(
                said.contains("repoint") && !said.contains("defect"),
                "{said}"
            );
        }
        other => panic!("a reader of a deleted variable refuses at the split, got {other:?}"),
    }

    let (part, store, doc_ref) = part_reading_d_and_e();
    let d = id(&part, "d");
    let part = step(&part, DocEdit::DeleteVar { var: d.into() }).doc;
    let mut store = store;
    let part = crate::fixture::assemble_world_copies(part);
    let doc_ref_dead = store.insert(part.clone(), Tol::witness());
    assert_ne!(doc_ref, doc_ref_dead);
    let host = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-dead-host"),
        Tol::witness(),
    );
    // The instance stands nowhere: its part does not evaluate, and the
    // inline refuses before it reads a placement.
    let (host, instance) = insert(host, crate::fixture::mated_instance(doc_ref_dead));
    match inline(
        &host,
        instance,
        &(Arc::new(store) as Arc<dyn editor_core::PartResolver>),
        Tol::witness(),
    ) {
        Err(InlineError::UnresolvedVarCrossesCut { var, node }) => {
            assert_eq!(var.id(), d);
            assert_eq!(part.var_readers(d), vec![node.id()]);
        }
        other => panic!("a reader of a deleted variable refuses at the inline, got {other:?}"),
    }
}

/// Row 2 on the incremental path: an evaluation from the one before
/// the delete serves no stale memo — the reader refuses, and after a
/// re-declare of the name it still reads the dead id.
#[test]
fn a_delete_leaves_its_readers_unresolved_incrementally() {
    let (doc, _, blend) = blended_by_w();
    let first = eval_after(&doc, None);
    assert!(failures(&first).is_empty());
    let w = id(&doc, "w");
    let gone = step(&doc, DocEdit::DeleteVar { var: w.into() }).doc;
    let after = eval_after(&gone, Some(&first));
    match crate::fixture::own_failure(&after, blend) {
        Some(e) => assert!(
            matches!(
                &e.kind,
                NodeErrorKind::Expr { source: EvalError::UnresolvedVar { var }, .. } if *var == w
            ),
            "{e:?}"
        ),
        None => panic!(
            "the blend's reader is unresolved, got {:?}",
            after.stand(blend)
        ),
    }
    let again = declare(&gone, "w", R);
    let redeclared = eval_after(&again, Some(&after));
    assert!(matches!(
        redeclared.usable(blend),
        Err(NodeStanding::Failed { .. })
    ));
}

/// The insert path `Recording::insert` takes lowers the node before it
/// mints, as `apply` does: one id, one document.
#[test]
fn recording_insert_lowers_as_apply_does() {
    let doc = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-recording"),
        Tol::witness(),
    );
    let doc = declare(&doc, "w", 1.0);
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 0.5)],
    );
    let node = Node::Extrude {
        profile: profile.into(),
        distance: named("w"),
        slide: editor_core::straight(),
    };
    let by_apply = step(
        &doc,
        DocEdit::InsertNode {
            node: Box::new(node.clone()),
            fresh: Vec::new(),
        },
    );
    let mut recording = editor_core::Recording::start(&doc, Tol::witness());
    let minted = recording.insert(node).expect("the recording inserts");
    assert_eq!(Some(minted), by_apply.record.minted);
    assert!(recording.doc().bit_eq(&by_apply.doc));
    assert_eq!(
        slot(recording.doc(), minted, SlotId::Distance),
        Formula::var(id(&doc, "w"), Dimension::Length)
    );
}

/// The door refuses an id-authored reader of a variable it cannot
/// answer — a deleted one, or one never minted — at a slot and in a
/// payload, rather than storing a reader `save` would refuse.
#[test]
fn the_door_refuses_a_reader_of_a_dead_or_unminted_variable() {
    let doc = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-dead-door"),
        Tol::witness(),
    );
    let doc = declare(&doc, "w", 1.0);
    let (doc, [_, extrude, _]) = block(doc, 0.0, len(1.0));
    let w = id(&doc, "w");
    let gone = step(&doc, DocEdit::DeleteVar { var: w.into() }).doc;
    for var in [w, VarId::new(0, 12_345)] {
        match try_step(
            &gone,
            DocEdit::SetParam {
                node: extrude,
                slot: SlotId::Distance,
                value: Formula::var(var, Dimension::Length).into(),
                fresh: Vec::new(),
            },
        ) {
            Err(EditError::SlotUnresolvedVar {
                var: said,
                node,
                slot,
            }) => {
                assert_eq!(
                    (said.id(), node.id(), slot),
                    (var, extrude, SlotId::Distance)
                );
            }
            other => panic!("a slot reader of {var:?} refuses, got {other:?}"),
        }
        match try_step(
            &gone,
            DocEdit::InsertNode {
                node: Box::new(Node::Assertion(editor_core::Claim::Value {
                    value: Formula::var(var, Dimension::Length),
                    bound: len(0.0),
                    relation: editor_core::AssertionRelation::AtLeast,
                })),
                fresh: Vec::new(),
            },
        ) {
            Err(EditError::PayloadUnresolvedVar { var: said, .. }) => assert_eq!(said.id(), var),
            other => panic!("a payload reader of {var:?} refuses, got {other:?}"),
        }
    }
}

/// An assertion's content key reads its value as a slot's does, by its
/// bits at the run's scalar: two assertions over two variables of one
/// value share a key at `f64`, and a seed on one moves that one's key
/// alone, so a seeded pass serves no memo of the other.
#[test]
fn the_assertion_key_reads_the_value_at_the_runs_scalar() {
    let doc = ProfileDoc::empty(
        DocumentId::derive("intent-vars-3-measure-key"),
        Tol::witness(),
    );
    let doc = declare(&declare(&doc, "a", 0.25), "b", 0.25);
    let assertion = |name| {
        Node::Assertion(editor_core::Claim::Value {
            value: named(name),
            bound: len(0.0),
            relation: editor_core::AssertionRelation::AtLeast,
        })
    };
    let (doc, on_a) = insert(doc, assertion("a"));
    let (doc, on_b) = insert(doc, assertion("b"));
    let evaluation = eval_after(&doc, None);
    let key = |node| {
        evaluation
            .value(node)
            .unwrap_or_else(|| panic!("the assertion evaluates: {:?}", evaluation.stand(node)))
            .content_key
    };
    assert_eq!(key(on_a), key(on_b), "equal values, equal content");
    let seeded = editor_core::test_support::evaluate_bound::<geom_core::Dual64>(
        &doc,
        None,
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions {
            seeding: doc
                .var_named("a")
                .map_or_else(editor_core::Seeding::default, editor_core::Seeding::one),
            ..editor_core::EvalOptions::default()
        },
        Tol::witness(),
    );
    let seeded_key = |node| seeded.value(node).expect("evaluates").content_key;
    assert_ne!(
        seeded_key(on_a),
        seeded_key(on_b),
        "a seed on `a` moves its reader's key alone"
    );
}

/// A refusal naming a variable, spoken again from a later version of
/// the document, says the name that version holds — as it already said
/// a relabelled node's label.
#[test]
fn a_respoken_refusal_says_the_variables_new_name() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-respoken"), Tol::witness());
    let doc = step(
        &doc,
        DocEdit::DeclareVar {
            name: n("ang_old"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Angle, 0.5)),
        },
    )
    .doc;
    let (doc, _, blend) = filleted(doc, 0.0, len(R));
    let refused = try_step(
        &doc,
        DocEdit::SetParam {
            node: blend,
            slot: SlotId::Radius,
            value: Formula::var(id(&doc, "ang_old"), Dimension::Length).into(),
            fresh: Vec::new(),
        },
    )
    .expect_err("a reader at the wrong kind refuses");
    assert!(
        matches!(refused, EditError::SlotVarKind { .. }),
        "{refused:?}"
    );
    let later = step(
        &doc,
        DocEdit::RenameVar {
            var: n("ang_old").into(),
            name: Some(n("ang_new")),
        },
    )
    .doc;
    let later = step(
        &later,
        DocEdit::SetLabel {
            node: blend,
            label: Some(editor_core::Label::new("blend").expect("a label")),
        },
    )
    .doc;
    let said = refused.respoken(&later).to_string();
    assert!(
        said.contains("\"blend\""),
        "the node is spoken again: {said}"
    );
    assert!(
        said.contains("ang_new") && !said.contains("ang_old"),
        "the variable is spoken again: {said}"
    );
}

/// An analyzed box taken before a rename compares equal after it, and a
/// lane run over the renamed document speaks the name it holds — the
/// box's own spoken forms are not what the refusal says.
#[test]
fn a_box_from_before_a_rename_speaks_the_new_name() {
    let doc = ProfileDoc::empty(DocumentId::derive("intent-vars-3-box-name"), Tol::witness());
    let doc = declare(&doc, "w", 1.0);
    let (doc, _) = block(doc, 0.0, named("w"));
    let doc = step(
        &doc,
        DocEdit::SetVarDistribution {
            var: n("w").into(),
            distribution: Some(Distribution::Band {
                lo: -0.01,
                hi: 0.01,
            }),
        },
    )
    .doc;
    let policy = AnalysisPolicy::default();
    let before = analyzed_box(&doc, &policy);
    let renamed = step(
        &doc,
        DocEdit::RenameVar {
            var: n("w").into(),
            name: Some(n("v")),
        },
    )
    .doc;
    assert_eq!(
        before,
        analyzed_box(&renamed, &policy),
        "a rename moves no axis"
    );
    let refused = editor_core::mc::monte_carlo(
        &renamed,
        &before,
        &editor_core::mc::McConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect_err("a band has no measure to sample");
    let said = refused.to_string();
    assert!(
        said.contains("parameter v ") && !said.contains("parameter w "),
        "{said}"
    );
}
