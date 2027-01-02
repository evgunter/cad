//! **A node's result at the symbolic scalar is a function of its key**,
//! on a document whose replays run the retry ladder and on one whose
//! constructors register identities.
//!
//! The rows replay a document's leaves as the driver does, each in a
//! session of its own on one drive's table, and read every node's
//! result: its verdict rows, escalations and marks, and what it left in
//! the symbolic session (`NodeValue::sym`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::m10_8_r2_probes_interval::{pad_first_leg_by_angle, splitting_scale};
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{
    DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS, DriveConfig, ParamBoxVerdict, drive,
};
use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, Evaluation, NodeStanding, ProfileDoc, Stand};
use geom_core::sym::{DriveMemo, with_session_memo_retry};
use geom_core::{Interval, Sym, SymBudget, SymCounts, SymRetry, SymRules, Tol};

fn budget() -> SymBudget {
    SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    }
}

/// The term budget the RETRYING fixture runs at. With the normal form
/// in lowest terms (`work/sym/the-mitres-feet-distance-freezes-at-sym.md`)
/// the pad freezes nothing the ladder takes at the drive's default, so
/// the rows that need a retry read it where its forms still outgrow the
/// budget: 64 terms. A drive splits it from [`splitting_scale`] on.
const RETRY_TERMS: usize = 64;

fn retry_budget() -> SymBudget {
    SymBudget {
        max_terms: RETRY_TERMS,
        ..budget()
    }
}

/// A document whose replays close decisions on the retry ladder: R2's
/// rounded pad with its first leg spelled as an angle, at `scale`, read
/// at [`RETRY_TERMS`]: there its forms outgrow the budget and the
/// ladder's kept-atom attempt decides some of them. (At the drive's
/// default budget, in lowest terms, nothing of the pad retries.)
fn retrying(scale: f64, tol: Tol) -> ProfileDoc {
    pad_first_leg_by_angle(scale, tol).0
}

/// A document with neither family, part nor product gather: R2's
/// filleted bracket, at ten ε.
fn bracket(tol: Tol) -> ProfileDoc {
    crate::m10_7_r2_probes_interval::bracket(1.0e1 * tol.eps(), tol).0
}

/// A document whose constructors register identities: the two-hole
/// plate, whose arcs register their endpoint and radial facts.
fn registering(tol: Tol) -> ProfileDoc {
    crate::m10_7_plate::plate(5.0e-5, 1.0e-5, tol).0
}

/// The document's box and, for each axis that varies, its two halves:
/// a node that does not read an axis has one key in both.
fn boxes(doc: &ProfileDoc) -> Vec<ParamBox> {
    let root = ParamBox::of(&analyzed_box(doc, &AnalysisPolicy::default()));
    let halves = root.varying().flat_map(|(var, lo, hi)| {
        let mid = 0.5 * (lo + hi);
        [(lo, mid), (mid, hi)].map(|(lo, hi)| {
            let mut axes = root.axes().clone();
            axes.insert(var, BoxAxis::Varying { lo, hi });
            ParamBox::from_axes(axes)
        })
    });
    core::iter::once(root.clone()).chain(halves).collect()
}

/// One leaf replayed on the drive's table, as `drive::classify` does.
fn leaf(
    doc: &ProfileDoc,
    box_: &ParamBox,
    table: &Arc<DriveMemo>,
    budget: SymBudget,
    tol: Tol,
) -> (Evaluation<Sym<Interval>>, SymCounts) {
    let opts = EvalOptions {
        param_box: Some(Arc::new(box_.clone())),
        ..EvalOptions::default()
    };
    with_session_memo_retry(
        budget,
        SymRules::shipped(),
        SymRetry::kept_atom(),
        table,
        || evaluate(doc, None, &CancelToken::new(), &opts, tol),
    )
}

/// What a row reads off a document's replays.
#[derive(Debug, Default)]
struct Read {
    /// Under each (node, content key, naming key), every distinct
    /// result text.
    results: BTreeMap<String, BTreeSet<String>>,
    /// Results read under a key already seen.
    repeats: usize,
    retried: u64,
    registrations: usize,
    /// Per leaf: the session's counts, and the sum of its nodes'
    /// records.
    receipts: Vec<(SymCounts, SymCounts)>,
}

fn read(doc: &ProfileDoc, tol: Tol) -> Read {
    read_at(doc, budget(), tol)
}

fn read_at(doc: &ProfileDoc, budget: SymBudget, tol: Tol) -> Read {
    let table = Arc::new(DriveMemo::new(budget, SymRules::shipped()));
    let mut out = Read::default();
    for box_ in boxes(doc) {
        let (ev, session) = leaf(doc, &box_, &table, budget, tol);
        let mut nodes = SymCounts::default();
        for id in &ev.order {
            let record = match ev.stand(*id) {
                // A value, or a family that is no one value, keyed and
                // recorded as a value is.
                Ok(s) => {
                    let key = format!("{id:?} {:?} {:?}", s.content_key(), s.naming_key());
                    let text = format!(
                        "{:?} | {:?} | {:?} | {:?}",
                        s.verdicts(),
                        s.escalations(),
                        s.marks(),
                        s.sym()
                    );
                    let seen = out.results.entry(key).or_default();
                    out.repeats += usize::from(!seen.is_empty());
                    seen.insert(text);
                    s.sym()
                }
                Err(NodeStanding::Failed { .. }) => {
                    &crate::fixture::own_failure(&ev, *id)
                        .expect("a failed node's own error")
                        .sym
                }
                Err(_) => continue,
            };
            nodes.absorb(record.counts());
            out.retried += record.counts().retried;
            out.registrations += record.registrations();
        }
        out.receipts.push((
            SymCounts {
                frozen: 0,
                ..session
            },
            nodes,
        ));
    }
    out
}

fn assert_one_result_per_key(label: &str, read: &Read) {
    assert!(
        read.repeats > 0,
        "{label}: no node repeats a key across the leaves"
    );
    for (key, results) in &read.results {
        assert_eq!(
            results.len(),
            1,
            "{label}: node {key} has {} results under one key",
            results.len()
        );
    }
}

/// **One key, one result across leaves, where the retry ladder runs.**
/// Every node of the pad that has one content key in two leaves
/// has one result in them: the same verdict rows, escalations and
/// marks, and the same symbolic record, its retried decisions among
/// them.
///
/// What it cannot see: every leaf runs its nodes in one order, so a
/// dependence of a node on an earlier node of the SAME leaf (a shared
/// retry guard) gives every leaf the same wrong record. That is the
/// tier's row, `a_nodes_answer_..::the_retry_guard_counts_a_nodes_own_forms`.
#[test]
fn one_key_one_result_across_leaves_in_a_drive_that_retries() {
    let tol = Tol::witness();
    let read = read_at(&retrying(1.0e1 * tol.eps(), tol), retry_budget(), tol);
    println!(
        "retrying: {} keys, {} repeats, retried {}, registrations {}",
        read.results.len(),
        read.repeats,
        read.retried,
        read.registrations
    );
    assert!(
        read.retried > 0,
        "premise: the fixture's replays retry; re-cut the fixture if they stop"
    );
    assert_one_result_per_key("retrying", &read);
}

/// **One key, one result across leaves, where identities are
/// registered**: the plate.
///
/// What it cannot see, for the reason above: a registry shared by the
/// nodes of one leaf. That is the tier's row,
/// `a_nodes_answer_..::a_registration_is_not_read_by_a_node_it_does_not_feed`.
#[test]
fn one_key_one_result_across_leaves_in_a_drive_that_registers() {
    let tol = Tol::witness();
    let read = read(&registering(tol), tol);
    println!(
        "registering: {} keys, {} repeats, retried {}, registrations {}",
        read.results.len(),
        read.repeats,
        read.retried,
        read.registrations
    );
    assert!(read.registrations > 0, "a constructor registered");
    assert_one_result_per_key("registering", &read);
}

/// **A leaf's receipt is the sum of its nodes' records** on two
/// documents with no family, no part and no product gather: nothing
/// there is decided at a symbolic scalar outside a node's scope. The
/// rows below read a family, a part and the product.
///
/// Mutant: a node's record that drops its counts leaves the sum short.
#[test]
fn a_plain_documents_receipt_is_the_sum_of_its_nodes_records() {
    let tol = Tol::witness();
    for (label, doc) in [("bracket", bracket(tol)), ("registering", registering(tol))] {
        for (i, (session, nodes)) in read(&doc, tol).receipts.iter().enumerate() {
            assert!(session.decisions() > 0, "{label} leaf {i} decided");
            assert_eq!(session, nodes, "{label} leaf {i}");
        }
    }
}

fn driven(
    doc: &ProfileDoc,
    (max_leaves, max_terms): (usize, usize),
    parallel: bool,
    memo: editor_core::MemoDial,
    tol: Tol,
) -> ParamBoxVerdict {
    drive(
        doc,
        &analyzed_box(doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves,
            parallel,
            memo,
            symbolic: editor_core::drive::SymbolicDials {
                max_terms,
                ..editor_core::drive::SymbolicDials::default()
            },
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        tol,
    )
    .expect("the document drives")
}

/// **One thread against many, and the drive's table serving against
/// not**: the verdict, every leaf with its receipt, and the serialized
/// drive are the same, on the retrying document and the registering
/// one.
///
/// What it cannot see: a leaf handed another leaf's box-dependent
/// forms where the documents' leaves take the same arms. That is the
/// tier's row, `a_drives_table_..::a_leafs_early_forms_are_its_boxs`.
#[test]
fn two_drives_are_the_same_on_one_thread_or_many_and_with_the_table_or_without() {
    let tol = Tol::witness();
    // The pad past the box it certifies whole, so the drive splits; its
    // leaves are the costliest here, so three of them.
    for (label, doc, max_leaves) in [
        (
            "retrying",
            retrying(splitting_scale(tol), tol),
            (3, RETRY_TERMS),
        ),
        ("registering", registering(tol), (8, DEFAULT_SYM_MAX_TERMS)),
    ] {
        let reference = driven(&doc, max_leaves, false, editor_core::MemoDial::Table, tol);
        assert!(
            reference.certified().len() + reference.refused().len() > 1,
            "premise: the {label} drive splits (re-cut it where the read door certifies it whole)"
        );
        assert!(
            label != "retrying" || reference.decisions().retried > 0,
            "premise: the retrying drive retries; re-cut the fixture if it stops"
        );
        for (parallel, memo) in [
            (true, editor_core::MemoDial::Table),
            (false, editor_core::MemoDial::Off),
            (true, editor_core::MemoDial::Off),
        ] {
            let other = driven(&doc, max_leaves, parallel, memo, tol);
            let what = format!("{label}: parallel {parallel}, {memo:?}");
            assert_eq!(reference.serialize(), other.serialize(), "{what}");
            assert_eq!(reference.certified(), other.certified(), "{what}");
            assert_eq!(reference.refused(), other.refused(), "{what}");
        }
    }
}

// ----- every decision of a leaf is on a record a reader receives -----

/// The whole of a leaf's receipt as the evaluation carries it: its
/// nodes' records and its parts' runs'.
fn carried(ev: &Evaluation<Sym<Interval>>) -> (SymCounts, usize) {
    let mut sum = SymCounts::default();
    let mut registrations = 0;
    for id in &ev.order {
        let record = match ev.stand(*id) {
            Ok(s) => s.sym(),
            Err(NodeStanding::Failed { .. }) => {
                &crate::fixture::own_failure(ev, *id)
                    .expect("a failed node's own error")
                    .sym
            }
            Err(_) => continue,
        };
        sum.absorb(record.counts());
        registrations += record.registrations();
    }
    for (_, part) in &ev.parts_sym {
        sum.absorb(part.counts());
    }
    (sum, registrations)
}

fn one_leaf(
    doc: &ProfileDoc,
    resolver: Option<Arc<dyn editor_core::PartResolver>>,
    prior: Option<&Evaluation<Sym<Interval>>>,
    table: &Arc<DriveMemo>,
    tol: Tol,
) -> (Evaluation<Sym<Interval>>, SymCounts) {
    let root = ParamBox::of(&analyzed_box(doc, &AnalysisPolicy::default()));
    let opts = EvalOptions {
        param_box: Some(Arc::new(root)),
        resolver,
        ..EvalOptions::default()
    };
    let (ev, session) = with_session_memo_retry(
        budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        table,
        || evaluate(doc, prior, &CancelToken::new(), &opts, tol),
    );
    (
        ev,
        SymCounts {
            frozen: 0,
            ..session
        },
    )
}

fn table() -> Arc<DriveMemo> {
    Arc::new(DriveMemo::new(budget(), SymRules::shipped()))
}

/// **A family's value carries its members' records.** The plate with a
/// row of three copies of its first hole: the family's record holds
/// what its three members decided and registered, and the leaf's
/// receipt is the sum over its nodes.
///
/// Mutant: a family value built with an empty record leaves the
/// receipt short by the members' decisions.
#[test]
fn a_familys_value_carries_its_members_records() {
    let tol = Tol::witness();
    let p = crate::m10_7_plate::plate_with_holes(5.0e-5, 1.0e-5, tol);
    let (doc, _k, row) = crate::fixture::row(
        p.doc,
        p.holes[0],
        ("k", 3),
        editor_core::TargetAxis::Y,
        5.0e-3,
    );
    let (ev, session) = one_leaf(&doc, None, None, &table(), tol);
    let Ok(Stand::Family(family)) = ev.stand(row) else {
        panic!("the row builds");
    };
    let members = &family.members;
    let mut of_members = SymCounts::default();
    let mut identities = 0;
    for (_, member) in &members.members {
        of_members.absorb(member.sym.counts());
        identities += member.sym.registrations();
    }
    assert!(of_members.decisions() > 0, "the members decided");
    let whole = family.sym.counts();
    assert!(
        whole.symbolic >= of_members.symbolic && whole.numeric >= of_members.numeric,
        "the family's record holds its members' decisions: {whole:?} against {of_members:?}"
    );
    assert_eq!(
        family.sym.registrations(),
        identities,
        "and their identities"
    );
    assert_eq!(session, carried(&ev).0, "the receipt is the sum");
}

#[derive(Debug)]
struct OneDoc(ProfileDoc);

impl editor_core::PartResolver for OneDoc {
    fn resolve(
        &self,
        _doc_ref: &editor_core::DocRef,
        _tol: Tol,
    ) -> Result<ProfileDoc, editor_core::ResolveFailure> {
        Ok(self.0.clone())
    }
}

/// A cylinder: a circle of radius 1 extruded 1, placed in the world.
fn cylinder(label: &str, tol: Tol) -> ProfileDoc {
    use editor_core::{LoopProgram, Node, ProfileProgram};
    let doc = ProfileDoc::empty(editor_core::DocumentId::derive(label), tol);
    let (doc, profile) = crate::fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [crate::fixture::len(0.0), crate::fixture::len(0.0)].into(),
                    radius: crate::fixture::len(1.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, body) = crate::fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: crate::fixture::len(1.0),
            slide: editor_core::straight(),
        },
    );
    crate::fixture::place(doc, body).0
}

/// The cylinder instanced once, in a document named `assembly`.
fn instancing(
    part: &ProfileDoc,
    assembly: &str,
    tol: Tol,
) -> (ProfileDoc, editor_core::RecipeNodeId) {
    let pin = editor_core::content_pin(part, tol).expect("the pin computes");
    let doc_ref = editor_core::DocRef { id: part.id(), pin };
    let doc = ProfileDoc::empty(editor_core::DocumentId::derive(assembly), tol);
    let (doc, instance) = crate::fixture::insert(doc, crate::fixture::mated_instance(doc_ref));
    (crate::fixture::assemble_world_copies(doc), instance)
}

/// **A part's run is counted once, as the part's, and its identities
/// reach the node that instantiates it.** The cylinder as a part: the
/// leaf's receipt is its nodes' records and its parts', and the
/// instance node's record holds the identities the part's extrude
/// registered.
///
/// Mutant: a part's run in no scope of its own leaves its decisions at
/// the root, on no record; an instance node that does not gather the
/// row's record carries no identity.
#[test]
fn a_parts_run_is_the_parts_and_its_identities_reach_its_instance() {
    let tol = Tol::witness();
    let part = cylinder("session-state-part", tol);
    let (own, own_session) = one_leaf(&part, None, None, &table(), tol);
    let (own_sum, own_registrations) = carried(&own);
    assert_eq!(own_session, own_sum, "as its own document");
    assert!(own_registrations > 0, "the cylinder's extrude registers");

    let (doc, instance) = instancing(&part, "session-state-assembly", tol);
    let (ev, session) = one_leaf(&doc, Some(Arc::new(OneDoc(part))), None, &table(), tol);
    assert_eq!(ev.parts_sym.len(), 1, "one part run");
    assert!(
        ev.parts_sym[0].1.counts().decisions() > 0,
        "the part decided"
    );
    let Ok(placed) = ev.usable(instance) else {
        panic!("the instance builds");
    };
    assert_eq!(
        placed.sym.registrations(),
        ev.parts_sym[0].1.registrations(),
        "the instance node's record holds the part's identities"
    );
    assert_eq!(session, carried(&ev).0, "the receipt is nodes and parts");
}

/// **A part's run is a function of the part**: instanced from two
/// documents, in leaves of two drives, the part's record is the same,
/// whatever the instancing document is.
///
/// **A floor, not a pin of the claim.** A part runs before any node of
/// the instancing document, so there is nothing of that document for
/// its run to inherit, and no mutant is planted for the claim itself:
/// a scope is opened over the records it is handed and nothing else,
/// so no line hands a part's run the instancing document's registry.
/// The floor fails if the part's run is in no scope of its own.
#[test]
fn a_parts_run_is_the_same_in_two_instancing_documents() {
    let tol = Tol::witness();
    let part = cylinder("session-state-part", tol);
    let record_in = |assembly: &str| {
        let (doc, _) = instancing(&part, assembly, tol);
        let (ev, _) = one_leaf(
            &doc,
            Some(Arc::new(OneDoc(part.clone()))),
            None,
            &table(),
            tol,
        );
        let counts = ev.parts_sym[0].1.counts();
        assert!(
            counts.decisions() > 0,
            "the part's run decided, in a scope of its own"
        );
        counts
    };
    assert_eq!(
        record_in("session-state-first"),
        record_in("session-state-second")
    );
}

/// **The product's gather is the product's.** The gather runs after
/// the nodes; what it decides is on the product, and the session's
/// counts are the nodes', the parts' and the product's.
///
/// Mutant: a gather in no scope of its own decides at the root, and
/// the product's record is empty.
#[test]
fn the_products_gather_is_on_the_product() {
    let tol = Tol::witness();
    let part = cylinder("session-state-part", tol);
    let (doc, _) = instancing(&part, "session-state-product", tol);
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    let opts = EvalOptions {
        param_box: Some(Arc::new(root)),
        resolver: Some(Arc::new(OneDoc(part))),
        ..EvalOptions::default()
    };
    let ((ev, product), session) = with_session_memo_retry(
        budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        &table(),
        || {
            let ev: Evaluation<Sym<Interval>> =
                evaluate(&doc, None, &CancelToken::new(), &opts, tol);
            let product = editor_core::product::product_recorded(&doc, &ev, tol);
            (ev, product)
        },
    );
    let product = product.expect("the product gathers");
    assert!(product.sym.counts().decisions() > 0, "the gather decided");
    let mut sum = carried(&ev).0;
    sum.absorb(product.sym.counts());
    assert_eq!(
        SymCounts {
            frozen: 0,
            ..session
        },
        sum,
        "nodes, parts and the product"
    );
}

/// **A prior built under another table is not read.** The plate's root
/// leaf evaluated in a session on no drive's table, then handed as the
/// prior to a leaf on a drive's table: nothing is reused, and the leaf
/// decides what it decides with no prior.
///
/// Mutant: a prior read whatever table built it hands the leaf values
/// whose nodes its table does not hold; every node is reused and the
/// leaf decides nothing.
#[test]
fn a_prior_built_under_another_table_is_not_read() {
    let tol = Tol::witness();
    let doc = registering(tol);
    let (prior, alone) = one_leaf(&doc, None, None, &table(), tol);
    let (ev, session) = one_leaf(&doc, None, Some(&prior), &table(), tol);
    assert_eq!(ev.reused, 0, "nothing of the foreign prior is reused");
    assert_eq!(
        ev.prior_refused,
        Some(editor_core::PriorRefusal::Table),
        "and the run says why"
    );
    assert_eq!(session, alone, "the leaf decides as it does with no prior");
    // Another leaf of the SAME table is another session, and its prior
    // is read.
    let shared = table();
    let (first, _) = one_leaf(&doc, None, None, &shared, tol);
    let (second, _) = one_leaf(&doc, None, Some(&first), &shared, tol);
    assert!(
        second.reused > 0,
        "a prior of the same drive's table is read"
    );
}

/// A family of three cylinders: a circle extruded `1 + k/2`, under the
/// index `k`. Each member is an extrude of its own, and registers.
fn family_of_cylinders(tol: Tol) -> (ProfileDoc, editor_core::RecipeNodeId) {
    use editor_core::{Formula, LoopProgram, Node, ProfileProgram};
    let doc = ProfileDoc::empty(editor_core::DocumentId::derive("session-state-family"), tol);
    let (doc, k) = crate::fixture::index(doc, "k", 3);
    let (doc, profile) = crate::fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [crate::fixture::len(0.0), crate::fixture::len(0.0)].into(),
                    radius: crate::fixture::len(1.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let grown =
        Formula::mul(crate::fixture::scalar_of(k), crate::fixture::len(0.5)).expect("a length");
    let distance = Formula::add(crate::fixture::len(1.0), grown).expect("a length");
    let (doc, family) = crate::fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance,
            slide: editor_core::straight(),
        },
    );
    // The binder yields the extrude: a binder that yields nothing is
    // refused, and its node builds no members.
    (crate::fixture::yielded(doc, family), family)
}

/// **A family whose members register carries their identities.** Three
/// extruded cylinders under one index: each member's extrude registers,
/// and the family's record holds all of them, in member order.
///
/// Mutant: a family value built with an empty record carries none.
#[test]
fn a_family_whose_members_register_carries_their_identities() {
    let tol = Tol::witness();
    let (doc, family) = family_of_cylinders(tol);
    let (ev, session) = one_leaf(&doc, None, None, &table(), tol);
    let Ok(Stand::Family(value)) = ev.stand(family) else {
        panic!("the family builds: {:?}", ev.stand(family).map(|_| ()));
    };
    let members = &value.members;
    let of_members: usize = members
        .members
        .iter()
        .map(|(_, member)| member.sym.registrations())
        .sum();
    assert!(of_members > 0, "the members registered");
    assert_eq!(
        value.sym.registrations(),
        of_members,
        "the family holds them all"
    );
    assert_eq!(session, carried(&ev).0, "the receipt is the sum");
}

/// **A node reads the records of what its reads see.** Over the family
/// of three registering cylinders: a placement of member 1 alone reads
/// that member's identities and no other member's; a union that splices
/// the family in whole reads every member's. Each reads the profile's
/// too, which the members were built over, and reads it once.
///
/// Mutant: a scope fed from the results map, where the family's entry
/// stands for every read of it, hands the member's reader all three
/// members' identities.
#[test]
fn a_reader_of_a_member_reads_that_members_record_and_a_reader_of_the_family_all() {
    let tol = Tol::witness();
    let (doc, family) = family_of_cylinders(tol);
    let (doc, one) = crate::fixture::member(doc, family, 1);
    let (doc, all) = crate::fixture::union_of_families(doc, &[family]);
    let (ev, _) = one_leaf(&doc, None, None, &table(), tol);
    let Ok(Stand::Family(value)) = ev.stand(family) else {
        panic!("the family builds");
    };
    let members = &value.members;
    let of: Vec<usize> = members
        .members
        .iter()
        .map(|(_, member)| member.sym.registrations())
        .collect();
    assert!(of.iter().all(|&n| n > 0), "each member registered: {of:?}");
    let read = |id| match (ev.stand(id), crate::fixture::own_failure(&ev, id)) {
        (Ok(Stand::Value(v)), _) => v.sym.read(),
        (_, Some(e)) => e.sym.read(),
        _ => panic!("the reader ran"),
    };
    // What each member was itself built over: the profile's record,
    // one record however many members read it.
    let profile = members.members[1].1.sym.read();
    assert!(profile > 0, "the profile registered");
    assert_eq!(
        read(one),
        profile + of[1],
        "the member's reader reads the member, and what the member read"
    );
    assert_eq!(
        read(all),
        profile + of.iter().sum::<usize>(),
        "the family's reader reads every member, and what they read once"
    );
}

/// **Two instances of one part in one document read one run.** The
/// part is built once in the replay, and both instance nodes carry the
/// identities of that one run, whatever each is mated to.
///
/// Mutant: a part run counted at each instance doubles the part's
/// decisions in the receipt.
#[test]
fn two_instances_of_one_part_read_one_run() {
    let tol = Tol::witness();
    let part = cylinder("session-state-part", tol);
    let pin = editor_core::content_pin(&part, tol).expect("the pin computes");
    let doc_ref = editor_core::DocRef { id: part.id(), pin };
    let doc = ProfileDoc::empty(editor_core::DocumentId::derive("session-state-two"), tol);
    let (doc, first) = crate::fixture::insert(doc, crate::fixture::mated_instance(doc_ref));
    let (doc, second) = crate::fixture::insert(doc, crate::fixture::mated_instance(doc_ref));
    let doc = crate::fixture::assemble_world_copies(doc);
    let (ev, session) = one_leaf(&doc, Some(Arc::new(OneDoc(part))), None, &table(), tol);
    assert_eq!(ev.parts_sym.len(), 1, "one part run for two instances");
    let identities = |id| match ev.usable(id) {
        Ok(v) => v.sym.registrations(),
        _ => panic!("the instance builds"),
    };
    assert!(
        identities(first) > 0,
        "the instance carries the part's identities"
    );
    assert_eq!(
        identities(first),
        identities(second),
        "both read the one run"
    );
    assert_eq!(session, carried(&ev).0, "the part is counted once");
}

/// **A family that takes one member from an earlier leaf carries the
/// same record as one that builds every member** (a reviewer's row). A
/// row of three copies of the plate's first hole slid `scalar(k)·pitch`,
/// `pitch` toleranced: copy 0 slides `0·pitch`, the same number over
/// every box of `pitch`, and the others' move with the box. The half
/// box is evaluated from the root leaf as its prior, on one table, and
/// from nothing.
///
/// Mutant: a family's record that holds only the members that ran is
/// short by the served member's decisions (`eval_node` not carrying a
/// reused step's held record).
#[test]
fn a_family_with_a_member_taken_from_an_earlier_leaf_carries_that_members_record() {
    use editor_core::{Dimension, Distribution, DocEdit, Formula, FreeVar, UnitSym, VarName};
    let tol = Tol::witness();
    let p = crate::m10_7_plate::plate_with_holes(5.0e-5, 1.0e-5, tol);
    let doc = crate::fixture::step(
        p.doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("pitch"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 5.0e-3,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -5.0e-5,
                    hi: 5.0e-5,
                }),
            }),
        },
    )
    .0;
    let pitch = doc.var_named("pitch").expect("pitch is declared");
    let (doc, k) = crate::fixture::index(doc, "k", 3);
    let slide = Formula::mul(
        crate::fixture::scalar_of(k),
        Formula::named(VarName::from_static("pitch"), Dimension::Length),
    )
    .expect("a length");
    let (doc, row) = crate::fixture::family_of(
        doc,
        p.holes[0],
        vec![(editor_core::Coord::slide(editor_core::TargetAxis::Y), slide)],
    );
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    let (lo, hi) = root
        .varying()
        .find(|(var, _, _)| *var == pitch)
        .map(|(_, lo, hi)| (lo, hi))
        .expect("pitch varies");
    let mut axes = root.axes().clone();
    axes.insert(
        pitch,
        BoxAxis::Varying {
            lo,
            hi: 0.5 * (lo + hi),
        },
    );
    let half = ParamBox::from_axes(axes);
    let over = |box_: &ParamBox, prior: Option<&Evaluation<Sym<Interval>>>, table| {
        let opts = EvalOptions {
            param_box: Some(Arc::new(box_.clone())),
            ..EvalOptions::default()
        };
        with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            table,
            || evaluate::<Sym<Interval>>(&doc, prior, &CancelToken::new(), &opts, tol),
        )
        .0
    };
    let shared = table();
    let parent = over(&root, None, &shared);
    let served = over(&half, Some(&parent), &shared);
    let fresh = over(&half, None, &table());
    let members = |ev: &Evaluation<Sym<Interval>>| {
        ev.stand(row)
            .ok()
            .and_then(Stand::family)
            .map(|family| Arc::clone(&family.members))
            .expect("the row is a family")
    };
    let taken: Vec<bool> = members(&served)
        .members
        .iter()
        .zip(&members(&parent).members)
        .map(|((_, now), (_, then))| Arc::ptr_eq(&now.sym, &then.sym))
        .collect();
    assert!(
        taken.iter().any(|t| *t) && !taken.iter().all(|t| *t),
        "some members are taken and some rebuilt: {taken:?}"
    );
    let record = |ev: &Evaluation<Sym<Interval>>| {
        let Ok(Stand::Family(v)) = ev.stand(row) else {
            panic!("the row built: {:?}", ev.stand(row).map(|_| ()))
        };
        (v.sym.counts(), v.sym.registrations(), v.sym.read())
    };
    assert!(record(&fresh).0.decisions() > 0, "the family decided");
    assert_eq!(
        record(&served),
        record(&fresh),
        "the family's record is the same served or built"
    );
}

/// **A drive counts a part's run once, however many leaves run it.**
/// A slab whose depth is toleranced, with the cylinder instanced beside
/// it, over the two halves of its depth: each leaf runs the part, and
/// a part takes no arguments, so both run it alike. What the drive's
/// total gains from the second leaf is then exactly what the slab
/// alone gains from it: the extrude's result under its new key, and no
/// second count of the part.
///
/// Mutant: a part's run counted per leaf (`Total` summing
/// `Rests::parts` as it sums a refusal before its keys) adds the
/// part's decisions again for the second leaf.
#[test]
fn a_drive_counts_a_parts_run_once_over_its_leaves() {
    let tol = Tol::witness();
    let part = cylinder("session-state-part", tol);
    let pin = editor_core::content_pin(&part, tol).expect("the pin computes");
    let doc_ref = editor_core::DocRef { id: part.id(), pin };
    let host = crate::m10_3_driver_interval::slab(1.0, 0.25);
    let (instancing, _) =
        crate::fixture::insert(host.clone(), crate::fixture::mated_instance(doc_ref));
    let instancing = crate::fixture::assemble_world_copies(instancing);
    let halves: Vec<ParamBox> = boxes(&host).into_iter().skip(1).collect();
    assert_eq!(halves.len(), 2, "premise: the slab varies its depth alone");
    let resolver: Arc<dyn editor_core::PartResolver> = Arc::new(OneDoc(part));

    // Each leaf runs the one part, and its receipt holds that run.
    let table = table();
    let runs: Vec<SymCounts> = halves
        .iter()
        .map(|box_| {
            let opts = EvalOptions {
                param_box: Some(Arc::new(box_.clone())),
                resolver: Some(Arc::clone(&resolver)),
                ..EvalOptions::default()
            };
            let (ev, session) = with_session_memo_retry(
                budget(),
                SymRules::shipped(),
                SymRetry::kept_atom(),
                &table,
                || evaluate(&instancing, None, &CancelToken::new(), &opts, tol),
            );
            let [(ran, run)] = &ev.parts_sym[..] else {
                panic!(
                    "premise: the leaf runs the one part: {:?}",
                    ev.parts_sym.len()
                );
            };
            assert_eq!(*ran, doc_ref, "premise: the run is the cylinder's");
            assert_eq!(
                SymCounts {
                    frozen: 0,
                    ..session
                },
                carried(&ev).0,
                "premise: the leaf's receipt holds its nodes' records and the part's run"
            );
            run.counts()
        })
        .collect();
    assert!(runs[0].decisions() > 0, "premise: the part decides");
    assert_eq!(runs[0], runs[1], "premise: both leaves run the part alike");

    // A drive of two leaves gains from the second what its own results
    // add.
    let gained = |doc: &ProfileDoc| {
        let (total, receipts) =
            editor_core::test_support::drive_total_over(doc, &halves, Arc::clone(&resolver), tol);
        total.decisions() - receipts[0].decisions()
    };
    assert_eq!(
        gained(&instancing),
        gained(&host),
        "the second leaf adds the slab's own results, and the part's run never again"
    );
}

/// **A part two documents instance is run once under each, and the
/// drive's total counts it once, by its reference** (a reviewer's row).
/// The cylinder under two middles, both instanced by one top: the
/// descent shares a part's row within a document and not across two,
/// so the one leaf runs the cylinder twice, under one reference, and
/// its receipt holds both runs. The total of a drive of that one leaf
/// is its receipt less the second run: a duplicate is not a second
/// result.
///
/// Mutant: a part's run counted per run (`Total` summing
/// `Rests::parts` instead of keying them) totals the whole receipt.
#[test]
fn a_part_run_under_two_documents_of_one_leaf_is_counted_once_by_its_reference() {
    let tol = Tol::witness();
    let mut store = crate::fixture::resolver::PartStore::new();
    let leaf_ref = store.insert(cylinder("session-state-shared-leaf", tol), tol);
    let mut middle = |label: &str| {
        let doc = ProfileDoc::empty(editor_core::DocumentId::derive(label), tol);
        let (doc, _) = crate::fixture::insert(doc, crate::fixture::mated_instance(leaf_ref));
        store.insert(crate::fixture::assemble_world_copies(doc), tol)
    };
    let first = middle("session-state-middle-a");
    let second = middle("session-state-middle-b");
    let top = ProfileDoc::empty(
        editor_core::DocumentId::derive("session-state-two-middles"),
        tol,
    );
    let (top, _) = crate::fixture::insert(top, crate::fixture::mated_instance(first));
    let (top, _) = crate::fixture::insert(top, crate::fixture::mated_instance(second));
    let top = crate::fixture::assemble_world_copies(top);
    let resolver: Arc<dyn editor_core::PartResolver> = Arc::new(store);

    let (ev, session) = one_leaf(&top, Some(Arc::clone(&resolver)), None, &table(), tol);
    let runs_of_the_leaf: Vec<_> = ev
        .parts_sym
        .iter()
        .filter(|(doc_ref, _)| *doc_ref == leaf_ref)
        .map(|(_, run)| run.counts())
        .collect();
    assert_eq!(
        runs_of_the_leaf.len(),
        2,
        "premise: the leaf runs the shared part once under each middle"
    );
    assert!(
        runs_of_the_leaf[0].decisions() > 0,
        "premise: the shared part decides"
    );
    assert_eq!(session, carried(&ev).0, "the receipt holds both runs");

    let root = ParamBox::of(&analyzed_box(&top, &AnalysisPolicy::default()));
    let (total, receipts) =
        editor_core::test_support::drive_total_over(&top, &[root], Arc::clone(&resolver), tol);
    assert_eq!(
        total.decisions(),
        receipts[0].decisions() - runs_of_the_leaf[1].decisions(),
        "the total holds the shared part's run once: the leaf's receipt less the second run"
    );
}

/// **(Review B of PR 10305.) A leaf served its values counts its
/// product's gather as the leaf that built them did.** A cylinder's copy
/// read whole, which no door assembled, in two leaves of one drive's
/// table, the second over the first as its prior: each leaf's receipt is
/// its nodes' records and its product's
/// ([`the_products_gather_is_on_the_product`]).
///
/// Red where the second leaf is handed the gather the first one kept on
/// the value (`product::KeptGather`): the product's record says what the
/// first leaf's gather decided, and the second leaf's session decided
/// none of it.
#[test]
fn a_leaf_served_its_values_counts_its_products_gather() {
    use editor_core::{DocEdit, LoopProgram, Node, Operand, ProfileProgram};
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(editor_core::DocumentId::derive("review-b-kept-gather"), tol);
    let (doc, profile) = crate::fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [crate::fixture::len(0.0), crate::fixture::len(0.0)].into(),
                    radius: crate::fixture::len(1.0),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, body) = crate::fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: crate::fixture::len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, copy) = crate::fixture::insert(doc, crate::fixture::stood(body));
    let doc = crate::fixture::step(
        doc,
        DocEdit::SetProduct {
            product: Some(Operand::Node(copy)),
        },
    )
    .0;
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    let opts = EvalOptions {
        param_box: Some(Arc::new(root)),
        ..EvalOptions::default()
    };
    let shared = table();
    let leaf = |prior: Option<&Evaluation<Sym<Interval>>>| {
        let ((ev, product), session) = with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            &shared,
            || {
                let ev: Evaluation<Sym<Interval>> =
                    evaluate(&doc, prior, &CancelToken::new(), &opts, tol);
                let product = editor_core::product::product_recorded(&doc, &ev, tol);
                (ev, product)
            },
        );
        let product = product.expect("the product gathers");
        let mut sum = carried(&ev).0;
        sum.absorb(product.sym.counts());
        let session = SymCounts {
            frozen: 0,
            ..session
        };
        (ev, session, sum, product.sym.counts().decisions())
    };
    let (first, session, sum, decided) = leaf(None);
    assert!(decided > 0, "the gather decided");
    assert_eq!(session, sum, "the first leaf: nodes and the product");
    let (second, session, sum, _) = leaf(Some(&first));
    assert!(second.reused > 0, "the second leaf is served its values");
    assert_eq!(
        session, sum,
        "the second leaf: its receipt holds the gather its product's record names"
    );
}
