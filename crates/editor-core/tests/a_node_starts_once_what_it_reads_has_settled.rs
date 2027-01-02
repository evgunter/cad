//! **The schedule is nobody's to see but in time**: a run whose nodes
//! start as soon as what they read has settled makes the serial walk's
//! results, records and refusals, whatever finished first; and while it
//! goes on, each node says where it is ([`Owed`]).
//!
//! The rows, and what each holds:
//!
//! - random documents under a schedule drawn by a seed, on one seat and
//!   on four, against the serial walk: values, records, refusals, which
//!   nodes ran and which were reused, and where a budget ran out;
//! - two parts built in a drawn order: their records are listed in the
//!   document's;
//! - one operation held back: everything beside it settles, and what
//!   reads it says which node it waits for;
//! - what a run says of how far it is: a count that only rises, to all it
//!   was asked for where the run is whole, and the nodes that run, in the
//!   order they started;
//! - a run stopped while nodes run: each is settled or stopped, and what
//!   settled is the serial walk's;
//! - a wide document of cheap nodes starts a bounded number of
//!   threads;
//! - a run asked for inside a check records checks on every seat, and a
//!   caller that is shown the run may map in parallel itself.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

use crate::blocks::block;
use crate::fixture::{self, on_pool};
use editor_core::{
    Bodies, CancelToken, Coord, DocEdit, DocRef, EvalOptions, Evaluation, Formula, Halted, HowFar,
    Node, NotStanding, Owed, PriorRun, ProfileDoc, RecipeNodeId, Rehearsal, RunWatch, SlotId,
    TargetAxis, Underway, evaluate_seen,
};
use geom_core::Tol;
use test_utils::fuzz::{self, Rng};

type Ran = Result<Evaluation<f64>, Underway<f64>>;

/// What serial walks met.
#[derive(Debug, Default)]
struct Met {
    failed: usize,
    poisoned: usize,
    reused: usize,
    out: usize,
}

impl Met {
    fn of(ran: &Ran) -> Self {
        let (standings, reused): (Vec<_>, _) = match ran {
            Ok(ev) => (
                ev.stands().filter_map(|(_, s)| s.err()).collect(),
                ev.reused,
            ),
            Err(run) => (
                run.stands().filter_map(|(_, s)| s.err()).collect(),
                run.reused(),
            ),
        };
        let poisoned = standings.iter().filter(|s| s.through().is_some()).count();
        Self {
            failed: standings.len() - poisoned,
            poisoned,
            reused,
            out: usize::from(ran.is_err()),
        }
    }

    fn add(&mut self, other: &Self) {
        self.failed += other.failed;
        self.poisoned += other.poisoned;
        self.reused += other.reused;
        self.out += other.out;
    }
}

/// A part of two blocks, one on the other, and another of a row of two.
fn parts(tol: Tol) -> (fixture::resolver::PartStore, Vec<DocRef>) {
    let mut store = fixture::resolver::PartStore::default();
    let refs = ["one", "two"]
        .iter()
        .zip([0.5, 0.75])
        .map(|(name, height)| {
            let doc = ProfileDoc::empty_derived(&format!("schedule-part-{name}"), tol);
            let (doc, base) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.25);
            let (doc, base) = fixture::insert(doc, fixture::stood(base));
            let (doc, post) = block(doc, (0.25, 0.5), (0.25, 0.5), height);
            let (doc, post) = fixture::slid(doc, base, post, [0.0, 0.0, 0.25]);
            let (doc, both) = fixture::insert(
                doc,
                Node::Assemble {
                    members: Bodies::spelled(vec![base.into(), post.into()]),
                },
            );
            let product = DocEdit::SetProduct {
                product: Some(editor_core::Operand::Node(both)),
            };
            store.insert(fixture::step(doc, product).0, tol)
        })
        .collect();
    (store, refs)
}

/// **A document drawn by `rng`**: blocks, copies of them on one another,
/// cuts and unions of what stands, rows of copies and instances of parts,
/// some of the blocks with no height, so that they fail and what reads
/// them is poisoned; and, in one of ten steps or more, a `⊔` that two nodes read. And the steps that its families list, which is what a
/// run is charged against its member budget.
fn drawn(rng: &mut Rng, parts: &[DocRef], size: usize) -> (ProfileDoc, u64) {
    let tol = Tol::witness();
    let mut steps = 0;
    let mut doc = ProfileDoc::empty_derived("schedule-drawn", tol);
    let (next, stock) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (next, stock) = fixture::insert(next, fixture::stood(stock));
    doc = next;
    let mut blocks = Vec::new();
    let mut standing = vec![stock];
    for k in 0..size {
        let at = 0.13 * rng.range(0.0, 10.0);
        (doc, _) = match rng.below(7) {
            0 | 1 => {
                let (next, made) = block(doc, (at, at + 0.7), (0.3, 0.9), 0.5);
                blocks.push(made);
                (next, made)
            }
            2 | 3 if !blocks.is_empty() => {
                let body = blocks[rng.below(blocks.len())];
                let up = 0.77 + 0.011 * rng.range(0.0, 10.0);
                let (next, made) = fixture::slid(doc, stock, body, [0.1, 0.17, up]);
                standing.push(made);
                (next, made)
            }
            4 => {
                let tool = standing[rng.below(standing.len())];
                let from = standing[rng.below(standing.len())];
                let node = if rng.below(2) == 0 {
                    Node::Subtract {
                        from: from.into(),
                        tool: tool.into(),
                    }
                } else {
                    Node::Assemble {
                        members: Bodies::spelled(vec![from.into(), tool.into()]),
                    }
                };
                match doc.apply(
                    &DocEdit::InsertNode {
                        node: Box::new(node.clone()),
                        fresh: Vec::new(),
                    },
                    tol,
                ) {
                    Ok(_) => {
                        let (next, made) = fixture::insert(doc, node);
                        standing.push(made);
                        (next, made)
                    }
                    // Two bodies that the edit door will not combine.
                    Err(_) => (doc, stock),
                }
            }
            5 if !blocks.is_empty() => {
                let count = u32::try_from(1 + rng.below(3)).unwrap();
                steps += u64::from(count);
                let (next, i) = fixture::index(doc, &format!("i{k}"), i64::from(count));
                let along = Formula::mul(fixture::scalar_of(i), fixture::len(1.0)).unwrap();
                let body = blocks[rng.below(blocks.len())];
                fixture::family_of(next, body, vec![(Coord::slide(TargetAxis::X), along)])
            }
            _ => fixture::insert(doc, fixture::mated_instance(parts[rng.below(parts.len())])),
        };
    }
    for &body in &blocks {
        if rng.below(6) == 0 {
            doc = flattened(&doc, body);
        }
    }
    // It takes longer than all the rest of a small one.
    let doc = if size < 10 {
        doc
    } else {
        read_by_two(doc, stock)
    };
    (doc, steps)
}

/// `doc` with a `⊔` of `stock` and a post on it, and two cuts of that `⊔`:
/// whichever starts first runs its census.
fn read_by_two(doc: ProfileDoc, stock: RecipeNodeId) -> ProfileDoc {
    let (doc, post) = block(doc, (0.0, 0.3), (0.0, 0.3), 0.4);
    let (doc, post) = fixture::slid(doc, stock, post, [0.2, 0.2, 1.0]);
    let (mut doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![stock.into(), post.into()]),
        },
    );
    for y in [0.7, 1.2] {
        let (next, tool) = block(doc, (0.0, 0.3), (0.0, 0.3), 3.0);
        let (next, tool) = fixture::slid(next, stock, tool, [1.3, y, -1.0]);
        let cut = Node::Subtract {
            from: both.into(),
            tool: tool.into(),
        };
        doc = fixture::insert(next, cut).0;
    }
    doc
}

/// `doc` with the block `body` given no height: its extrude fails.
fn flattened(doc: &ProfileDoc, body: RecipeNodeId) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node: body,
        slot: SlotId::Distance,
        value: fixture::len(0.0).into(),
        fresh: Vec::new(),
    };
    fixture::step(doc.clone(), edit).0
}

/// Everything a run says: how it ended, what stands for each node and
/// what is recorded of it, and what it counted. A door's census says in
/// its `Debug` whether a reader has run it yet, which is no part of it.
fn said(ran: &Ran) -> String {
    let (stands, end) = match ran {
        Ok(ev) => (
            ev.stands()
                .map(|(id, stand)| (id, format!("{stand:?} {:?}", ev.node_error(id))))
                .collect::<Vec<_>>(),
            format!(
                "whole: {} ran, {} reused, {} parts, in {:?}",
                ev.recomputed, ev.reused, ev.part_evaluations, ev.order
            ),
        ),
        Err(run) => (
            run.stands()
                .map(|(id, stand)| (id, format!("{stand:?}")))
                .collect(),
            format!(
                "{:?}: {} ran, {} reused, {} parts, owes {:?}",
                run.halted(),
                run.recomputed(),
                run.reused(),
                run.part_evaluations(),
                run.order()
                    .iter()
                    .map(|&id| run.owed(id))
                    .collect::<Vec<_>>()
            ),
        ),
    };
    let stands: String = stands
        .into_iter()
        .map(|(id, stand)| format!("{id:?}: {stand}\n"))
        .collect();
    format!("{stands}{end}").replace("run: true", "run: false")
}

fn evaluated(doc: &ProfileDoc, prior: Option<&dyn PriorRun<f64>>, opts: &EvalOptions) -> Ran {
    editor_core::evaluate(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

fn drawn_schedule(opts: &EvalOptions, seed: u64) -> EvalOptions {
    EvalOptions {
        parallel: true,
        rehearsal: Some(Rehearsal {
            draw: Some(seed),
            before: None,
        }),
        ..opts.clone()
    }
}

/// One document drawn by `rng`, its next one, and their runs under
/// schedules that `rng` draws, each against the serial walk's.
fn compared(rng: &mut Rng, size: usize) -> Met {
    let (store, parts) = parts(Tol::witness());
    let (doc, steps) = drawn(rng, &parts, size);
    let mut opts = fixture::resolver::with_resolver(store);
    if steps > 0 && rng.below(3) > 0 {
        opts.member_budget = rng.next_u64() % steps;
    }
    let extrudes: Vec<RecipeNodeId> = (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .collect();
    let edited = flattened(&doc, extrudes[rng.below(extrudes.len())]);
    let serial = evaluated(&doc, None, &opts);
    let serial_over = |ran: &Ran| match ran {
        Ok(ev) => evaluated(&edited, Some(ev), &opts),
        Err(run) => evaluated(&edited, Some(run), &opts),
    };
    let serial_next = serial_over(&serial);
    for threads in [1, 4] {
        let drawn = drawn_schedule(&opts, rng.next_u64());
        let ran = on_pool(threads, || evaluated(&doc, None, &drawn));
        assert_eq!(said(&ran), said(&serial), "{threads} threads, from nothing");
        // The records of the parts and the memo, by what the next run
        // makes of them.
        let next = on_pool(threads, || match &ran {
            Ok(ev) => evaluated(&edited, Some(ev), &drawn),
            Err(run) => evaluated(&edited, Some(run), &drawn),
        });
        assert_eq!(
            said(&next),
            said(&serial_next),
            "{threads} threads, over it"
        );
    }
    let mut met = Met::of(&serial);
    met.add(&Met::of(&serial_next));
    met
}

/// **Whatever finishes first, a run says what the serial walk says.** Red
/// if a budget is charged in the order nodes start.
#[test]
fn a_drawn_schedule_says_what_the_serial_walk_says() {
    let mut rng = fuzz::start("a_drawn_schedule_says_what_the_serial_walk_says");
    compared(&mut rng, 2);
}

/// The same over more and larger documents, among which some nodes fail,
/// some are reused, and some runs go out of their budget: the sweep
/// counts each, and is red if it met none. Slow set, for its length.
#[test]
fn drawn_schedules_say_what_the_serial_walk_says_over_many_documents() {
    let label = "drawn_schedules_say_what_the_serial_walk_says_over_many_documents";
    compared_over_many(&mut fuzz::start(label));
}

/// The same over the documents of one seed, one of which holds a `⊔` whose
/// census two nodes read, and a schedule that starts the later of them
/// first. Red if the census is recorded by whoever asks first. Slow set,
/// for its length.
#[test]
fn a_census_that_two_nodes_read_is_recorded_alike_over_many_documents() {
    let label = "a_census_that_two_nodes_read_is_recorded_alike_over_many_documents";
    compared_over_many(&mut fuzz::pinned(label, 0xa77f_0859_655b_7e88));
}

fn compared_over_many(rng: &mut fuzz::Rng) {
    let mut met = Met::default();
    for _ in 0..fuzz::scaled(24) {
        met.add(&compared(rng, 10));
    }
    assert!(
        met.failed > 0 && met.poisoned > 0 && met.reused > 0 && met.out > 0,
        "the documents drawn are too plain: {met:?}"
    );
}

/// **What a part's build recorded is listed where the serial walk lists
/// it**, whichever part was built first: two parts under schedules drawn on
/// one seat, some of which build the second first. Red if the records are
/// listed in the order the parts are built.
#[test]
fn the_parts_records_are_listed_in_the_documents_order() {
    let tol = Tol::witness();
    let mut store = fixture::resolver::PartStore::default();
    let doc = [0.5, 0.75].into_iter().fold(
        ProfileDoc::empty_derived("schedule-two-parts", tol),
        |doc, height| {
            let part = ProfileDoc::empty_derived(&format!("schedule-part-{height}"), tol);
            let (part, made) = block(part, (0.0, 1.0), (0.0, 1.0), height);
            let (part, _) = fixture::insert(part, fixture::stood(made));
            let part = store.insert(part, tol);
            fixture::insert(doc, fixture::mated_instance(part)).0
        },
    );
    let opts = fixture::resolver::with_resolver(store);
    let listed = |opts: &EvalOptions| -> Vec<DocRef> {
        let ev = evaluated(&doc, None, opts).expect("nothing stops it");
        ev.parts_sym.iter().map(|&(part, _)| part).collect()
    };
    let serial = listed(&opts);
    assert_eq!(serial.len(), 2, "two parts are built");
    for seed in 0..4 {
        assert_eq!(listed(&drawn_schedule(&opts, seed)), serial, "seed {seed}");
    }
}

/// Holds one node's operation until it is let go, or fails the run after
/// a minute, so that a schedule that waits for it goes red.
struct Held {
    node: RecipeNodeId,
    go: Mutex<Receiver<()>>,
}

fn held(node: RecipeNodeId) -> (Sender<()>, Rehearsal) {
    let (let_go, go) = channel();
    let held = Held {
        node,
        go: Mutex::new(go),
    };
    let before = Arc::new(move |id| {
        if id == held.node {
            let go = held.go.lock().unwrap();
            go.recv_timeout(Duration::from_secs(60))
                .expect("everything beside the held node settles without it");
        }
    });
    let rehearsal = Rehearsal {
        draw: None,
        before: Some(before),
    };
    (let_go, rehearsal)
}

/// Two blocks, `slow` and `beside`, each copied to the world, a copy of a
/// copy of each, and `both` over the two chains.
struct Beside {
    doc: ProfileDoc,
    slow: RecipeNodeId,
    /// What reads `slow`, nearest first.
    above: Vec<RecipeNodeId>,
    /// What does not.
    beside: Vec<RecipeNodeId>,
}

fn beside() -> Beside {
    let doc = ProfileDoc::empty_derived("schedule-beside", Tol::witness());
    let (doc, slow) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, other) = block(doc, (3.0, 4.0), (0.0, 1.0), 0.5);
    let (doc, slow_w) = fixture::insert(doc, fixture::stood(slow));
    let (doc, other_w) = fixture::insert(doc, fixture::stood(other));
    let (doc, third) = block(doc, (6.0, 7.0), (0.0, 1.0), 0.5);
    let (doc, third_w) = fixture::slid(doc, other_w, third, [0.0, 0.0, 0.0]);
    let (doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![other_w.into(), third_w.into()]),
        },
    );
    let mut beside = vec![other, other_w, third, third_w, both];
    for body in [slow, other, third] {
        beside.extend(doc.upstream(body));
    }
    Beside {
        doc,
        slow,
        above: vec![slow_w],
        beside,
    }
}

/// **A node waits for what it reads, and for nothing else.** With one
/// block's operation held back, every node that does not read it settles,
/// the block says that it is running, and what reads it says that it
/// waits for the block. Red (the held node gives up) if a node waits for
/// its level, or for a node it does not read.
#[test]
fn a_held_operation_holds_only_what_reads_it() {
    let Beside {
        doc,
        slow,
        above,
        beside,
    } = beside();
    let (let_go, rehearsal) = held(slow);
    let seen_beside = Mutex::new(false);
    let opts = EvalOptions {
        parallel: true,
        rehearsal: Some(rehearsal),
        ..EvalOptions::default()
    };
    let let_go = Mutex::new(let_go);
    let seen = |run: &Underway<f64>| {
        assert_eq!(run.halted(), None, "the run goes on");
        let mut done = seen_beside.lock().unwrap();
        if *done || run.owed(slow) != Some(Owed::Running) {
            return;
        }
        for &id in &above {
            assert_eq!(run.owed(id), Some(Owed::Waiting { on: slow }));
            assert_eq!(
                run.stand(id).expect_err("it waits"),
                NotStanding::Owed {
                    node: id,
                    owed: Owed::Waiting { on: slow }
                }
            );
        }
        if beside.iter().all(|&id| run.owed(id).is_none()) {
            // What settled is handed out whole, while the block still runs.
            let settled = run.reads(&beside).expect("everything beside it settled");
            assert!(settled.stands().all(|(_, stand)| stand.is_ok()));
            *done = true;
            let_go.lock().unwrap().send(()).unwrap();
        }
    };
    let cancel = CancelToken::new();
    let ran = on_pool(2, || {
        evaluate_seen(
            &doc,
            None,
            &cancel,
            &opts,
            &RunWatch::telling(&seen),
            Tol::witness(),
        )
    });
    assert!(*seen_beside.lock().unwrap());
    let serial = evaluated(&doc, None, &EvalOptions::default());
    assert_eq!(said(&ran), said(&serial), "and it is the serial walk's");
}

/// The states that a run of `doc` over `prior` is seen in, and how it ended.
fn states(
    doc: &ProfileDoc,
    prior: Option<&Evaluation<f64>>,
    cancel: &CancelToken,
    opts: &EvalOptions,
) -> (Vec<Underway<f64>>, Ran) {
    let states = Mutex::new(Vec::new());
    let seen = |run: &Underway<f64>| states.lock().unwrap().push(run.clone());
    let watch = RunWatch::telling(&seen);
    let ran = on_pool(2, || {
        let prior = prior.map(|prior| prior as &dyn PriorRun<f64>);
        evaluate_seen(doc, prior, cancel, opts, &watch, Tol::witness())
    });
    (states.into_inner().unwrap(), ran)
}

/// The counts of `states`, each of which is one more than the one before it or
/// the same, of the same number.
fn counts(states: &[Underway<f64>]) -> Vec<HowFar> {
    let counts: Vec<HowFar> = states.iter().map(Underway::how_far).collect();
    for pair in counts.windows(2) {
        assert_eq!(pair[0].of, pair[1].of);
        let risen = pair[1].settled.checked_sub(pair[0].settled);
        assert!(risen.is_some_and(|by| by <= 1), "{pair:?}");
    }
    for (run, count) in states.iter().zip(&counts) {
        let settled = run.stands().count();
        assert_eq!(count.settled, settled, "what has a result is settled");
        for id in run.running() {
            assert_eq!(run.owed(id), Some(Owed::Running));
        }
    }
    counts
}

/// **A run counts the nodes that have settled, of all it was asked for**: to
/// the last one where it is whole, a family as one node however many members
/// it has, and what the run before had made among the settled ones.
///
/// Red if a family counts its members, if what a memo held is left out of
/// either number, or if the count falls or ends short.
#[test]
fn a_run_counts_what_has_settled() {
    let row = |count| {
        let doc = ProfileDoc::empty_derived("schedule-counted", Tol::witness());
        let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
        let (doc, _, family) = fixture::row(doc, body, ("k", count), TargetAxis::X, 2.0);
        let (doc, other) = block(doc, (0.0, 1.0), (3.0, 4.0), 0.5);
        let (doc, _) = fixture::insert(doc, fixture::stood(other));
        (doc, family)
    };
    let opts = EvalOptions {
        parallel: true,
        ..EvalOptions::default()
    };
    let (three, _) = row(3);
    let (seen, whole) = states(&three, None, &CancelToken::new(), &opts);
    let whole = whole.expect("nothing stops it");
    let nodes = whole.stands().count();
    let first = counts(&seen);
    assert_eq!(
        first[0],
        HowFar {
            settled: 0,
            of: nodes
        }
    );
    assert_eq!(
        first.last(),
        Some(&HowFar {
            settled: nodes,
            of: nodes
        })
    );

    // Two members more: the one node that runs is the family.
    let (five, family) = row(5);
    let (seen, again) = states(&five, Some(&whole), &CancelToken::new(), &opts);
    again.expect("nothing stops it");
    let again = counts(&seen);
    assert_eq!(
        again.last(),
        Some(&HowFar {
            settled: nodes,
            of: nodes
        })
    );
    let ran: BTreeSet<_> = seen.iter().flat_map(Underway::running).collect();
    assert_eq!(ran, [family].into());
    for (run, count) in seen.iter().zip(&again) {
        let held = count.settled - run.recomputed();
        assert_eq!(run.reused(), held, "what was held is settled");
    }
    let held = seen.last().map(Underway::reused);
    assert_eq!(held, Some(nodes - 1), "the premise");
}

/// **A run stopped under way ends short of all it was asked for**, and says so
/// in the run that comes back as in the last one shown.
#[test]
fn a_canceled_run_ends_short() {
    let doc = ProfileDoc::empty_derived("schedule-short", Tol::witness());
    let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, _, family) = fixture::row(doc, body, ("k", 5), TargetAxis::X, 2.0);
    let cancel = CancelToken::new();
    let stop = cancel.clone();
    let opts = before(EvalOptions::default(), move |id| {
        if id == family {
            stop.cancel();
        }
    });
    let (seen, run) = states(&doc, None, &cancel, &opts);
    let run = run.expect_err("it is stopped");
    let nodes = evaluated(&doc, None, &EvalOptions::default())
        .expect("nothing stops it")
        .stands()
        .count();
    let short = HowFar {
        settled: nodes - 1,
        of: nodes,
    };
    assert_eq!(counts(&seen).last(), Some(&short), "no member counts");
    assert_eq!((run.how_far(), run.running()), (short, Vec::new()));
}

/// **Of the nodes that run at once, the one that started first is first**,
/// where it is later in the document. Red if they are in the document's
/// order.
#[test]
fn the_nodes_that_run_are_in_the_order_they_started() {
    let doc = ProfileDoc::empty_derived("schedule-running", Tol::witness());
    let (doc, first) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, next) = fixture::insert(doc, fixture::stood(first));
    let (doc, late) = block(doc, (3.0, 4.0), (0.0, 1.0), 0.5);
    let (let_go, rehearsal) = held(late);
    let holds = rehearsal.before.expect("it holds");
    let (begun, began) = channel();
    let (begun, began) = (Mutex::new(begun), Mutex::new(began));
    // `first` ends once `late` has begun, and `late` once `next` has.
    let opts = before(
        EvalOptions {
            parallel: true,
            ..EvalOptions::default()
        },
        move |id| {
            if id == late {
                begun.lock().unwrap().send(()).unwrap();
            }
            if id == first {
                let began = began.lock().unwrap().recv_timeout(Duration::from_secs(60));
                began.expect("the later block starts beside it");
            }
            holds(id);
        },
    );
    let (let_go, both) = (Mutex::new(let_go), Mutex::new(None));
    let seen = |run: &Underway<f64>| {
        if run.owed(next) == Some(Owed::Running) && both.lock().unwrap().is_none() {
            *both.lock().unwrap() = Some(run.running());
            let_go.lock().unwrap().send(()).unwrap();
        }
    };
    let (cancel, watch) = (CancelToken::new(), RunWatch::telling(&seen));
    on_pool(2, || {
        evaluate_seen(&doc, None, &cancel, &opts, &watch, Tol::witness())
    })
    .expect("nothing stops it");
    assert!(next < late, "the premise");
    assert_eq!(both.into_inner().unwrap(), Some(vec![late, next]));
}

/// **A run is copied for each look that keeps it, and not for each node**:
/// looked at before some of its nodes and before none, it makes as many
/// copies as looks and none. Red if a state is copied at a step after
/// which nobody looked.
#[cfg(debug_assertions)]
#[test]
fn a_run_is_copied_once_for_each_look() {
    let doc = ProfileDoc::empty_derived("schedule-looks", Tol::witness());
    let (doc, _) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _) = block(doc, (2.0, 3.0), (0.0, 1.0), 1.0);
    let (doc, _) = block(doc, (4.0, 5.0), (0.0, 1.0), 1.0);
    let order: Vec<RecipeNodeId> = doc.ids().into_iter().collect();
    let copies = |looked_at: &[RecipeNodeId]| {
        let watch: Arc<RunWatch<'static, f64>> = Arc::default();
        let taken = Arc::new(Mutex::new(Vec::new()));
        let (looks, keeps, at) = (Arc::clone(&watch), Arc::clone(&taken), looked_at.to_vec());
        let opts = EvalOptions {
            rehearsal: Some(Rehearsal {
                draw: None,
                before: Some(Arc::new(move |id| {
                    if at.contains(&id) {
                        let state = looks.look().expect("it went a step");
                        assert_eq!(state.owed(id), Some(Owed::Running));
                        assert!(looks.look().is_none(), "a state is taken once");
                        keeps.lock().unwrap().push(state);
                    }
                })),
            }),
            ..EvalOptions::default()
        };
        let before = editor_core::EvalCounters::on_this_thread();
        evaluate_seen(
            &doc,
            None,
            &CancelToken::new(),
            &opts,
            &watch,
            Tol::witness(),
        )
        .expect("nothing stops it");
        assert!(watch.look().is_none(), "the run has ended");
        assert_eq!(taken.lock().unwrap().len(), looked_at.len());
        editor_core::EvalCounters::on_this_thread()
            .since(before)
            .run_copies
    };
    assert!(order.len() > 4, "the premise: more nodes than looks");
    assert_eq!(copies(&[]), 0);
    assert_eq!(copies(&[order[1], order[3]]), 2);
}

/// **A run canceled while an operation runs finishes it and starts no
/// other**: each node is settled or stopped, and what settled is what the
/// serial walk makes. Red if a stopped run leaves a node running or
/// waiting, or hands out a result that a whole run would not.
#[test]
fn a_run_canceled_under_way_is_settled_or_stopped() {
    let Beside {
        doc, slow, above, ..
    } = beside();
    let cancel = CancelToken::new();
    let stop = cancel.clone();
    let opts = EvalOptions {
        parallel: true,
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(Arc::new(move |id| {
                if id == slow {
                    stop.cancel();
                }
            })),
        }),
        ..EvalOptions::default()
    };
    let ran = on_pool(3, || {
        editor_core::evaluate::<f64>(&doc, None, &cancel, &opts, Tol::witness())
    });
    let run = ran.expect_err("it was canceled");
    assert_eq!(run.halted(), Some(Halted::Canceled));
    assert!(run.stand(slow).is_ok(), "what was running finished");
    assert_eq!(run.owed(above[0]), Some(Owed::Stopped));
    let whole = evaluated(&doc, None, &EvalOptions::default()).expect("nothing stops it");
    for &id in run.order() {
        match run.owed(id) {
            Some(owed) => assert_eq!(owed, Owed::Stopped, "{id:?}"),
            None => assert_eq!(
                format!("{:?}", run.stand(id).unwrap()),
                format!("{:?}", whole.stand(id).unwrap()),
                "{id:?}"
            ),
        }
    }
}

/// **Many cheap nodes meet few threads**: the operations of a
/// wide document run on no more seats than the caller's pool has
/// threads. Red if the run starts a thread for each ready node.
#[test]
fn a_wide_document_runs_on_as_many_seats_as_the_pool() {
    let doc = wide(30);
    let on = Arc::new(Mutex::new(BTreeSet::new()));
    let log = Arc::clone(&on);
    let opts = EvalOptions {
        parallel: true,
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(Arc::new(move |_| {
                let (thread, width) = (std::thread::current(), rayon::current_num_threads());
                log.lock()
                    .unwrap()
                    .insert((format!("{:?}", thread.id()), width));
            })),
        }),
        ..EvalOptions::default()
    };
    let ran = on_pool(4, || evaluated(&doc, None, &opts));
    ran.expect("nothing stops it");
    // A step runs on some thread of the pool it is lent, so the threads
    // seen are at most those of the caller's and of three pools.
    let on = on.lock().unwrap();
    assert!(on.len() <= 1 + 4 + 2 + 1, "{on:?}");
}

/// `n` blocks that read nothing of one another.
fn wide(n: u32) -> ProfileDoc {
    (0..n).fold(
        ProfileDoc::empty_derived("schedule-wide", Tol::witness()),
        |doc, k| {
            let at = 2.0 * f64::from(k);
            block(doc, (at, at + 1.0), (0.0, 1.0), 0.5).0
        },
    )
}

/// `opts` in parallel, with `before` called at the start of each node.
fn before(opts: EvalOptions, before: impl Fn(RecipeNodeId) + Send + Sync + 'static) -> EvalOptions {
    EvalOptions {
        parallel: true,
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(Arc::new(before)),
        }),
        ..opts
    }
}

/// **A caller that is shown the run may map in parallel itself**, where
/// every worker of the process's shared pool is such a caller. Red (it
/// gives up after a minute) if a hired seat shows the run outside its pool:
/// the map then waits for the shared pool, whose workers wait for the seat.
#[test]
fn a_caller_shown_the_run_may_map_in_parallel() {
    use rayon::prelude::*;
    let (say, ended) = channel();
    std::thread::spawn(move || {
        let doc = wide(6);
        let callers = rayon::current_num_threads();
        let all = Barrier::new(callers);
        let opts = before(EvalOptions::default(), |_| {
            std::thread::sleep(Duration::from_millis(1));
        });
        let seen = |_: &Underway<f64>| {
            let sum: usize = (0..64usize).into_par_iter().sum();
            assert_eq!(sum, 2016);
        };
        (0..callers).into_par_iter().with_max_len(1).for_each(|_| {
            all.wait();
            let cancel = CancelToken::new();
            evaluate_seen(
                &doc,
                None,
                &cancel,
                &opts,
                &RunWatch::telling(&seen),
                Tol::witness(),
            )
            .expect("nothing stops it");
        });
        say.send(()).expect("the row waits");
    });
    (ended.recv_timeout(Duration::from_secs(60))).expect("the runs end");
}

/// **A run asked for inside a check records checks**, whichever seat a node
/// ran on. Red if a hired seat runs its steps without the caller's role.
#[test]
fn a_run_inside_a_check_records_checks_on_every_seat() {
    let (doc, _) = fixture::two_blocks_and_their_union("schedule-inside-a-check");
    let roles = |opts: &EvalOptions| -> Vec<_> {
        let ran = on_pool(4, || {
            geom_core::k_stats::checking(|| evaluated(&doc, None, opts))
        });
        (ran.expect("nothing stops it").stands())
            .filter_map(|(id, stand)| Some((id, stand.ok()?.verdicts().to_vec())))
            .map(|(id, said)| (id, said.iter().map(|v| v.role).collect::<Vec<_>>()))
            .collect()
    };
    let serial = roles(&EvalOptions::default());
    assert!(serial.iter().any(|(_, roles)| !roles.is_empty()));
    // Both blocks are held for a while, so a hired seat runs one.
    let slowly = before(EvalOptions::default(), |_| {
        std::thread::sleep(Duration::from_millis(2));
    });
    assert_eq!(roles(&slowly), serial);
}

/// **A family stopped among its members is stopped, and not running**, in
/// the run that comes back and in the last one shown.
#[test]
fn a_family_stopped_among_its_members_is_stopped() {
    let doc = ProfileDoc::empty_derived("schedule-family-stopped", Tol::witness());
    let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, _, family) = fixture::row(doc, body, ("k", 5), TargetAxis::X, 2.0);
    let cancel = CancelToken::new();
    let stop = cancel.clone();
    let opts = before(EvalOptions::default(), move |id| {
        if id == family {
            stop.cancel();
        }
    });
    let last = Mutex::new(None);
    let seen = |run: &Underway<f64>| *last.lock().unwrap() = Some(run.clone());
    let run = evaluate_seen(
        &doc,
        None,
        &cancel,
        &opts,
        &RunWatch::telling(&seen),
        Tol::witness(),
    )
    .expect_err("it is stopped");
    let shown = last.into_inner().unwrap().expect("it was shown");
    for run in [run, shown] {
        assert_eq!(run.owed(family), Some(Owed::Stopped));
        assert_eq!(run.halted(), Some(Halted::Canceled));
    }
}

/// **An instance is running while its part is built.** Red if only the
/// node's own step says so.
#[test]
fn an_instance_runs_while_its_part_is_built() {
    let tol = Tol::witness();
    let (store, parts) = parts(tol);
    let (doc, instance) = fixture::insert(
        ProfileDoc::empty_derived("schedule-part-runs", tol),
        fixture::mated_instance(parts[0]),
    );
    let opts = fixture::resolver::with_resolver(store);
    let first = Mutex::new(None);
    let seen = |run: &Underway<f64>| {
        let mut first = first.lock().unwrap();
        first.get_or_insert((run.owed(instance), run.part_evaluations()));
    };
    evaluate_seen(
        &doc,
        None,
        &CancelToken::new(),
        &opts,
        &RunWatch::telling(&seen),
        tol,
    )
    .expect("nothing stops it");
    let first = first.into_inner().unwrap();
    assert_eq!(first, Some((Some(Owed::Running), 0)));
}

/// **A run that panicked is not seen where it was watched**, neither after
/// it nor after a next run there that is refused before its first node.
/// Red if the watch keeps the run a panic ended: it reads as going on, and
/// as the state of the run asked for next.
#[test]
fn a_watch_forgets_a_run_that_panicked() {
    let doc = beside().doc;
    let at = doc.ids()[1];
    let watch: RunWatch<'static, f64> = RunWatch::new();
    let opts = EvalOptions {
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(Arc::new(move |id| assert_ne!(id, at, "the planted panic"))),
        }),
        ..EvalOptions::default()
    };
    let run = |opts: &EvalOptions| {
        evaluate_seen(
            &doc,
            None,
            &CancelToken::new(),
            opts,
            &watch,
            Tol::witness(),
        )
    };
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&opts).is_ok()));
    assert!(ended.is_err(), "the premise: the run panicked");
    // A box and symbols together are refused before any node.
    let refused = run(&EvalOptions {
        param_box: Some(Arc::new(editor_core::ParamBox::from_axes(
            std::collections::BTreeMap::new(),
        ))),
        symbols: true,
        ..EvalOptions::default()
    });
    assert!(refused.expect("it ends").refused_whole(), "the premise");
    let seen = watch.look().map(|run| run.owed(at));
    assert_eq!(seen, None, "a state of the run that panicked");
}
