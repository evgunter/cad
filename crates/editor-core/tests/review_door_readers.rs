//! **What the readers of a door's counting hold, and how often it is run**
//! (`editor_core::product::Census`): from the review of the readers' logs.
//!
//! Each node that reads such a door is held to the log it leaves when it,
//! and only what it reads, is evaluated: in the whole document one node
//! after another, in a pool of four, and rebuilt over a run in which
//! another reader of the same door had asked.
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI: the row at the `Probe`
//! scalar pins how often a counting is run and reads no K sample, so the
//! K sweep has nothing to take from it. The row at the other scalars runs
//! on every merge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use editor_core::eval::{OwnRecord, evaluate_reads};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, BodyRead, CancelToken, EvalOptions, Evaluation, Node, PriorRun, ProfileDoc,
    RecipeNodeId, TargetAxis,
};
use geom_core::k_stats::Bracket;
use geom_core::sym::DriveMemo;
use geom_core::{Interval, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::{self, drive_table, insert, on_pool, on_table};

type Log = (usize, usize, usize, String);

/// What `node` logged, by text (a margin may be no number), or its refusal.
/// A failed node's log is held too.
fn log<T: topo::AtRestPolicy + geom_core::Decide>(ev: &Evaluation<T>, node: RecipeNodeId) -> Log {
    match ev.stand(node) {
        Ok(s) => (
            s.verdicts().len(),
            s.escalations().len(),
            s.marks().len(),
            format!("{:?}{:?}{:?}", s.verdicts(), s.escalations(), s.marks()),
        ),
        Err(e) => (0, 0, 0, format!("{e:?}")),
    }
}

fn replay<R>(table: Option<&Arc<DriveMemo>>, run: impl FnOnce() -> R) -> R {
    match table {
        Some(table) => on_table(table, run),
        None => run(),
    }
}

fn only<T: OwnRecord>(
    table: Option<&Arc<DriveMemo>>,
    doc: &ProfileDoc,
    opts: &EvalOptions,
    reads: &[RecipeNodeId],
    prior: Option<&Evaluation<T>>,
) -> Evaluation<T> {
    replay(table, || {
        evaluate_reads::<T>(
            doc,
            reads,
            prior.map(|ev| ev as &dyn PriorRun<T>),
            &CancelToken::new(),
            opts,
            Tol::witness(),
        )
    })
    .unwrap_or_else(|_| panic!("nothing stops the run"))
    .into_evaluation()
}

/// The nodes that read something carrying a census, and every such node's
/// log alone against the whole run's.
fn sweep<T: OwnRecord>(
    lane: &str,
    name: &str,
    doc: &ProfileDoc,
    opts: &EvalOptions,
    table: Option<&Arc<DriveMemo>>,
) -> (usize, Vec<String>) {
    let run = |parallel| {
        let opts = EvalOptions {
            parallel,
            ..opts.clone()
        };
        evaluate::<T>(doc, None, &CancelToken::new(), &opts, Tol::witness())
    };
    let serial = replay(table, || run(false));
    let censused = |id: RecipeNodeId| {
        serial
            .stand(id)
            .is_ok_and(|s| s.carry().census.is_some() || s.carry().pieces.is_some())
    };
    let readers: Vec<RecipeNodeId> = (doc.ids().into_iter())
        .filter(|&id| doc.upstream(id).into_iter().any(censused))
        .collect();
    let mut parted = Vec::new();
    let alone: Vec<Log> = readers
        .iter()
        .map(|&r| log(&only::<T>(table, doc, opts, &[r], None), r))
        .collect();
    let mut hold = |how: &str, ev: &Evaluation<T>, k: usize| {
        let now = log(ev, readers[k]);
        if now != alone[k] {
            parted.push(format!(
                "{lane} {name} {how} {:?}: {:?} against {:?} alone",
                readers[k],
                (now.0, now.1, now.2),
                (alone[k].0, alone[k].1, alone[k].2)
            ));
        }
    };
    (0..readers.len()).for_each(|k| hold("serial", &serial, k));
    if table.is_none() {
        let ev = on_pool(4, || run(true));
        (0..readers.len()).for_each(|k| hold("pool", &ev, k));
    }
    // One reader first, then the whole document over it.
    if let Some(&reader) = readers.first() {
        let earlier = only::<T>(table, doc, opts, &[reader], None);
        let later = replay(table, || {
            evaluate::<T>(
                doc,
                Some(&earlier),
                &CancelToken::new(),
                opts,
                Tol::witness(),
            )
        });
        (0..readers.len()).for_each(|k| hold("over another reader", &later, k));
    }
    (readers.len(), parted)
}

/// One scene at every scalar.
fn at_every_scalar(name: &str, doc: &ProfileDoc, opts: &EvalOptions) {
    let (n, mut parted) = sweep::<f64>("f64", name, doc, opts, None);
    assert!(n >= 2, "{name}: {n} readers");
    parted.extend(sweep::<Interval>("Interval", name, doc, opts, None).1);
    parted.extend(sweep::<Sym<Interval>>("Sym", name, doc, opts, Some(&drive_table())).1);
    assert!(parted.is_empty(), "{parted:#?}");
}

fn assemble(doc: ProfileDoc, of: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(of.iter().map(|&m| m.into()).collect());
    insert(doc, Node::Assemble { members })
}

/// Two readers of `door`: a union and an intersect of it alone.
fn two_readers(doc: ProfileDoc, door: RecipeNodeId) -> ProfileDoc {
    let members = || Bodies::spelled(vec![BodyRead::from(door)]);
    let (doc, _) = insert(doc, Node::Union { members: members() });
    insert(doc, Node::Intersect { members: members() }).0
}

fn cut(doc: ProfileDoc, from: RecipeNodeId, tool: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Subtract {
            from: from.into(),
            tool: Bodies::spelled(vec![tool.into()]),
        },
    )
}

fn stood_block(name: &str) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    insert(doc, fixture::stood(a))
}

/// Two members that share part of a face: the counting decides. Then a cut, a cut of the cut, a meet.
fn touching() -> ProfileDoc {
    let (doc, a) = stood_block("review-door-readers-face");
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, both) = assemble(doc, &[a, b]);
    let doc = two_readers(doc, both);
    let (doc, t) = block_on(doc, a, (1.25, 1.75), (-1.0, 3.0), -1.0, 6.0);
    let (doc, once) = cut(doc, both, t);
    let doc = two_readers(doc, once);
    let (doc, u) = block_on(doc, a, (-1.0, 4.0), (0.75, 1.25), -1.0, 6.0);
    let (doc, twice) = cut(doc, once, u);
    let doc = two_readers(doc, twice);
    let (doc, m) = block_on(doc, a, (0.25, 1.9), (0.25, 1.9), -1.0, 6.0);
    let (doc, meet) = insert(
        doc,
        Node::Intersect {
            members: Bodies::spelled(vec![twice.into(), m.into()]),
        },
    );
    two_readers(doc, meet)
}

#[test]
fn review_members_that_share_a_face_and_cuts_of_cuts() {
    at_every_scalar("face", &touching(), &EvalOptions::default());
}
/// A union of unions, a placed copy of a union, a union of the copy and a
/// door over the same door, and a reader of a door and of a cut of it.
#[test]
fn review_unions_of_unions_copies_and_a_door_read_twice() {
    let (doc, a) = stood_block("review-door-readers-nested");
    let (doc, b) = block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, c) = block_on(doc, a, (2.0, 3.0), (0.0, 2.0), 0.0, 1.0);
    let (doc, d) = block_on(doc, a, (2.0, 3.0), (2.0, 3.0), 0.0, 1.0);
    let (doc, ab) = assemble(doc, &[a, b]);
    let (doc, cd) = assemble(doc, &[c, d]);
    let (doc, all) = assemble(doc, &[ab, cd]);
    let doc = two_readers(doc, all);
    let doc = two_readers(doc, ab);
    let (doc, copy) = insert(doc, fixture::stood(ab));
    let doc = two_readers(doc, copy);
    let (doc, moved) = fixture::slid(doc, a, ab, [10.0, 0.0, 0.0]);
    let (doc, apart) = assemble(doc, &[ab, moved]);
    let doc = two_readers(doc, apart);
    let (doc, t) = block_on(doc, a, (0.75, 1.25), (-1.0, 3.0), -1.0, 6.0);
    let (mut doc, less) = cut(doc, ab, t);
    // One door and a door over it, read by one node, in both orders.
    for pair in [[ab, less], [less, ab]] {
        for union in [true, false] {
            let members = Bodies::spelled(pair.iter().map(|&m| m.into()).collect());
            let node = if union {
                Node::Union { members }
            } else {
                Node::Intersect { members }
            };
            doc = insert(doc, node).0;
        }
    }
    at_every_scalar("nested", &doc, &EvalOptions::default());
}

/// Members that are a family, a part's instances, and a splice.
#[test]
fn review_members_that_are_a_family_and_instances() {
    let tol = Tol::witness();
    let part = ProfileDoc::empty_derived("review-door-readers-part", tol);
    let (part, p) = block(part, (0.0, 1.0), (0.0, 1.0), 0.25);
    let (part, p) = insert(part, fixture::stood(p));
    let (part, q) = block_on(part, p, (0.25, 0.5), (0.25, 0.5), 0.25, 0.5);
    let (part, both) = assemble(part, &[p, q]);
    let part = fixture::step(
        part,
        editor_core::DocEdit::SetProduct {
            product: Some(both.into()),
        },
    )
    .0;
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, tol);
    let opts = fixture::resolver::with_resolver(store);

    let doc = ProfileDoc::empty_derived("review-door-readers-family", tol);
    let (doc, a) = block(doc, (0.0, 2.0), (3.0, 5.0), 1.0);
    let (doc, a) = insert(doc, fixture::stood(a));
    let (doc, tile) = block(doc, (0.0, 1.0), (6.0, 7.0), 0.5);
    let (doc, _, row) = fixture::row(doc, tile, ("i", 3), TargetAxis::X, 1.0);
    let (doc, inst) = insert(doc, fixture::mated_instance(part));
    let (doc, all) = assemble(doc, &[a, inst]);
    let doc = two_readers(doc, all);
    let doc = two_readers(doc, inst);
    let (doc, fam) = insert(
        doc,
        Node::Assemble {
            members: Bodies::Family(row.into()),
        },
    );
    let doc = two_readers(doc, fam);
    let (doc, t) = block_on(doc, a, (0.2, 0.4), (-1.0, 9.0), -1.0, 6.0);
    let (doc, less) = cut(doc, all, t);
    let doc = two_readers(doc, less);
    at_every_scalar("family", &doc, &opts);
}

/// **A landing's log, and its gathers**, over a document whose product a
/// union with many readers: the readers of the checks too.
#[test]
fn review_two_landings_of_one_run_log_alike_with_doors() {
    let doc = touching();
    let tol = Tol::witness();
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let landing = || {
        let log = Bracket::open();
        let gathers = editor_core::product::assemble_gathers(&doc, &ev, tol, None).len();
        (gathers, log.finish())
    };
    let first = landing();
    assert!(first.0 > 0);
    assert!(landing() == first);
}

/// `n` blocks apart, assembled, in a grid.
fn many(name: &str, n: usize) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let (mut doc, a) = stood_block(name);
    let mut of = vec![a];
    for k in 1..n {
        let (x, y) = (3.0 * (k % 20) as f64, 3.0 * (k / 20) as f64);
        let (next, b) = block_on(doc, a, (x, x + 2.0), (y, y + 2.0), 0.0, 1.0);
        doc = next;
        of.push(b);
    }
    let (doc, all) = assemble(doc, &of);
    (doc, a, all)
}

/// How often a union's counting is run for 24 readers of it at `T`.
fn countings_for_24_readers<T: OwnRecord>() -> u64 {
    let (mut doc, _, all) = many("review-door-readers", 6);
    for _ in 0..24 {
        doc = insert(
            doc,
            Node::Union {
                members: Bodies::spelled(vec![all.into()]),
            },
        )
        .0;
    }
    let before = editor_core::gathers_on_this_thread();
    let ev = evaluate::<T>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    drop(ev);
    editor_core::gathers_on_this_thread() - before
}

/// **A counting read by many is run once** where its record can stand for
/// running it again.
#[test]
fn review_a_counting_read_by_many_is_run_once() {
    assert_eq!(countings_for_24_readers::<f64>(), 1, "f64");
    assert_eq!(countings_for_24_readers::<Interval>(), 1, "Interval");
    let table = drive_table();
    let at_sym = on_table(&table, countings_for_24_readers::<Sym<Interval>>);
    assert_eq!(at_sym, 1, "Sym<Interval>");
}

/// **At the `Probe` scalar every reader runs it**: a counting leaves K
/// samples there, which no record holds.
#[cfg(feature = "probe")]
#[test]
fn review_a_counting_is_run_by_every_reader_at_probe() {
    assert_eq!(countings_for_24_readers::<geom_core::Probe>(), 24);
}
