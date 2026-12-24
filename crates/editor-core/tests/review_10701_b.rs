//! **Review of PR 10701 (B): a node starts once what it reads has
//! settled.** Scenarios the reviewer made happen, each against the serial
//! walk. No row here needs a clock to pass; the ignored ones print counts
//! and times for a reader and assert only what no clock decides.
//!
//! Red at the head `ecd9258de`:
//!
//! - `review_two_readers_of_one_assembly_record_alike_whichever_ran_first`
//!   and `..._under_a_drawn_schedule`: an assembly's census runs in the
//!   reader that asks first, and logs there, so which of two cuts holds
//!   its decisions is the schedule's to say. The PR's own slow row
//!   (`drawn_schedules_say_what_the_serial_walk_says_over_many_documents`)
//!   is red on it at `CAD_FUZZ_SEED=0xa77f0859655b7e88`.
//! - `review_which_of_two_panics_a_run_hands_on_is_the_serial_walks`: the
//!   panic a run hands on is the one that arrived first.
//!
//! The others are green there. Two are rows that the review found
//! missing, and each was seen red under the mutant its comment names:
//! `review_the_threads_counts_are_the_serial_walks` and
//! `review_what_is_shown_as_nodes_settle_is_the_finished_runs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::blocks::block;
use crate::fixture::{self, on_pool};
use editor_core::{
    Bodies, CancelToken, DocEdit, DocRef, EvalOptions, Evaluation, Halted, Node, Owed, PriorRun,
    ProfileDoc, RecipeNodeId, Rehearsal, SlotId, Underway, evaluate_seen,
};
use geom_core::Tol;

type Ran = Result<Evaluation<f64>, Underway<f64>>;

/// Two parts, each a block stood in its world.
fn parts(tol: Tol) -> (fixture::resolver::PartStore, Vec<DocRef>) {
    let mut store = fixture::resolver::PartStore::default();
    let refs = [0.5, 0.75]
        .into_iter()
        .map(|height| {
            let part = ProfileDoc::empty_derived(&format!("review-10701-b-part-{height}"), tol);
            let (part, made) = block(part, (0.0, 1.0), (0.0, 1.0), height);
            let (part, _) = fixture::insert(part, fixture::stood(made));
            store.insert(part, tol)
        })
        .collect();
    (store, refs)
}

/// A plate; posts that stand on it; a post on a post; a block with no
/// height, which fails, and a copy of it, which is poisoned; an assembly
/// of two posts; and three instances of two parts.
fn mixed() -> (ProfileDoc, EvalOptions) {
    let tol = Tol::witness();
    let (store, parts) = parts(tol);
    let doc = ProfileDoc::empty_derived("review-10701-b-mixed", tol);
    let (doc, plate) = block(doc, (0.0, 20.0), (0.0, 20.0), 1.0);
    let (mut doc, plate) = fixture::insert(doc, fixture::stood(plate));
    let mut placed = Vec::new();
    for k in 0..5 {
        let (next, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 2.0);
        let (next, at) = fixture::slid(next, plate, post, [3.0 * f64::from(k), 0.5, 1.0]);
        doc = next;
        placed.push(at);
    }
    let (doc, upper) = block(doc, (0.0, 0.5), (0.0, 0.5), 1.0);
    let (doc, _) = fixture::slid(doc, placed[0], upper, [0.0, 0.0, 2.0]);
    let (doc, flat) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _) = fixture::slid(doc, plate, flat, [0.0, 6.0, 1.0]);
    let flatten = DocEdit::SetParam {
        node: flat,
        slot: SlotId::Distance,
        value: fixture::len(0.0).into(),
        fresh: Vec::new(),
    };
    let doc = fixture::step(doc, flatten).0;
    let (doc, _) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![placed[1].into(), placed[2].into()]),
        },
    );
    let doc = [0, 1, 0].into_iter().fold(doc, |doc, k| {
        fixture::insert(doc, fixture::mated_instance(parts[k])).0
    });
    (doc, fixture::resolver::with_resolver(store))
}

/// What stands for each node, and what is recorded of it.
fn stands(ran: &Ran) -> BTreeMap<RecipeNodeId, String> {
    match ran {
        Ok(ev) => (ev.stands())
            .map(|(id, stand)| (id, format!("{stand:?}")))
            .collect(),
        Err(run) => (run.stands())
            .map(|(id, stand)| (id, format!("{stand:?}")))
            .collect(),
    }
}

fn counts(ran: &Ran) -> (usize, usize, usize) {
    match ran {
        Ok(ev) => (ev.recomputed, ev.reused, ev.part_evaluations),
        Err(run) => (run.recomputed(), run.reused(), run.part_evaluations()),
    }
}

fn evaluated(doc: &ProfileDoc, prior: Option<&dyn PriorRun<f64>>, opts: &EvalOptions) -> Ran {
    editor_core::evaluate(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

fn drawn(
    opts: &EvalOptions,
    seed: u64,
    before: Option<Arc<dyn Fn(RecipeNodeId) + Send + Sync>>,
) -> EvalOptions {
    EvalOptions {
        parallel: true,
        rehearsal: Some(Rehearsal {
            draw: Some(seed),
            before,
        }),
        ..opts.clone()
    }
}

/// The fixture is what it says: something fails, something is poisoned,
/// and two parts are built.
#[test]
fn review_the_mixed_document_fails_poisons_and_builds_parts() {
    let (doc, opts) = mixed();
    let ev = evaluated(&doc, None, &opts).ok().expect("nothing stops it");
    let standings: Vec<_> = ev.stands().filter_map(|(_, s)| s.err()).collect();
    assert!(
        standings.iter().any(|s| s.through().is_some()),
        "{standings:?}"
    );
    assert!(
        standings.iter().any(|s| s.through().is_none()),
        "{standings:?}"
    );
    assert_eq!(ev.part_evaluations, 2);
}

/// **Which panic a run hands on does not depend on what ran first.** Two
/// operations panic, each with its node's name. The serial walk meets the
/// earlier in the document's order, always. Under a drawn schedule the
/// run hands on whichever arrived first (`crew.rs`, `Crew::sit`: the first
/// panic recorded is kept), so the same document says two things.
///
/// The schedule is drawn on one seat so that the row needs no clock. On a
/// machine it is two seats, and the later node the quicker to panic.
#[test]
fn review_which_of_two_panics_a_run_hands_on_is_the_serial_walks() {
    let doc = (0..4).fold(
        ProfileDoc::empty_derived("review-10701-b-panics", Tol::witness()),
        |doc, k| {
            let at = 2.0 * f64::from(k);
            block(doc, (at, at + 1.0), (0.0, 1.0), 0.5).0
        },
    );
    let extrudes: Vec<RecipeNodeId> = (doc.ids().into_iter())
        .filter(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .collect();
    let panicking = [extrudes[0], extrudes[3]];
    let before: Arc<dyn Fn(RecipeNodeId) + Send + Sync> = Arc::new(move |id| {
        if panicking.contains(&id) {
            std::panic::panic_any(format!("{id:?}"));
        }
    });
    let handed_on = |opts: &EvalOptions| -> String {
        let caught = catch_unwind(AssertUnwindSafe(|| evaluated(&doc, None, opts)));
        let said = caught.err().expect("the run panics");
        *said.downcast::<String>().expect("the step's own word")
    };
    let serial = handed_on(&EvalOptions {
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(Arc::clone(&before)),
        }),
        ..EvalOptions::default()
    });
    assert_eq!(serial, format!("{:?}", panicking[0]));
    let said: BTreeSet<String> = (0..16)
        .map(|seed| {
            handed_on(&drawn(
                &EvalOptions::default(),
                seed,
                Some(Arc::clone(&before)),
            ))
        })
        .collect();
    assert_eq!(said, BTreeSet::from([serial]), "one document, one panic");
}

/// **What a run counts on its caller's thread is the serial walk's**
/// (`EvalCounters`), whichever threads its steps ran on, from nothing and
/// over a prior. The PR's drawn rows compare `recomputed` and `reused`,
/// and nothing there reads the thread's counts under a drawn schedule.
/// Red if `counters::count` is not called where the run ends
/// (`eval/mod.rs`, the loop over `walk.asides`).
#[cfg(debug_assertions)]
#[test]
fn review_the_threads_counts_are_the_serial_walks() {
    use editor_core::EvalCounters;
    let (doc, opts) = mixed();
    let counted = |opts: &EvalOptions, threads: usize| {
        on_pool(threads, || {
            let before = EvalCounters::on_this_thread();
            let ran = evaluated(&doc, None, opts);
            let first = EvalCounters::on_this_thread().since(before);
            let again = match &ran {
                Ok(ev) => evaluated(&doc, Some(ev), opts),
                Err(run) => evaluated(&doc, Some(run), opts),
            };
            let second = EvalCounters::on_this_thread().since(before);
            (first, second, counts(&ran), counts(&again))
        })
    };
    let serial = counted(&opts, 1);
    assert!(
        serial.0.nodes_run > 0 && serial.0.evaluations > 0,
        "{serial:?}"
    );
    for seed in 0..6 {
        for threads in [1, 4] {
            assert_eq!(
                counted(&drawn(&opts, seed, None), threads),
                serial,
                "seed {seed}, {threads} threads"
            );
        }
    }
}

/// **What a caller is shown as nodes settle**: each node settles once and
/// stays as it settled, never before what it reads, a node shown running
/// has everything it reads settled, the counts only grow, and what each
/// node settled as is what the finished run holds. Under schedules drawn
/// on four seats, over a document that fails, poisons and builds parts.
#[test]
fn review_what_is_shown_as_nodes_settle_is_the_finished_runs() {
    let (doc, opts) = mixed();
    let serial = stands(&evaluated(&doc, None, &opts));
    for seed in 0..8 {
        let shown: Mutex<Vec<Underway<f64>>> = Mutex::new(Vec::new());
        let seen = |run: &Underway<f64>| shown.lock().unwrap().push(run.clone());
        let opts = drawn(&opts, seed, None);
        let ran = on_pool(4, || {
            evaluate_seen(
                &doc,
                None,
                &CancelToken::new(),
                &opts,
                &seen,
                Tol::witness(),
            )
        });
        let whole = ran.ok().expect("nothing stops it");
        let shown = shown.into_inner().unwrap();
        let mut settled: BTreeMap<RecipeNodeId, String> = BTreeMap::new();
        let mut counted = 0;
        let mut running: BTreeSet<RecipeNodeId> = BTreeSet::new();
        let mut began: BTreeMap<RecipeNodeId, usize> = BTreeMap::new();
        for run in &shown {
            let now_running: BTreeSet<RecipeNodeId> = (run.order().iter().copied())
                .filter(|&id| run.owed(id) == Some(Owed::Running))
                .collect();
            for &id in now_running.difference(&running) {
                *began.entry(id).or_default() += 1;
            }
            running = now_running;
            assert_eq!(run.halted(), None);
            let now: BTreeMap<RecipeNodeId, String> = (run.stands())
                .map(|(id, stand)| (id, format!("{stand:?}")))
                .collect();
            for (id, was) in &settled {
                assert_eq!(
                    now.get(id),
                    Some(was),
                    "seed {seed}: {id:?} stays as it settled"
                );
            }
            for &id in run.order() {
                let reads_settled =
                    (doc.upstream(id).into_iter()).all(|read| now.contains_key(&read));
                match run.owed(id) {
                    None => assert!(reads_settled, "seed {seed}: {id:?} before what it reads"),
                    Some(Owed::Running | Owed::Queued) => {
                        assert!(reads_settled, "seed {seed}: {id:?} starts early");
                    }
                    Some(Owed::Waiting { on }) => {
                        assert!(!reads_settled, "seed {seed}: {id:?} waits for nothing");
                        assert!(
                            matches!(run.owed(on), Some(Owed::Running | Owed::Queued)),
                            "seed {seed}: {id:?} waits on {on:?}, which is {:?}",
                            run.owed(on)
                        );
                    }
                    Some(Owed::Stopped) => panic!("seed {seed}: nothing stopped this run"),
                }
            }
            // What has settled is handed out whole, as a door takes it.
            let ids: Vec<RecipeNodeId> = now.keys().copied().collect();
            let handed = run.reads(&ids).ok().expect("they have settled");
            for &id in &ids {
                assert_eq!(format!("{:?}", handed.stand(id)), now[&id]);
            }
            let at = run.recomputed() + run.reused();
            assert!(at >= counted, "seed {seed}: the counts only grow");
            counted = at;
            settled = now;
        }
        assert_eq!(
            settled, serial,
            "seed {seed}: the last shown holds every node"
        );
        // An instance says that it runs while its part is built, and again
        // while its own operation runs; any other node once. Red if a part
        // being built is not said of its instances (`Walk::started`).
        for &id in &doc.ids() {
            let instance = matches!(doc.node(id), Some(Node::InstantiatePart { .. }));
            assert_eq!(
                began.get(&id).copied(),
                Some(if instance { 2 } else { 1 }),
                "seed {seed}: {id:?}"
            );
        }
        assert_eq!(stands(&Ok(whole)), serial, "seed {seed}");
        // Once as it starts and once as it settles, for each node and part.
        assert_eq!(shown.len(), 2 * (doc.ids().len() + 2), "seed {seed}");
    }
}

/// **A run canceled at any node's start leaves a sound run and a sound
/// memo**: each node is settled as the whole run settles it or is stopped,
/// none is left running or waiting, and the run after it, over the
/// canceled one, makes the whole run's results, taking again nothing that
/// had settled. The cancel is raised as the `k`th operation starts, for
/// every `k`, under a drawn schedule on three seats.
#[test]
fn review_a_run_canceled_at_any_start_leaves_a_sound_memo() {
    let (doc, opts) = mixed();
    let whole = evaluated(&doc, None, &opts);
    let whole_stands = stands(&whole);
    let ran_nodes = counts(&whole).0;
    let never_served = match &whole {
        Ok(ev) => counts(&evaluated(&doc, Some(ev), &opts)).0,
        Err(_) => panic!("nothing stops it"),
    };
    assert!(
        never_served <= 1,
        "only the block that fails: {never_served}"
    );
    let mut cut = 0;
    for k in 0..doc.ids().len() {
        let cancel = CancelToken::new();
        let (stop, started) = (cancel.clone(), AtomicUsize::new(0));
        let before: Arc<dyn Fn(RecipeNodeId) + Send + Sync> = Arc::new(move |_| {
            if started.fetch_add(1, Ordering::SeqCst) == k {
                stop.cancel();
            }
        });
        let drawn = drawn(&opts, 7 + k as u64, Some(before));
        let ran = on_pool(3, || {
            editor_core::evaluate::<f64>(&doc, None, &cancel, &drawn, Tol::witness())
        });
        let settled = stands(&ran);
        for (id, stand) in &settled {
            assert_eq!(Some(stand), whole_stands.get(id), "cancel at {k}: {id:?}");
        }
        if let Err(run) = &ran {
            cut += 1;
            assert_eq!(run.halted(), Some(Halted::Canceled), "cancel at {k}");
            for &id in run.order() {
                assert!(
                    matches!(run.owed(id), None | Some(Owed::Stopped)),
                    "cancel at {k}: {id:?} is {:?}",
                    run.owed(id)
                );
            }
        }
        let over = match &ran {
            Ok(ev) => evaluated(&doc, Some(ev), &opts),
            Err(run) => evaluated(&doc, Some(run), &opts),
        };
        assert_eq!(
            stands(&over),
            whole_stands,
            "cancel at {k}: the run over it"
        );
        let (again, reused, _) = counts(&over);
        assert_eq!(again + reused, ran_nodes, "cancel at {k}");
        // A node that failed is run again by any run over it, so the most
        // that runs again is what had not settled and what a run over the
        // whole one runs again.
        let unsettled = ran_nodes - counts(&ran).0;
        assert!(
            (unsettled..=unsettled + never_served).contains(&again),
            "cancel at {k}: {again} ran again, of {unsettled} that had not settled"
        );
    }
    assert!(cut > doc.ids().len() / 2, "few runs were cut: {cut}");
}

/// The threads of this process now.
fn threads_now() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with("Threads:")).unwrap();
    line["Threads:".len()..].trim().parse().unwrap()
}

/// `n` blocks that read nothing of one another.
fn wide(n: u32) -> ProfileDoc {
    (0..n).fold(
        ProfileDoc::empty_derived("review-10701-b-wide", Tol::witness()),
        |doc, k| {
            let at = 2.0 * f64::from(k);
            block(doc, (at, at + 1.0), (0.0, 1.0), 0.5).0
        },
    )
}

/// The most threads the process had while `doc` ran in a pool of `n`,
/// past what it had with that pool built and idle.
fn most_threads_over(doc: &ProfileDoc, n: usize, inner: Option<&ProfileDoc>) -> usize {
    let most = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&most);
    let inner = inner.cloned();
    let before: Arc<dyn Fn(RecipeNodeId) + Send + Sync> = Arc::new(move |_| {
        if let Some(inner) = &inner {
            let opts = EvalOptions {
                parallel: true,
                ..EvalOptions::default()
            };
            evaluated(inner, None, &opts)
                .ok()
                .expect("nothing stops it");
        }
        seen.fetch_max(threads_now(), Ordering::SeqCst);
    });
    let opts = EvalOptions {
        parallel: true,
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(before),
        }),
        ..EvalOptions::default()
    };
    on_pool(n, || {
        let idle = threads_now();
        evaluated(doc, None, &opts).ok().expect("nothing stops it");
        most.load(Ordering::SeqCst).saturating_sub(idle)
    })
}

/// Counts for a reader: the threads a run adds to its caller's pool, what
/// stays once it is over, and whether that grows. Run it alone:
/// `--ignored --nocapture --test-threads 1 review_10701_b::review_threads`.
#[test]
#[ignore = "prints thread counts; run alone"]
fn review_threads_a_run_adds_and_an_idle_process_keeps() {
    let settle = || std::thread::sleep(std::time::Duration::from_millis(300));
    let doc = wide(60);
    let start = threads_now();
    println!("THREADS at start {start}");
    for n in [1, 2, 3, 4, 8, 16, 32] {
        let added = most_threads_over(&doc, n, None);
        settle();
        println!(
            "THREADS pool {n:>2}: a run adds {added:>3} (bound 4n = {}), idle after {}",
            4 * n,
            threads_now() - start
        );
        assert!(added < 4 * n, "pool {n}: {added}");
    }
    for round in 0..3 {
        for n in [32, 5, 7, 13, 4, 2, 24] {
            most_threads_over(&doc, n, None);
        }
        settle();
        println!(
            "THREADS round {round} of pools of seven widths: idle after {}",
            threads_now() - start
        );
    }
    let small = wide(8);
    for n in [2, 4, 8] {
        let added = most_threads_over(&small, n, Some(&small));
        settle();
        println!(
            "THREADS pool {n:>2}: a run whose every step runs a run adds {added:>3}, idle after {}",
            threads_now() - start
        );
    }
    for callers in [2, 4, 8] {
        let most = std::thread::scope(|scope| {
            let runs: Vec<_> = (0..callers)
                .map(|_| scope.spawn(|| most_threads_over(&doc, 4, None)))
                .collect();
            runs.into_iter()
                .map(|run| run.join().unwrap())
                .max()
                .unwrap()
        });
        settle();
        println!(
            "THREADS {callers} callers at once in pools of 4: most seen past one caller's idle {most}, idle after {}",
            threads_now() - start
        );
    }
}

/// **A deep document builds alike on a hired thread and on its caller's**:
/// two stacks of posts, each post on the one below, under drawn schedules
/// on four seats, against the serial walk on a thread with the stack that
/// a rayon worker has. Ignored for its length alone.
#[test]
#[ignore = "about a minute unoptimised"]
fn review_a_deep_document_builds_on_a_hired_thread() {
    let doc = crate::review_10701_b_time::stacks(2, 120);
    let opts = EvalOptions::default();
    let serial = stands(&on_pool(1, || evaluated(&doc, None, &opts)));
    assert!(serial.len() > 700);
    for seed in 0..2 {
        let ran = on_pool(4, || evaluated(&doc, None, &drawn(&opts, seed, None)));
        assert!(stands(&ran) == serial, "seed {seed}");
    }
}

/// Two blocks assembled, and two cuts that each read the assembly: the
/// document, and the cuts in the document's order.
fn two_readers_of_one_assembly() -> (ProfileDoc, [RecipeNodeId; 2]) {
    let doc = ProfileDoc::empty_derived("review-10701-b-two-readers", Tol::witness());
    let (doc, base) = block(doc, (0.0, 4.0), (0.0, 4.0), 1.0);
    let (doc, base) = fixture::insert(doc, fixture::stood(base));
    let (doc, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, post) = fixture::slid(doc, base, post, [1.0, 1.0, 1.0]);
    let (doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![base.into(), post.into()]),
        },
    );
    let (doc, tool) = block(doc, (0.0, 0.5), (0.0, 0.5), 3.0);
    let (doc, first_tool) = fixture::slid(doc, base, tool, [3.0, 3.0, -1.0]);
    let (doc, tool) = block(doc, (0.0, 0.5), (0.0, 0.5), 3.0);
    let (doc, second_tool) = fixture::slid(doc, base, tool, [3.0, 0.25, -1.0]);
    let cut = |tool: RecipeNodeId| Node::Subtract {
        from: both.into(),
        tool: tool.into(),
    };
    let (doc, first) = fixture::insert(doc, cut(first_tool));
    let (doc, second) = fixture::insert(doc, cut(second_tool));
    (doc, [first, second])
}

/// **What a node records does not depend on which node ran first**, on
/// two threads: of two cuts that read one assembly, the earlier in the
/// document's order is held back until the later has settled. Each then
/// holds the record that the serial walk gives it.
///
/// Red at the head: the assembly's census runs lazily in whichever reader
/// asks first (`product::Census::verdict`, a `OnceLock` in a value that
/// both read), and its decisions are logged on that reader. The serial
/// walk logs them on the first cut, and this run on the second. It is
/// `work/borders/a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first.md`,
/// which says that the order of evaluation fixes the reader; here it no
/// longer does.
#[test]
fn review_two_readers_of_one_assembly_record_alike_whichever_ran_first() {
    use std::sync::mpsc::channel;
    use std::time::Duration;
    let (doc, [first, second]) = two_readers_of_one_assembly();
    let serial = evaluated(&doc, None, &EvalOptions::default());
    let serial = stands(&serial);
    assert!(serial[&first].starts_with("Ok(") && serial[&second].starts_with("Ok("));
    let (let_go, go) = channel::<()>();
    let (let_go, go) = (Mutex::new(Some(let_go)), Mutex::new(go));
    let before: Arc<dyn Fn(RecipeNodeId) + Send + Sync> = Arc::new(move |id| {
        if id == first {
            (go.lock().unwrap())
                .recv_timeout(Duration::from_secs(60))
                .expect("the later cut settles without the earlier");
        }
    });
    let seen = |run: &Underway<f64>| {
        if run.owed(second).is_none()
            && let Some(let_go) = let_go.lock().unwrap().take()
        {
            let_go.send(()).unwrap();
        }
    };
    let opts = EvalOptions {
        parallel: true,
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(before),
        }),
        ..EvalOptions::default()
    };
    let ran = on_pool(2, || {
        evaluate_seen(
            &doc,
            None,
            &CancelToken::new(),
            &opts,
            &seen,
            Tol::witness(),
        )
    });
    let ran = stands(&ran);
    for (cut, id) in [("first", first), ("second", second)] {
        assert!(
            ran[&id] == serial[&id],
            "the {cut} cut records {} bytes where the serial walk records {}",
            ran[&id].len(),
            serial[&id].len()
        );
    }
    assert!(ran == serial);
}

/// The same with nothing held and no schedule drawn: `parallel: true` in
/// a pool of two, as the viewer's next PR will ask for it. Whether it is
/// red depends on whether the two cuts overlap in time, which on the
/// reviewer's 4 cores they did in every run: both then find the census
/// not yet run, both run it (`Census::verdict` computes outside its
/// `OnceLock`), and both log it, so the later cut holds decisions that
/// the serial walk gives the earlier alone. A row for a reader to see it
/// by; the row above is the one that needs no luck.
#[test]
#[ignore = "red or green by timing: it shows what a machine does with no hook"]
fn review_two_readers_of_one_assembly_record_alike_in_a_pool_of_two() {
    let (doc, _) = two_readers_of_one_assembly();
    let serial = stands(&evaluated(&doc, None, &EvalOptions::default()));
    let opts = EvalOptions {
        parallel: true,
        ..EvalOptions::default()
    };
    let unlike = (0..10)
        .filter(|_| stands(&on_pool(2, || evaluated(&doc, None, &opts))) != serial)
        .count();
    assert_eq!(
        unlike, 0,
        "of ten runs, so many record otherwise than the serial walk"
    );
}

/// The same under schedules drawn on one seat, half of which take the
/// later cut first (the seeds 3, 4, 6 and 7 at the head): no thread is
/// needed to see it.
#[test]
fn review_two_readers_of_one_assembly_record_alike_under_a_drawn_schedule() {
    let (doc, [first, second]) = two_readers_of_one_assembly();
    let serial = stands(&evaluated(&doc, None, &EvalOptions::default()));
    let unlike: Vec<u64> = (0..8)
        .filter(|&seed| {
            let opts = drawn(&EvalOptions::default(), seed, None);
            let ran = stands(&on_pool(1, || evaluated(&doc, None, &opts)));
            ran[&first] != serial[&first] || ran[&second] != serial[&second]
        })
        .collect();
    assert!(
        unlike.is_empty(),
        "the cuts record otherwise under the seeds {unlike:?}"
    );
}

/// Where two strings first part, with a little of each around it.
fn parting(a: &str, b: &str) -> String {
    let at = a
        .bytes()
        .zip(b.bytes())
        .position(|(x, y)| x != y)
        .unwrap_or(a.len().min(b.len()));
    let from = at.saturating_sub(160);
    let cut = |s: &str| {
        s.get(from..(at + 160).min(s.len()))
            .map(str::to_owned)
            .unwrap_or_default()
    };
    format!(
        "at {at} of {} / {}:\n  serial: {}\n  drawn:  {}",
        a.len(),
        b.len(),
        cut(a),
        cut(b)
    )
}

fn probe(name: &str, doc: &ProfileDoc) {
    let serial = stands(&evaluated(doc, None, &EvalOptions::default()));
    let failed: Vec<_> = serial
        .iter()
        .filter(|(_, s)| !s.starts_with("Ok("))
        .map(|(id, s)| (id, s.chars().take(200).collect::<String>()))
        .collect();
    println!("== {name}: {} nodes, not ok: {failed:?}", serial.len());
    let mut shown = BTreeSet::new();
    for seed in 0..12u64 {
        let opts = drawn(&EvalOptions::default(), seed, None);
        let ran = stands(&on_pool(1, || evaluated(doc, None, &opts)));
        let unlike: Vec<_> = serial
            .iter()
            .filter(|(id, s)| ran[id] != **s)
            .map(|(id, s)| (*id, s.len() as i64, ran[id].len() as i64))
            .collect();
        println!("  seed {seed}: {unlike:?}");
        for (id, ..) in unlike {
            if shown.insert(id) {
                println!("{}", parting(&serial[&id], &ran[&id]));
            }
        }
    }
}

#[test]
#[ignore = "prints"]
fn review_probe_other_things_kept_with_a_value() {
    let start = || {
        let doc = ProfileDoc::empty_derived("review-10701-b-probe", Tol::witness());
        let (doc, base) = block(doc, (0.0, 4.0), (0.0, 4.0), 1.0);
        let (doc, base) = fixture::insert(doc, fixture::stood(base));
        let (doc, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
        let (doc, post) = fixture::slid(doc, base, post, [1.0, 1.0, 1.0]);
        let (doc, both) = fixture::insert(
            doc,
            Node::Assemble {
                members: Bodies::spelled(vec![base.into(), post.into()]),
            },
        );
        (doc, base, both)
    };
    let tool = |doc: ProfileDoc, base: RecipeNodeId, at: [f64; 3]| {
        let (doc, tool) = block(doc, (0.0, 0.5), (0.0, 0.5), 3.0);
        fixture::slid(doc, base, tool, at)
    };
    // Two readers of a cut's door.
    for which in ["cut", "meet", "union"] {
        let (doc, base, both) = start();
        let (doc, door) = if which == "cut" {
            let (doc, t) = tool(doc, base, [3.0, 3.0, -1.0]);
            fixture::insert(
                doc,
                Node::Subtract {
                    from: both.into(),
                    tool: t.into(),
                },
            )
        } else {
            let (doc, big) = block(doc, (0.0, 3.5), (0.0, 3.5), 4.0);
            let (doc, big) = fixture::slid(doc, base, big, [0.25, 0.25, -1.0]);
            if which == "meet" {
                fixture::insert(
                    doc,
                    Node::Intersect {
                        members: Bodies::spelled(vec![both.into(), big.into()]),
                    },
                )
            } else {
                fixture::insert(
                    doc,
                    Node::Union {
                        members: Bodies::spelled(vec![both.into(), big.into()]),
                    },
                )
            }
        };
        let (doc, t1) = tool(doc, base, [0.25, 3.0, -1.0]);
        let (doc, t2) = tool(doc, base, [3.0, 0.25, -1.0]);
        let (doc, _) = fixture::insert(
            doc,
            Node::Subtract {
                from: door.into(),
                tool: t1.into(),
            },
        );
        let (doc, _) = fixture::insert(
            doc,
            Node::Subtract {
                from: door.into(),
                tool: t2.into(),
            },
        );
        probe(&format!("two cuts of a {which} of an assembly"), &doc);
    }
    // Two readers of a plain value: no door.
    let doc = ProfileDoc::empty_derived("review-10701-b-probe", Tol::witness());
    let (doc, base) = block(doc, (0.0, 4.0), (0.0, 4.0), 1.0);
    let (doc, base) = fixture::insert(doc, fixture::stood(base));
    let (doc, t0) = tool(doc, base, [1.0, 1.0, -1.0]);
    let (doc, plain) = fixture::insert(
        doc,
        Node::Subtract {
            from: base.into(),
            tool: t0.into(),
        },
    );
    let (doc, t1) = tool(doc, base, [0.25, 3.0, -1.0]);
    let (doc, t2) = tool(doc, base, [3.0, 0.25, -1.0]);
    let (doc, _) = fixture::insert(
        doc,
        Node::Subtract {
            from: plain.into(),
            tool: t1.into(),
        },
    );
    let (doc, _) = fixture::insert(
        doc,
        Node::Subtract {
            from: plain.into(),
            tool: t2.into(),
        },
    );
    let (doc, _) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![plain.into(), t1.into()]),
        },
    );
    probe("three readers of a plain cut", &doc);
}
