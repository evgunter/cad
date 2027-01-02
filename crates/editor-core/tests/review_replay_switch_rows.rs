//! **Review rows on the replay switch** (PR 9610's review): a dual
//! build against its plain build, refusal for refusal with the findings
//! read, at an `Interval` base as at `f64`; against the same dual build
//! bound to its record; and on a document whose profile reads a trace,
//! which the corpus holds none of. All but the last are slow-set rows.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_dual_builds_gate_refuses_where_its_record_does::documents;
use editor_core::{CancelToken, EvalOptions, Evaluation, NodeStanding, RecipeNodeId};
use geom_core::{Decide, Dual64, DualInterval, Interval, Tol};

/// A node's result with its refusal whole: the kind as it prints, every
/// finding in it.
fn standing<T: topo::AtRestPolicy + Decide>(ev: &Evaluation<T>, id: RecipeNodeId) -> String {
    match ev.stand(id) {
        Ok(_) => "built".to_owned(),
        Err(NodeStanding::Failed { .. }) => {
            let e = ev.node_error(id).expect("a failed node has its error");
            format!("refused {:?}", e.kind)
        }
        Err(NodeStanding::Poisoned { .. }) => "poisoned".to_owned(),
        Err(NodeStanding::NotInDocument { .. } | NodeStanding::NotAsked { .. }) => {
            "absent".to_owned()
        }
        Err(NodeStanding::Members { .. }) => unreachable!("`stand` answers a family as one"),
    }
}

fn parted<A, B>(plain: &Evaluation<A>, dual: &Evaluation<B>) -> Vec<String>
where
    A: topo::AtRestPolicy + Decide,
    B: topo::AtRestPolicy + Decide,
{
    let mut out = Vec::new();
    for (id, _) in plain.stands() {
        let ours = standing(dual, id);
        let theirs = standing(plain, id);
        if ours != theirs {
            out.push(format!("{id:?}:\n    base {theirs}\n    dual {ours}"));
        }
    }
    out
}

/// **Where both builds refuse, they refuse with the same findings**, not
/// only the same kind of refusal: each refused node's error printed whole
/// at `f64` and at `Dual64` bound to no record. Red if a dual's finish
/// words a refusal otherwise than its base's (another finding, another
/// count of findings, another wall).
#[test]
fn a_dual_builds_refusals_are_its_plain_builds_finding_for_finding() {
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let mut refused = 0usize;
    let mut parted_at = Vec::new();
    for (name, doc) in documents() {
        let plain =
            editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol);
        let dual = editor_core::test_support::evaluate_unbound::<Dual64>(
            &doc,
            &CancelToken::new(),
            &opts,
            tol,
        );
        for (id, stand) in plain.stands() {
            if let Err(NodeStanding::Failed { .. }) = stand {
                let e = plain.node_error(id).expect("a failed node has its error");
                refused += 1;
                println!("{name}: f64 refused {:?}", e.kind);
            }
        }
        for line in parted(&plain, &dual) {
            parted_at.push(format!("{name}: {line}"));
        }
    }
    assert!(refused >= 4, "the refusing documents refuse: {refused}");
    assert!(
        parted_at.is_empty(),
        "refusals part at {} nodes:\n{}",
        parted_at.len(),
        parted_at.join("\n")
    );
}

/// **At an `Interval` base too**: `Dual<Interval>` bound to no record
/// stands where `Interval` stands at every node, refusals whole. Red if a
/// dual over a box scalar refuses, or builds, where its base does not.
///
/// **Pinned red at the least ε**: `path_sweeps`' turn refuses at both
/// scalars on one reading, edge `21v1`'s envelope on surface `10v1`,
/// `Interval` as it describes the edge and the dual at its finish
/// (`work/dualfinish/a-dual-over-interval-passes-a-described-edge-its-base-refuses-in-band-at-1e-12.md`).
#[test]
fn a_dual_over_interval_stands_where_interval_stands() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a dual over Interval stands where Interval stands",
        &[
            "parts from Interval at 1 nodes",
            "path_sweeps",
            "base refused PathSweep(Build { place: None, source: Op { source: \
             DescriptionUncertified { edge: Keyed(EdgeKey(21v1)), error: Row { surface: \
             SurfaceKey(10v1), refusal: ImageEscalated { check: Envelope",
            "dual refused PathSweep(Build { place: None, source: NotFinished { findings: \
             NotFinished { findings: [EdgeCertification { edge: EdgeKey(21v1), error: Row { \
             surface: SurfaceKey(10v1), refusal: ImageEscalated { check: Envelope",
            "Enclosure { lo: 0.0, hi: 1.43686",
        ],
        a_dual_over_interval_stands_where_interval_stands_row,
    );
}

fn a_dual_over_interval_stands_where_interval_stands_row() {
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let mut nodes = 0usize;
    let mut refused = 0usize;
    let mut parted_at = Vec::new();
    for (name, doc) in documents() {
        let plain = editor_core::test_support::evaluate::<Interval>(
            &doc,
            None,
            &CancelToken::new(),
            &opts,
            tol,
        );
        let dual = editor_core::test_support::evaluate_unbound::<DualInterval>(
            &doc,
            &CancelToken::new(),
            &opts,
            tol,
        );
        nodes += plain.stands().count();
        refused += plain
            .stands()
            .filter(|(_, stand)| matches!(stand, Err(NodeStanding::Failed { .. })))
            .count();
        for line in parted(&plain, &dual) {
            parted_at.push(format!("{name}: {line}"));
        }
    }
    println!("Interval: {nodes} nodes, {refused} refused");
    assert!(
        parted_at.is_empty(),
        "Dual<Interval> parts from Interval at {} nodes:\n{}",
        parted_at.len(),
        parted_at.join("\n")
    );
}

/// **An unbound dual run is the run its record governs**: bound to its
/// record, a dual build of a document the record completes stands at
/// every node where the unbound one stands and runs the same finishes.
/// Red if the unbound test door reaches a node, or a finish, that the
/// production door does not.
#[cfg(debug_assertions)]
#[test]
fn an_unbound_dual_run_is_the_bound_run_where_the_record_completes() {
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let counted = |run: &mut dyn FnMut()| {
        let before = topo::finishes_on_this_thread();
        run();
        topo::finishes_on_this_thread() - before
    };
    let mut parted_at = Vec::new();
    let mut compared = 0usize;
    for (name, doc) in documents() {
        let mut record = None;
        let record_finishes = counted(&mut || {
            record = Some(editor_core::test_support::evaluate::<f64>(
                &doc,
                None,
                &CancelToken::new(),
                &opts.of_record(),
                tol,
            ));
        });
        let completes = record.unwrap().stands().all(|(_, stand)| stand.is_ok());
        if !completes {
            continue;
        }
        let mut bound = None;
        // The bound door builds its record first: its finishes are the
        // record's and then the dual run's.
        let bound_finishes = counted(&mut || {
            bound = Some(editor_core::test_support::evaluate_bound::<Dual64>(
                &doc,
                None,
                &CancelToken::new(),
                &opts,
                tol,
            ));
        }) - record_finishes;
        let mut unbound = None;
        let unbound_finishes = counted(&mut || {
            unbound = Some(editor_core::test_support::evaluate_unbound::<Dual64>(
                &doc,
                &CancelToken::new(),
                &opts,
                tol,
            ));
        });
        let (bound, unbound) = (bound.unwrap(), unbound.unwrap());
        for line in parted(&bound, &unbound) {
            parted_at.push(format!("{name}: {line}"));
        }
        if bound_finishes != unbound_finishes {
            parted_at.push(format!(
                "{name}: bound {bound_finishes} finishes, unbound {unbound_finishes}"
            ));
        }
        compared += 1;
    }
    assert!(compared >= 30, "the corpus completes at f64: {compared}");
    assert!(parted_at.is_empty(), "{}", parted_at.join("\n"));
}

/// **A dual build of a document whose profile reads a trace builds the
/// nominal `f64` evaluation inside itself** (`evaluate_at_descent`'s
/// `nominal_ev`, which the profile's first pass reads its traced faces
/// off): it stands where the plain build stands at every node, and runs
/// its own finishes and the nominal build's, twice the plain build's.
/// The corpus holds no such document, so the finish-count row
/// (`a_dual_build_runs_its_plain_builds_finishes`) does not meet this.
/// Red if a traced document parts at a dual, and red (to be re-pinned
/// equal) the day a dual build reads its traces off its own base bodies.
#[cfg(debug_assertions)]
#[test]
fn a_traced_profiles_dual_build_runs_its_nominal_build_inside_itself() {
    use crate::intent_s6_c_trace as trace;
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let scene = trace::traced_boss(
        trace::RADIUS,
        Some(trace::RADIUS_HALF_WIDTH),
        trace::boss_steps(),
    );
    let before = topo::finishes_on_this_thread();
    let plain = editor_core::test_support::evaluate::<f64>(
        &scene.doc,
        None,
        &CancelToken::new(),
        &opts,
        tol,
    );
    let plain_finishes = topo::finishes_on_this_thread() - before;
    let before = topo::finishes_on_this_thread();
    let dual = editor_core::test_support::evaluate_unbound::<Dual64>(
        &scene.doc,
        &CancelToken::new(),
        &opts,
        tol,
    );
    let dual_finishes = topo::finishes_on_this_thread() - before;
    assert!(plain_finishes > 0, "the plain build finishes");
    assert_eq!(parted(&plain, &dual), Vec::<String>::new(), "node for node");
    assert_eq!(
        dual_finishes,
        2 * plain_finishes,
        "the dual build's finishes are its own and its nominal build's"
    );
}
