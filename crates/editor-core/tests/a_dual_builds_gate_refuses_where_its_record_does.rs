//! **A dual build's own gate refuses where its build of record refuses,
//! node for node**: every corpus document evaluated at `f64` and at
//! `Dual64` bound to no record (`test_support::evaluate_unbound`), so
//! each node's refusal at the dual is its own build's. At every node the
//! two builds stand alike (a value, a refusal, a poisoning), and where
//! both refuse, they refuse with the same refusal, whole, findings
//! included.
//!
//! The corpus refuses nowhere at `f64`, so the documents the comparison
//! reads beside it are ones whose build refuses: copies of a block placed
//! past the session box, read by a `⊔`, a `∪` and a `⊖`. The session box
//! is asked there of the base, by type (`topo::FinishedBody::asked_at`,
//! `placed_image`): with a dual's ask switched off, these documents build
//! at `Dual64` and the row parts. It cannot tell the base's ask from one
//! asked of the dual body, which decides alike on the value channel; the
//! type holds that. No document a door builds reaches a
//! `NotFinished` at `f64` (a door's finish refusing its own result is a
//! kernel defect, and every door refuses its input first), so the finish
//! gate's own checks are held at `topo` by `over_base::rows` and its
//! review and delta rows, on bodies built raw: finding for finding where
//! the base's gate runs, one of the base's findings where the copy stops
//! first.
//!
//! The record still binds a production dual run; this row is the
//! comparison that binding makes possible. A slow-set row.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus;
use crate::fixture::{self, len, on_frame, square};
use editor_core::{
    Bodies, CancelToken, DocumentId, EvalOptions, Evaluation, Node, NodeStanding, ProfileDoc,
    RecipeNodeId,
};
use geom_core::{Decide, Dual64, Tol};

/// Two copies of a unit block placed in the world at `x0` and `x1` m,
/// under `op`, or under the product's `⊔` where `op` is `None`.
fn copies_apart(name: &'static str, x: [f64; 2], op: Option<u8>) -> (&'static str, ProfileDoc) {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty(DocumentId::derive(name), tol);
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.5, 0.5, 0.5)],
    );
    let (doc, source) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let at = |x: f64| editor_core::test_support::shift([x, 0.0, 0.0]);
    let (doc, a) = editor_core::test_support::in_world(doc, source, &at(x[0]), tol);
    let (doc, b) = editor_core::test_support::in_world(doc, source, &at(x[1]), tol);
    let members = || Bodies::spelled(vec![a.into(), b.into()]);
    let doc = match op {
        None => fixture::assemble_world_copies(doc),
        Some(0) => fixture::insert(doc, Node::Assemble { members: members() }).0,
        Some(1) => fixture::insert(doc, Node::Union { members: members() }).0,
        Some(_) => {
            fixture::insert(
                doc,
                Node::Subtract {
                    from: a.into(),
                    tool: b.into(),
                },
            )
            .0
        }
    };
    (name, doc)
}

/// The documents compared: the corpus, and the refusing ones.
pub(crate) fn documents() -> Vec<(&'static str, ProfileDoc)> {
    let mut docs: Vec<_> = corpus::documents()
        .into_iter()
        .map(|d| (d.name, d.doc))
        .collect();
    docs.extend([
        copies_apart("a-copy-past-the-box", [0.0, 2000.0], None),
        copies_apart("copies-apart-assembled", [900.0, -900.0], Some(0)),
        copies_apart("copies-apart-united", [900.0, -900.0], Some(1)),
        copies_apart("copies-apart-subtracted", [900.0, -900.0], Some(2)),
    ]);
    docs
}

/// What a node's result says: its arm, and a refusal whole.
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

/// The nodes whose standing differs, each with both.
fn parted<T: topo::AtRestPolicy + Decide>(
    plain: &Evaluation<f64>,
    dual: &Evaluation<T>,
) -> Vec<String> {
    let mut parted = Vec::new();
    for (id, _) in plain.stands() {
        let ours = standing(dual, id);
        let theirs = standing(plain, id);
        if ours != theirs {
            parted.push(format!("{id:?}: f64 {theirs}, dual {ours}"));
        }
    }
    for (id, _) in dual.stands() {
        if standing(plain, id) == "absent" {
            parted.push(format!("{id:?}: f64 absent, dual present"));
        }
    }
    parted
}

#[test]
fn a_dual_builds_gate_refuses_where_its_record_does_node_for_node() {
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let mut nodes = 0usize;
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
        nodes += plain.stands().count();
        refused += plain.stands().filter(|(_, stand)| stand.is_err()).count();
        for line in parted(&plain, &dual) {
            parted_at.push(format!("{name}: {line}"));
        }
    }
    println!("compared {nodes} nodes, {refused} refused or poisoned at f64");
    assert!(
        refused >= 4,
        "the refusing documents refuse at f64: {refused} refused nodes"
    );
    assert!(
        parted_at.is_empty(),
        "a dual build's gate and its record's part at {} nodes:\n{}",
        parted_at.len(),
        parted_at.join("\n")
    );
}

/// **The cost of a dual build at one slot, against a plain build**, over
/// the corpus: each document built at `f64` and at `Dual64` (bound to no
/// record), best of three; and, over the dual build's top-level node
/// bodies, the copy-out and the base's finish of the copy run again
/// alone, for their share. That half copies and gates every node's body,
/// where the build gates each at its own finish, so its shares are a
/// ceiling. A measurement, not a gate: the ratio of totals has read 1.17
/// to 1.26 over boxes and loads, and per document 0.79 to 1.83 beside a
/// compile, so a bar at the undertaking (1.1 to 1.5 plain builds) would
/// hold only on a quiet runner, and the gate's runners are shared. It is
/// re-taken, and reported, at each unit that moves it:
///
/// `RAYON_NUM_THREADS=1 cargo nextest run -p editor-core --all-features
/// --run-ignored only -E 'test(the_cost_of_a_dual_build)' --no-capture`
#[test]
#[ignore = "a measurement for the report; asserts nothing"]
fn the_cost_of_a_dual_build_at_one_slot() {
    use std::time::Instant;
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let best = |f: &dyn Fn()| {
        (0..3)
            .map(|_| {
                let t = Instant::now();
                f();
                t.elapsed().as_secs_f64()
            })
            .fold(f64::INFINITY, f64::min)
    };
    let (mut plain_s, mut dual_s, mut copy_s, mut gate_s) = (0.0, 0.0, 0.0, 0.0);
    let mut bodies = 0usize;
    for d in corpus::documents() {
        let p = best(&|| {
            editor_core::test_support::evaluate::<f64>(
                &d.doc,
                None,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        let q = best(&|| {
            editor_core::test_support::evaluate_unbound::<Dual64>(
                &d.doc,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        let dual = editor_core::test_support::evaluate_unbound::<Dual64>(
            &d.doc,
            &CancelToken::new(),
            &opts,
            tol,
        );
        let (mut c, mut g) = (0.0, 0.0);
        for (id, _) in dual.stands() {
            let Some(v) = dual.value(id) else { continue };
            let body = match &v.payload {
                editor_core::ValuePayload::Body(b) => crate::fixture::in_space(b),
                editor_core::ValuePayload::Boolean(editor_core::BooleanValue::Body {
                    body,
                    ..
                }) => crate::fixture::in_space(body),
                _ => continue,
            };
            let t = Instant::now();
            let Ok(copy) = topo::copy_out::copied_out(&body, tol) else {
                continue;
            };
            c += t.elapsed().as_secs_f64();
            let t = Instant::now();
            let _ = topo::finish(topo::Built::of(copy), tol);
            g += t.elapsed().as_secs_f64();
            bodies += 1;
        }
        println!(
            "{:<28} plain {:>8.2} ms  dual {:>8.2} ms  ({:.2})  copy {:>7.2} ms  gate {:>7.2} ms",
            d.name,
            p * 1e3,
            q * 1e3,
            q / p,
            c * 1e3,
            g * 1e3
        );
        plain_s += p;
        dual_s += q;
        copy_s += c;
        gate_s += g;
    }
    println!(
        "TOTAL plain {:.1} ms, dual {:.1} ms = {:.2} plain builds; over {bodies} top-level \
         bodies, copy-out {:.2} and the base's gate {:.2} of a plain build",
        plain_s * 1e3,
        dual_s * 1e3,
        dual_s / plain_s,
        copy_s / plain_s,
        gate_s / plain_s
    );
}

/// The documents whose dual build runs one finish more than its plain
/// build: one `⊔` over finished arrivals each, at either base.
#[cfg(debug_assertions)]
const DERIVED_AT_A_GATHER: [&str; 8] = [
    "heat_sink",
    "declared_tangency",
    "kitchen_sink",
    "cut_cylinder",
    "part_select",
    "pin_in_bore",
    "blocks_on_one_floor",
    "path_sweeps",
];

/// **Every inner finish copies out**: a dual build runs every finish its
/// plain build runs (`topo::finishes_on_this_thread`, which counts the
/// base's certifying finish), per document, at an `f64` base and at an
/// `Interval` base. It runs more in two places, each pinned: a `⊔` over
/// finished arrivals, whose gate at the base carries their verdicts and at
/// a dual derives them, since a dual's arrival hands the graft no verdict
/// (`work/dualfinish/a-duals-gather-derives-the-verdicts-its-finished-arrivals-hold.md`),
/// pinned by name; and a document that reads a trace, whose dual build
/// runs its nominal build inside itself, pinned at twice its finishes.
#[cfg(debug_assertions)]
#[test]
fn a_dual_build_runs_its_plain_builds_finishes() {
    let tol = Tol::witness();
    let opts = EvalOptions::default();
    let counted = |run: &dyn Fn()| {
        let before = topo::finishes_on_this_thread();
        run();
        topo::finishes_on_this_thread() - before
    };
    let mut total = [0u64; 2];
    let mut parted_at = Vec::new();
    for (name, doc) in documents() {
        let plain = counted(&|| {
            editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, tol);
        });
        let dual = counted(&|| {
            editor_core::test_support::evaluate_unbound::<Dual64>(
                &doc,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        let interval = counted(&|| {
            editor_core::test_support::evaluate::<geom_core::Interval>(
                &doc,
                None,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        let dual_interval = counted(&|| {
            editor_core::test_support::evaluate_unbound::<geom_core::DualInterval>(
                &doc,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        total[0] += plain;
        total[1] += interval;
        let derived = u64::from(DERIVED_AT_A_GATHER.contains(&name));
        if (plain + derived, interval + derived) != (dual, dual_interval) {
            parted_at.push(format!(
                "{name}: f64 {plain}, Dual64 {dual}; Interval {interval}, Dual<Interval> \
                 {dual_interval}"
            ));
        }
    }
    // The second exception: a document that reads a trace, whose dual
    // build runs a whole nominal `f64` build inside itself
    // (`work/dualfinish/a-dual-build-of-a-traced-profile-runs-a-whole-nominal-build-inside-itself.md`).
    {
        use crate::intent_s6_c_trace as trace;
        let scene = trace::traced_boss(
            trace::RADIUS,
            Some(trace::RADIUS_HALF_WIDTH),
            trace::boss_steps(),
        );
        let plain = counted(&|| {
            editor_core::test_support::evaluate::<f64>(
                &scene.doc,
                None,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        let dual = counted(&|| {
            editor_core::test_support::evaluate_unbound::<Dual64>(
                &scene.doc,
                &CancelToken::new(),
                &opts,
                tol,
            );
        });
        if dual != 2 * plain {
            parted_at.push(format!(
                "the traced boss: f64 {plain}, Dual64 {dual}, its nested nominal build's \
                 {plain} besides"
            ));
        }
    }
    println!("finishes: f64 {}, Interval {}", total[0], total[1]);
    assert!(total[0] > 0 && total[1] > 0, "the builds finish");
    assert!(
        parted_at.is_empty(),
        "a dual build's finishes part from its plain build's:\n{}",
        parted_at.join("\n")
    );
}
