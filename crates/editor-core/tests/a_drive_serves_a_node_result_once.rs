//! **A drive serves a node result once** (E6's leaf protocol: "a node
//! whose inputs a leaf leaves unchanged is served from an earlier
//! replay of the drive: result or refusal, and record, whole").
//!
//! A leaf served a node's result, value or refusal, reads and counts
//! what a leaf that ran it reads and counts, so a drive's verdict,
//! every leaf with its receipt, and its total are the same with the
//! drive's node store on or off, on one thread or many.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::m10_8_r2_probes_interval::{pad_first_leg_by_angle, splitting_scale};
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::eval::testing::Store;
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, EvalOptions, Evaluation, MemoDial, NodeStanding, PriorRefusal, ProfileDoc,
};
use geom_core::sym::{DriveMemo, with_session_memo_retry};
use geom_core::{Interval, Sym, SymBudget, SymCounts, SymRetry, SymRules, Tol};

fn budget() -> SymBudget {
    SymBudget {
        max_terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
        max_degree: editor_core::drive::DEFAULT_SYM_MAX_DEGREE,
    }
}

fn table() -> Arc<DriveMemo> {
    Arc::new(DriveMemo::new(budget(), SymRules::shipped()))
}

/// A document whose replays close decisions on the retry ladder: R2's
/// rounded pad with its first leg spelled as an angle, as
/// `a_nodes_result_at_the_symbolic_scalar_is_its_keys` spells it.
///
/// Read at [`RETRY_TERMS`]: with the normal form in lowest terms
/// (`work/sym/the-mitres-feet-distance-freezes-at-sym.md`) nothing of
/// the pad retries at the drive's default budget; at 64 terms its forms
/// outgrow the budget. The pad sits at the scale a drive splits it from
/// ([`splitting_scale`]).
fn retrying(tol: Tol) -> Fixture {
    Fixture {
        doc: pad_first_leg_by_angle(splitting_scale(tol), tol).0,
        terms: RETRY_TERMS,
    }
}

/// The term budget the retrying fixture's drives run at ([`retrying`]).
const RETRY_TERMS: usize = 64;

/// A document and the term budget its drives run at, so no row sets the
/// budget by hand.
struct Fixture {
    doc: ProfileDoc,
    terms: usize,
}

/// `doc` read at the drive's default term budget.
fn at_default(doc: ProfileDoc) -> Fixture {
    Fixture {
        doc,
        terms: editor_core::drive::DEFAULT_SYM_MAX_TERMS,
    }
}

/// [`capped`] at `fixture`'s term budget.
fn capped_at(fixture: &Fixture, max_leaves: usize, parallel: bool, memo: MemoDial) -> DriveConfig {
    let mut config = capped(max_leaves, parallel, memo);
    config.symbolic.max_terms = fixture.terms;
    config
}

/// R2's filleted bracket at `1e4·ε`: its assertion (node 87) keys alike
/// over boxes whose records differ in what they were built over. Since
/// the tangent touch reads its fillet seams' identity over a box, the
/// drive certifies it whole at its root box at every scale up to
/// `1e8·ε` and at 16 to 64 terms (measured, the test profile), so no
/// row here splits it.
fn bracket(tol: Tol) -> ProfileDoc {
    crate::m10_7_r2_probes_interval::bracket(1.0e4 * tol.eps(), tol).0
}

/// A document whose constructors register identities, with two
/// features that read different variables: the two-hole plate.
fn registering(tol: Tol) -> ProfileDoc {
    crate::m10_7_plate::plate(5.0e-5, 1.0e-5, tol).0
}

fn driven(doc: &ProfileDoc, config: DriveConfig, tol: Tol) -> ParamBoxVerdict {
    drive(
        doc,
        &analyzed_box(doc, &AnalysisPolicy::default()),
        &config,
        &editor_core::Stop::default(),
        tol,
    )
    .expect("the document drives")
}

fn eight(parallel: bool, memo: MemoDial) -> DriveConfig {
    capped(8, parallel, memo)
}

fn capped(max_leaves: usize, parallel: bool, memo: MemoDial) -> DriveConfig {
    DriveConfig {
        max_leaves,
        parallel,
        memo,
        ..DriveConfig::default()
    }
}

/// Every leaf's receipt, summed: what the drive's total was before it
/// counted each node result once.
fn summed(v: &ParamBoxVerdict) -> SymCounts {
    let mut sum = SymCounts::default();
    for c in v.certified() {
        sum.absorb(c.decisions);
    }
    for r in v.refused() {
        sum.absorb(r.decisions);
    }
    sum
}

/// **The store on against off, one thread against many**, on a drive
/// whose ladder runs and on one whose constructors register: the
/// serialized drive, every leaf with its receipt, and the total are the
/// same in every state of the dial and under both schedules, and the
/// store held results.
///
/// Mutant: a served node scope that closes with what ran (the work
/// before its key) and not the held record leaves every served leaf's
/// receipt short (`geom_core::sym::serve` a no-op).
#[test]
fn a_drive_is_the_same_with_its_node_store_on_or_off_on_one_thread_or_many() {
    let tol = Tol::witness();
    // The pad's leaves are the costliest here, so three of them.
    for (label, fixture, max_leaves) in [
        ("retrying", retrying(tol), 3),
        ("registering", at_default(registering(tol)), 8),
    ] {
        let doc = &fixture.doc;
        let capped = |max_leaves, parallel, memo| capped_at(&fixture, max_leaves, parallel, memo);
        let reference = driven(doc, capped(max_leaves, false, MemoDial::Off), tol);
        let leaves = reference.certified().len() + reference.refused().len();
        assert!(
            leaves > 1,
            "premise: the {label} drive splits (re-cut it where the read door certifies it whole)"
        );
        assert!(
            label != "retrying" || reference.decisions().retried > 0,
            "premise: the retrying drive retries; re-cut the fixture if it stops"
        );
        for (parallel, memo) in [
            (false, MemoDial::Nodes),
            (true, MemoDial::Nodes),
            (false, MemoDial::Table),
            (true, MemoDial::Off),
        ] {
            let other = driven(doc, capped(max_leaves, parallel, memo), tol);
            let what = format!("{label}: parallel {parallel}, {memo:?}");
            assert_eq!(reference.serialize(), other.serialize(), "{what}");
            assert_eq!(reference.certified(), other.certified(), "{what}");
            assert_eq!(reference.refused(), other.refused(), "{what}");
            assert_eq!(
                reference.decisions(),
                other.decisions(),
                "{what}: the total"
            );
            assert_eq!(
                other.node_store().entries > 0,
                memo == MemoDial::Nodes,
                "{what}: the store holds results exactly when it is on"
            );
            eprintln!(
                "{what}: {leaves} leaves, total {:?}, leaves summed {:?}, entries {}",
                other.decisions(),
                summed(&other),
                other.node_store().entries
            );
        }
    }
}

/// **The drive's total counts each distinct node result once**: on a
/// multi-leaf drive whose leaves share nodes, it is less than the sum
/// of the leaves' receipts, and it is the same with the store on and
/// off.
///
/// Red on main, where the total was that sum.
#[test]
fn a_drives_total_counts_each_node_result_once() {
    let tol = Tol::witness();
    let doc = registering(tol);
    let on = driven(&doc, eight(true, MemoDial::Nodes), tol);
    let off = driven(&doc, eight(false, MemoDial::Off), tol);
    assert_eq!(on.decisions(), off.decisions(), "the total, on against off");
    let sum = summed(&off);
    assert!(
        off.decisions().decisions() < sum.decisions(),
        "the total {:?} counts the plate's shared nodes once, under the leaves' sum {sum:?}",
        off.decisions()
    );
}

/// The plate's root box and its half along the first axis that varies.
fn root_and_half(doc: &ProfileDoc) -> (ParamBox, ParamBox, editor_core::VarId) {
    let root = ParamBox::of(&analyzed_box(doc, &AnalysisPolicy::default()));
    let (var, lo, hi) = root.varying().next().expect("an axis varies");
    let mut axes = root.axes().clone();
    axes.insert(
        var,
        BoxAxis::Varying {
            lo,
            hi: 0.5 * (lo + hi),
        },
    );
    (root.clone(), ParamBox::from_axes(axes), var)
}

fn opts_over(box_: &ParamBox) -> EvalOptions {
    EvalOptions {
        param_box: Some(Arc::new(box_.clone())),
        ..EvalOptions::default()
    }
}

/// `doc`'s box, and its quarters along each axis that varies.
fn quarters(doc: &ProfileDoc) -> Vec<ParamBox> {
    let root = ParamBox::of(&analyzed_box(doc, &AnalysisPolicy::default()));
    let mut boxes = vec![root.clone()];
    for (var, lo, hi) in root.varying() {
        let w = (hi - lo) / 4.0;
        for k in 0..4 {
            let mut axes = root.axes().clone();
            axes.insert(
                var,
                BoxAxis::Varying {
                    lo: lo + w * f64::from(k),
                    hi: lo + w * f64::from(k + 1),
                },
            );
            boxes.push(ParamBox::from_axes(axes));
        }
    }
    boxes
}

/// **A held entry is a leaf's own only where the leaf's box agrees on
/// what the node reads**: on R2's bracket, the box and its quarters
/// along every axis on one store, and every node's result in each leaf,
/// served or built, holds the record a leaf with no store holds. The bracket's assertion reads a measured value as a number,
/// so it keys alike over boxes its upstream nodes do not, and is built
/// over their records, which move with the box.
///
/// Not caught: a key without the read set's brackets (`ReadSets::key`
/// with empty brackets) leaves this row green, on main and here
/// (`work/boxfinish/a-store-key-without-its-brackets-is-caught-by-no-row.md`).
#[test]
fn a_node_result_is_held_under_the_brackets_of_what_the_node_reads() {
    let tol = Tol::witness();
    let doc = bracket(tol);
    let leaf = |store: Option<&Store<Sym<Interval>>>, box_: &ParamBox, table: &Arc<DriveMemo>| {
        with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            table,
            || match store {
                Some(store) => store.serve(&doc, box_, tol),
                None => evaluate::<Sym<Interval>>(
                    &doc,
                    None,
                    &CancelToken::new(),
                    &opts_over(box_),
                    tol,
                ),
            },
        )
        .0
    };
    let record = |ev: &Evaluation<Sym<Interval>>, id| match ev.usable(id) {
        Ok(v) => Some(Arc::clone(&v.sym)),
        Err(NodeStanding::Failed { .. }) => {
            crate::fixture::own_failure(ev, id).map(|e| Arc::clone(&e.sym))
        }
        _ => None,
    };
    let shared = table();
    let boxes = quarters(&doc);
    let store = Store::<Sym<Interval>>::new(&doc, &opts_over(&boxes[0]), Some(shared.token()));
    let mut served = 0;
    for box_ in &boxes {
        let held = leaf(Some(&store), box_, &shared);
        let fresh = leaf(None, box_, &table());
        served += held.reused;
        for id in &fresh.order {
            assert_eq!(
                record(&held, *id),
                record(&fresh, *id),
                "{id:?}: a leaf's record, served or built, is a fresh leaf's"
            );
        }
    }
    assert!(
        served > 0,
        "leaves were served what reads no variable they split"
    );
}

/// **A store built under another table, or under none, is not read**:
/// a leaf in a session on one table takes nothing from a store of
/// another's, and puts nothing in it.
#[test]
fn a_store_of_another_table_or_of_none_is_not_read() {
    let tol = Tol::witness();
    let doc = registering(tol);
    let (root, _, _) = root_and_half(&doc);
    let opts = opts_over(&root);
    let other = table();
    for (label, token) in [("no table", None), ("another table", Some(other.token()))] {
        let store = Store::<Sym<Interval>>::new(&doc, &opts, token);
        let ev = with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            &table(),
            || store.serve(&doc, &root, tol),
        )
        .0;
        assert_eq!(ev.prior_refused, Some(PriorRefusal::Table), "{label}");
        assert_eq!(store.entries(), 0, "{label}: nothing is put in it");
    }
}

/// **A store built at another work allowance is not read**: it serves
/// refusals among its entries, and one holds only for the allowance that
/// made it ([`EvalOptions::allowance`]). An evaluation's prior serves
/// values alone and is read at any (`a_capped_node_is_asked_again`).
///
/// Mutant: `PriorRefusal::of` without its allowance comparison reads it.
#[test]
fn a_store_of_another_work_allowance_is_not_read() {
    let tol = Tol::witness();
    let doc = registering(tol);
    let (root, _, _) = root_and_half(&doc);
    let shared = table();
    let opts = EvalOptions {
        allowance: geom_core::test_support::work_factor(2),
        ..opts_over(&root)
    };
    let store = Store::<Sym<Interval>>::new(&doc, &opts, Some(shared.token()));
    let ev = with_session_memo_retry(
        budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        &shared,
        || store.serve(&doc, &root, tol),
    )
    .0;
    assert_eq!(ev.prior_refused, Some(PriorRefusal::Options));
    assert_eq!(store.entries(), 0, "nothing is put in it");
}

/// **A deferring session takes no prior from another session**: a
/// deferring session is on a table of its own, so an evaluation built
/// in one is refused in the next whole ([`PriorRefusal::Table`]), and a
/// margin's deferred entry is never read in a session whose list it is
/// not on. A prior built in the same deferring session is read
/// (`docm4_evaluation_identity`'s
/// `a_prior_under_the_other_symbols_setting_is_refused` holds that).
///
/// Mutant: `PriorRefusal::of` without its table comparison reads it,
/// every node reused.
#[test]
fn a_deferring_session_takes_no_prior_from_another_session() {
    let tol = Tol::witness();
    let doc = registering(tol);
    let (root, _, _) = root_and_half(&doc);
    let opts = opts_over(&root);
    let deferring = |prior: Option<&Evaluation<Sym<Interval>>>| {
        geom_core::sym::deferred::with_deferred_session(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            || evaluate(&doc, prior, &CancelToken::new(), &opts, tol),
        )
        .0
    };
    let first = deferring(None);
    let second = deferring(Some(&first));
    assert_eq!(second.prior_refused, Some(PriorRefusal::Table));
    assert_eq!(second.reused, 0, "no node is taken from the prior");
}

/// **A family whose every member is served carries the family's
/// record**: the plate's row of three holes evaluated over the root box
/// with that box's own evaluation as its prior (every member served)
/// holds the record a fresh build holds.
///
/// Red on main, where a family whose members were all reused kept an
/// empty record.
#[test]
fn a_family_served_whole_carries_its_record() {
    let tol = Tol::witness();
    let p = crate::m10_7_plate::plate_with_holes(5.0e-5, 1.0e-5, tol);
    let (doc, _k, row) = crate::fixture::row(
        p.doc,
        p.holes[0],
        ("k", 3),
        editor_core::TargetAxis::Y,
        5.0e-3,
    );
    let (root, _, _) = root_and_half(&doc);
    let opts = opts_over(&root);
    let shared = table();
    let over = |prior: Option<&Evaluation<Sym<Interval>>>, table: &Arc<DriveMemo>| {
        with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            table,
            || evaluate::<Sym<Interval>>(&doc, prior, &CancelToken::new(), &opts, tol),
        )
        .0
    };
    let first = over(None, &shared);
    let served = over(Some(&first), &shared);
    let record = |ev: &Evaluation<Sym<Interval>>| {
        // A row of holes is a family that is no one value
        // (`Stand::Family`): its record is the family's.
        let family = ev
            .stand(row)
            .ok()
            .and_then(editor_core::Stand::family)
            .expect("the row built, a family of its members");
        (
            family.sym.counts(),
            family.sym.registrations(),
            family.sym.read(),
        )
    };
    assert!(
        served.reused > 0,
        "the second run took its nodes from the first"
    );
    assert!(record(&first).0.decisions() > 0, "the family decided");
    assert_eq!(
        record(&served),
        record(&first),
        "the family's record, served or built"
    );
}

/// The planted notch over its whole box, which straddles the branch
/// change: a node there refuses on an escalation.
fn refusing() -> (ProfileDoc, ParamBox) {
    let doc = crate::m10_3_driver_interval::notch(-0.25, 0.3);
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    (doc, root)
}

/// **A leaf served a refusal records what a leaf that ran it records**:
/// the node's refusal, its escalation log, its record and its keys,
/// and the leaf's receipt. E6's leaf comparison reads a failed node's
/// log, so a store that served a shorter one would move a verdict.
///
/// Mutant: a served refusal whose record is replaced by what ran before
/// its key (`recorded` writing a reused failure's record) reads an
/// empty record.
#[test]
fn a_served_refusal_is_the_refusal_a_run_records() {
    let tol = Tol::witness();
    let (doc, box_) = refusing();
    let opts = opts_over(&box_);
    let shared = table();
    let store = Store::<Sym<Interval>>::new(&doc, &opts, Some(shared.token()));
    let leaf = |served: bool, table: &Arc<DriveMemo>| {
        with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            table,
            || {
                if served {
                    store.serve(&doc, &box_, tol)
                } else {
                    evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts, tol)
                }
            },
        )
    };
    let (_built, _) = leaf(true, &shared);
    let (served, served_counts) = leaf(true, &shared);
    let (fresh, fresh_counts) = leaf(false, &table());
    assert!(served.reused > 0, "the second leaf was served");
    let failures = |ev: &Evaluation<Sym<Interval>>| -> Vec<String> {
        ev.order
            .iter()
            .filter_map(|id| {
                crate::fixture::own_failure(ev, *id).map(|e| {
                    format!(
                        "{:?} {:?} {:?} {:?} {:?}",
                        e.node, e.kind, e.escalations, e.sym, e.keys
                    )
                })
            })
            .collect()
    };
    let failed = failures(&fresh);
    assert!(
        fresh.order.iter().any(|id| matches!(
            crate::fixture::own_failure(&fresh, *id),
            Some(e) if e.keys.is_some() && !e.escalations.is_empty()
        )),
        "a node refuses past its keys with escalations: {failed:?}"
    );
    assert_eq!(failures(&served), failed, "the refusals, served or run");
    assert_eq!(
        SymCounts {
            frozen: 0,
            ..served_counts
        },
        SymCounts {
            frozen: 0,
            ..fresh_counts
        },
        "the leaf's receipt"
    );
}

/// Two blocks joined by `⊔`, A = [0, 2]² × [0, 1] and B standing on it,
/// less a tool whose height reads the toleranced `h`: the subtract
/// reads the door's census (`Carry::kept`), and the door reads no
/// variable. `h`'s tolerance is a tenth of the run's ε, so the tool's
/// edges certify over the box at every ε row.
fn a_door_and_its_reader(
    tol: Tol,
) -> (
    ProfileDoc,
    editor_core::RecipeNodeId,
    editor_core::RecipeNodeId,
) {
    use editor_core::{
        Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, Node, UnitSym, VarName,
    };
    let doc = ProfileDoc::empty_derived("node-store-census-reader", tol);
    let doc = crate::fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("h"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.5,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -0.1 * tol.eps(),
                    hi: 0.1 * tol.eps(),
                }),
            }),
        },
    )
    .0;
    let (doc, a) = crate::blocks::block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = crate::blocks::block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, door) = crate::fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, profile) = crate::fixture::insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.25, 0.25),
            (0.75, 0.25),
            (0.75, 0.75),
            (0.25, 0.75),
        ]])),
    );
    let (doc, tool) = crate::fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::named(VarName::from_static("h"), Dimension::Length),
            slide: editor_core::straight(),
        },
    );
    let (doc, tool) = crate::fixture::slid(doc, a, tool, [0.0, 0.0, -0.25]);
    let (doc, cut) = crate::fixture::insert(
        doc,
        Node::Subtract {
            from: door.into(),
            tool: tool.into(),
        },
    );
    (doc, door, cut)
}

/// **A door is served with its census, and its readers hold it**: two
/// leaves on one store, the root box and its half along `h`. The second
/// is served the door, whose census the first leaf's subtract asked for.
/// The second's subtract (a new key: it reads `h`) logs what a leaf with
/// no store logs, and leaves the symbolic record that one leaves.
///
/// Red where a census is counted in its first reader alone
/// (`sym::MintScope::kept` leaving that reader its record as well).
#[test]
fn a_served_doors_readers_hold_its_census() {
    let tol = Tol::witness();
    let (doc, door, cut) = a_door_and_its_reader(tol);
    let (root, half, _) = root_and_half(&doc);
    let shared = table();
    let in_session = |on: &Arc<DriveMemo>, run: &dyn Fn() -> Evaluation<Sym<Interval>>| {
        with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            on,
            run,
        )
        .0
    };
    let store = Store::<Sym<Interval>>::new(&doc, &opts_over(&root), Some(shared.token()));
    let first = in_session(&shared, &|| store.serve(&doc, &root, tol));
    let log = |ev: &Evaluation<Sym<Interval>>| {
        let v = ev.value(cut).unwrap_or_else(|| {
            let failed: Vec<String> = ev
                .order
                .iter()
                .filter_map(|id| {
                    crate::fixture::own_failure(ev, *id).map(|e| format!("{id:?}: {}", e.kind))
                })
                .collect();
            panic!("the cut builds: {failed:?}")
        });
        (
            v.verdicts.clone(),
            v.escalations.clone(),
            v.marks.clone(),
            v.sym.clone(),
        )
    };
    assert!(!log(&first).0.is_empty(), "the cut decided");
    let second = in_session(&shared, &|| store.serve(&doc, &half, tol));
    // On the leaves' own table, since a record names its rows by it.
    let fresh = in_session(&shared, &|| {
        evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts_over(&half), tol)
    });
    let census = |ev: &Evaluation<Sym<Interval>>| {
        let door = ev.value(door).expect("the door builds");
        door.carry.census.clone().expect("the door is censused")
    };
    assert!(
        Arc::ptr_eq(&census(&first), &census(&second)),
        "the second leaf was served the door, its census with it"
    );
    assert_eq!(
        log(&second),
        log(&fresh),
        "the cut's log, served leaf against fresh"
    );
}

/// **A run served from the evaluator's own prior counts what it rests
/// on**: the registering plate over one box, evaluated in a session on
/// one table, and again in a second session on it with the first as its
/// prior. Every node is reused, and the second receipt is the first's,
/// because a reused node's scope closes with the held record
/// (`geom_core::sym::serve`) at the top of the document as it does
/// inside a family.
///
/// Red on the code before this unit, where a node reused at the top of
/// the document added nothing to the receipt (`sym::carry` returned at
/// the root scope).
#[test]
fn a_run_served_from_its_prior_counts_what_it_rests_on() {
    let tol = Tol::witness();
    let doc = registering(tol);
    let (root, _, _) = root_and_half(&doc);
    let opts = opts_over(&root);
    let shared = table();
    let session = |prior: Option<&Evaluation<Sym<Interval>>>| {
        let (ev, counts) = with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            &shared,
            || evaluate::<Sym<Interval>>(&doc, prior, &CancelToken::new(), &opts, tol),
        );
        (
            ev,
            SymCounts {
                frozen: 0,
                ..counts
            },
        )
    };
    let (first, built) = session(None);
    let (second, served) = session(Some(&first));
    assert!(built.decisions() > 0, "the plate decided");
    assert_eq!(second.recomputed, 0, "every node was taken from the prior");
    assert_eq!(served, built, "the served run's receipt is the built run's");
}

/// Two distinct circles of the toleranced radius `r` on two distinct
/// sketches, each extruded, the second placed in the first's space, and
/// a union reading both: two profiles whose records are content-identical
/// (each registers its rim over the same expressions), an extrude of
/// each, and a reader of both. The extrudes' own records are not equal:
/// a finish leaves values no expression spells, each named under its
/// node. Returns the profiles, the extrudes, the second's placement and
/// the union.
#[allow(clippy::type_complexity)]
fn two_equal_features(tol: Tol) -> (ProfileDoc, [editor_core::RecipeNodeId; 6]) {
    use editor_core::{
        Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node,
        ProfileProgram, UnitSym, VarName,
    };
    let doc = ProfileDoc::empty_derived("node-store-two-equal-features", tol);
    let doc = crate::fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("r"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 1.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -0.1 * tol.eps(),
                    hi: 0.1 * tol.eps(),
                }),
            }),
        },
    )
    .0;
    let feature = |doc: ProfileDoc| {
        let (doc, profile) = crate::fixture::insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Circle {
                        centre: [crate::fixture::len(0.0), crate::fixture::len(0.0)],
                        radius: Formula::named(VarName::from_static("r"), Dimension::Length),
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
        );
        let (doc, extrude) = crate::fixture::insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: crate::fixture::len(1.0),
                slide: editor_core::straight(),
            },
        );
        (doc, [profile, extrude])
    };
    let (doc, [profile_a, a]) = feature(doc);
    let (doc, [profile_b, b]) = feature(doc);
    let (doc, b_here) = crate::fixture::slid(doc, a, b, [0.0, 0.0, 0.0]);
    let (doc, union) = crate::fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![a.into(), b_here.into()]),
        },
    );
    (doc, [profile_a, profile_b, a, b, b_here, union])
}

/// **Two distinct nodes with content-identical records are one record
/// to a reader of both, and a drive over them is the same with the
/// store on, off, and with every held entry forced into a duplicate.**
/// A record's identity is its content (`geom_core::sym::NodeRecord`), so
/// the union, built over both profiles through their extrudes, reads the
/// profiles' identical registrations once; what that collapses is idempotent (an identity recorded twice is one), and
/// no count or receipt sums over it.
///
/// Mutant: de-duplicating by address (`EachOnce` keyed by the `Arc`'s
/// pointer) gives a forced duplicate's record a second address for the
/// same content, and the debug duplicate check fails the forced drive.
#[test]
fn two_nodes_with_one_records_content_read_as_one_record_on_every_schedule() {
    let tol = Tol::witness();
    let (doc, [profile_a, profile_b, a, b, b_here, union]) = two_equal_features(tol);
    let root = ParamBox::of(&analyzed_box(&doc, &AnalysisPolicy::default()));
    let ev = with_session_memo_retry(
        budget(),
        SymRules::shipped(),
        SymRetry::kept_atom(),
        &table(),
        || evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts_over(&root), tol),
    )
    .0;
    let record = |id| match ev.usable(id) {
        Ok(v) => Arc::clone(&v.sym),
        Err(NodeStanding::Failed { .. }) => Arc::clone(
            &crate::fixture::own_failure(&ev, id)
                .expect("a failed node's own error")
                .sym,
        ),
        other => panic!("{id:?} reached its keys: {other:?}"),
    };
    let profile = record(profile_a);
    assert!(profile.registrations() > 0, "a profile registers its rim");
    assert!(
        profile_a != profile_b && profile == record(profile_b),
        "two distinct nodes, one record's content"
    );
    // The two extrudes finish bodies of one content at their own nodes, so
    // their records are one content too.
    let extrude = record(a);
    assert!(
        a != b && extrude.registrations() > 0 && extrude == record(b),
        "two extrudes, one record's content"
    );
    // The union reads each extrude's record and what it was built over (its
    // profile's): one record of each kind, and the moved extrude's own.
    assert_eq!(
        record(union).read(),
        profile.registrations() + extrude.registrations() + record(b_here).registrations(),
        "the union reads the two profiles' one record once, and the two extrudes' once"
    );
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let run = |parallel, memo, forced| {
        let config = eight(parallel, memo);
        let stop = editor_core::Stop::default();
        if forced {
            editor_core::eval::testing::drive_forcing_duplicates(
                &doc, &analyzed, &config, &stop, tol,
            )
        } else {
            drive(&doc, &analyzed, &config, &stop, tol)
        }
        .expect("the document drives")
    };
    let reference = run(false, MemoDial::Off, false);
    for (parallel, memo, forced) in [
        (false, MemoDial::Nodes, false),
        (true, MemoDial::Nodes, false),
        (false, MemoDial::Nodes, true),
        (true, MemoDial::Nodes, true),
    ] {
        let other = run(parallel, memo, forced);
        let what = format!("parallel {parallel}, {memo:?}, forced {forced}");
        assert_eq!(reference.serialize(), other.serialize(), "{what}");
        assert_eq!(reference.certified(), other.certified(), "{what}");
        assert_eq!(reference.refused(), other.refused(), "{what}");
        assert_eq!(
            reference.decisions(),
            other.decisions(),
            "{what}: the total"
        );
    }
}

/// **The suite's parallel drives read the same with every held entry
/// forced into a duplicate**: the retrying pad (at its term budget), the registering
/// plate, the planted notch, the plate's row of holes and the banded
/// plate of `m10_4_stackup_interval` (where a record by address first
/// showed two identities for one content), on many
/// threads, each duplicate checked against its held entry in a debug
/// build (`Duplicate::check`: keys, logs and the record by identity),
/// and the verdict, every leaf with its receipt, and the total equal
/// to the drive's with no store.
///
/// Not caught: a key without its brackets (`ReadSets::key` with empty
/// brackets) leaves this row green, with the pad here and with R2's
/// bracket on main
/// (`work/boxfinish/a-store-key-without-its-brackets-is-caught-by-no-row.md`).
/// Every leaf here computes every node itself, so no node is built over
/// another leaf's records: records by address do not red it (the mixed
/// row below does).
#[test]
fn every_held_entry_forced_into_a_duplicate_changes_nothing_a_reader_sees() {
    let tol = Tol::witness();
    let p = crate::m10_7_plate::plate_with_holes(5.0e-5, 1.0e-5, tol);
    let (row, _, _) = crate::fixture::row(
        p.doc,
        p.holes[0],
        ("k", 3),
        editor_core::TargetAxis::Y,
        5.0e-3,
    );
    for (label, fixture) in [
        ("retrying", retrying(tol)),
        ("registering", at_default(registering(tol))),
        ("notch", at_default(refusing().0)),
        ("row", at_default(row)),
        (
            "banded plate",
            at_default(
                crate::m10_4_stackup_interval::plate(
                    Some(crate::m10_4_stackup_interval::band(0.12)),
                    Some(crate::m10_4_stackup_interval::band(0.12)),
                )
                .0,
            ),
        ),
    ] {
        let doc = &fixture.doc;
        let analyzed = analyzed_box(doc, &AnalysisPolicy::default());
        let stop = editor_core::Stop::default();
        let off = drive(
            doc,
            &analyzed,
            &capped_at(&fixture, 8, true, MemoDial::Off),
            &stop,
            tol,
        )
        .expect("drives");
        let forced = editor_core::eval::testing::drive_forcing_duplicates(
            doc,
            &analyzed,
            &capped_at(&fixture, 8, true, MemoDial::Nodes),
            &stop,
            tol,
        )
        .expect("drives");
        assert!(
            off.certified().len() + off.refused().len() > 1,
            "premise: the {label} drive splits (re-cut it where the read door certifies it whole)"
        );
        assert_eq!(off.serialize(), forced.serialize(), "{label}");
        assert_eq!(off.certified(), forced.certified(), "{label}");
        assert_eq!(off.refused(), forced.refused(), "{label}");
        assert_eq!(off.decisions(), forced.decisions(), "{label}: the total");
    }
}

/// **A drive whose leaves are served some nodes and compute others reads
/// the same as one with no store**: the two-band plate of
/// `m10_4_stackup_interval` on many threads, with about a third of its
/// held entries answered as duplicates, chosen by key under each of six
/// seeds (`drive_forcing_some_duplicates`). A node a leaf computes is
/// then built over records served from other leaves, and the debug
/// check (`Duplicate::check`) compares it with the entry another leaf
/// built over its own; the verdict, every leaf with its receipt, and the
/// total equal the drive's with no store.
///
/// Mutant: a record's identity by address (`EachOnce` keyed by the
/// `Arc`'s pointer) builds such a node over two copies of one upstream
/// content, and the check fails (at seeds 1 and 5, node 55).
#[test]
fn a_drive_served_some_nodes_and_computing_others_reads_as_one_with_no_store() {
    let tol = Tol::witness();
    let (doc, _, _) = crate::m10_4_stackup_interval::plate(
        Some(crate::m10_4_stackup_interval::band(0.12)),
        Some(crate::m10_4_stackup_interval::band(0.12)),
    );
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let stop = editor_core::Stop::default();
    let config = |memo| DriveConfig {
        max_leaves: 16,
        parallel: true,
        memo,
        ..DriveConfig::default()
    };
    let off = drive(&doc, &analyzed, &config(MemoDial::Off), &stop, tol).expect("drives");
    assert!(
        off.certified().len() + off.refused().len() > 1,
        "more than one leaf"
    );
    for seed in 0..6 {
        let mixed = editor_core::eval::testing::drive_forcing_some_duplicates(
            &doc,
            &analyzed,
            &config(MemoDial::Nodes),
            seed,
            &stop,
            tol,
        )
        .expect("drives");
        assert!(
            mixed.node_store().entries > 0,
            "seed {seed}: the store held results"
        );
        assert_eq!(off.serialize(), mixed.serialize(), "seed {seed}");
        assert_eq!(off.certified(), mixed.certified(), "seed {seed}");
        assert_eq!(off.refused(), mixed.refused(), "seed {seed}");
        assert_eq!(off.decisions(), mixed.decisions(), "seed {seed}: the total");
    }
}

/// **A drive over a door is one drive, its store on or off, on one thread
/// or many**: two blocks joined and two readers of the join, beside the
/// plate whose bands split the box. No leaf's box moves the join, so with
/// the store on one leaf builds it and every other is served it, and
/// which leaf's reader counts it first follows the schedule. Every leaf's
/// receipt and the total are the same, and a leaf that finds the join
/// claimed compares its own with the held one, record and all
/// (`store::Duplicate::check`).
#[test]
fn a_drive_over_a_door_is_the_same_with_its_store_on_or_off() {
    use editor_core::{Bodies, Node};
    let tol = Tol::witness();
    let (doc, _, _) = crate::m10_4_stackup_interval::plate(
        Some(crate::m10_4_stackup_interval::band(0.12)),
        Some(crate::m10_4_stackup_interval::band(0.12)),
    );
    let (doc, a) = crate::blocks::block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = crate::blocks::block_on(doc, a, (0.0, 2.0), (0.0, 2.0), 3.0, 1.0);
    let (doc, door) = crate::fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let members = || Bodies::spelled(vec![door.into()]);
    let (doc, _) = crate::fixture::insert(doc, Node::Union { members: members() });
    let (doc, _) = crate::fixture::insert(doc, Node::Intersect { members: members() });
    let off = driven(&doc, capped(4, false, MemoDial::Off), tol);
    assert!(
        off.certified().len() + off.refused().len() > 1,
        "premise: the drive splits"
    );
    for parallel in [false, true] {
        let on = driven(&doc, capped(4, parallel, MemoDial::Nodes), tol);
        assert_eq!(off.serialize(), on.serialize(), "parallel {parallel}");
        assert_eq!(off.certified(), on.certified(), "parallel {parallel}");
        assert_eq!(off.refused(), on.refused(), "parallel {parallel}");
        assert_eq!(
            off.decisions(),
            on.decisions(),
            "parallel {parallel}: the total"
        );
    }
}

/// A cylinder of radius `r`, fixed, and a boss drawn on its base
/// tracing its wall (`intent_s6_c_trace`'s), extruded `h` deep, `h`
/// over a box: `(doc, footprint, boss)`.
fn a_traced_boss_over_its_depth() -> (
    ProfileDoc,
    editor_core::RecipeNodeId,
    editor_core::RecipeNodeId,
) {
    use crate::intent_s6_c_trace as s6;
    use editor_core::{
        Dimension, Distribution, DocEdit, DrawnOn, Formula, FreeVar, LoopProgram, Node, Operand,
        ProfileProgram, UnitSym, VarDecl, VarName,
    };
    let (doc, cylinder) = s6::cylinder(s6::RADIUS, None);
    let (doc, _) = crate::fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::new("h").expect("a name"),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: s6::BOSS_H,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                // Narrow enough that every decision the boss's validation
                // makes across it lands inside the band, as the trace's
                // own box row has it.
                distribution: Some(Distribution::Uniform {
                    lo: -Tol::witness().eps() / 4096.0,
                    hi: Tol::witness().eps() / 4096.0,
                }),
            }),
        },
    );
    let wall = s6::face(&s6::eval(&doc), cylinder, geom::SurfaceKind::Cylinder);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cylinder, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let (doc, footprint) = crate::fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(s6::boss_steps()).into()],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame,
                faces: vec![Operand::select(Operand::output(cylinder, 0), vec![wall])],
            }),
        }),
    );
    let (doc, boss) = crate::fixture::insert(
        doc,
        Node::Extrude {
            profile: footprint.into(),
            distance: Formula::named(VarName::new("h").expect("a name"), Dimension::Length),
            slide: editor_core::straight(),
        },
    );
    (doc, footprint, boss)
}

/// **A profile drawn on a face is served to a leaf that moves nothing
/// it traces**: a boss traced on a cylinder's wall, over a box on its
/// extrude's depth alone, run over the root box and then its half
/// through one store, at `Sym<Interval>` in a session on one drive
/// table (a fresh run on a table of its own). The second leaf is served
/// the footprint, which reads no `h`, and its value and log are a fresh
/// run's of that leaf; the boss, which reads `h`, is built again.
///
/// Mutant: the profile's traced faces dropped from its list of reads
/// (`seen_reads` skipping `OperandSlot::Traced`) leaves the view its
/// trace reads without the cylinder: the footprint refuses a missing
/// input and the boss does not build.
#[test]
fn a_traced_profile_is_served_to_a_leaf_that_moves_only_its_extrudes_depth() {
    let tol = Tol::witness();
    let (doc, footprint, boss) = a_traced_boss_over_its_depth();
    let (root, half, var) = root_and_half(&doc);
    assert_eq!(
        doc.var_named("h"),
        Some(var),
        "premise: the box varies the depth alone"
    );
    let shared = table();
    let in_session = |on: &Arc<DriveMemo>, run: &dyn Fn() -> Evaluation<Sym<Interval>>| {
        with_session_memo_retry(
            budget(),
            SymRules::shipped(),
            SymRetry::kept_atom(),
            on,
            run,
        )
        .0
    };
    let store = Store::<Sym<Interval>>::new(&doc, &opts_over(&root), Some(shared.token()));
    let first = in_session(&shared, &|| store.serve(&doc, &root, tol));
    let second = in_session(&shared, &|| store.serve(&doc, &half, tol));
    let fresh = in_session(&table(), &|| {
        evaluate::<Sym<Interval>>(&doc, None, &CancelToken::new(), &opts_over(&half), tol)
    });
    for (label, ev) in [("first", &first), ("second", &second), ("fresh", &fresh)] {
        assert!(
            ev.node_error(footprint).is_none() && ev.node_error(boss).is_none(),
            "{label}: the boss builds: {:?} {:?}",
            ev.node_error(footprint).map(|e| e.kind.to_string()),
            ev.node_error(boss).map(|e| e.kind.to_string()),
        );
    }
    assert!(
        Arc::ptr_eq(
            &first.value(footprint).expect("built").verdicts,
            &second.value(footprint).expect("built").verdicts
        ),
        "premise: the second leaf was served the first's footprint, which reads no h"
    );
    let held = |ev: &Evaluation<Sym<Interval>>, id| {
        let v = ev.value(id).expect("built");
        (
            v.content_key,
            v.naming_key,
            v.verdicts.clone(),
            v.escalations.clone(),
            v.marks.clone(),
        )
    };
    assert_eq!(
        held(&second, footprint),
        held(&fresh, footprint),
        "the footprint, served leaf against fresh"
    );
    assert_eq!(
        held(&second, boss),
        held(&fresh, boss),
        "the boss, built in the served leaf against fresh"
    );
}
