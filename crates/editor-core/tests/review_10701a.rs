//! Review of PR 10701, A: scenarios against the schedule.
//!
//! Each row says at its head whether it is red at `ecd9258de`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::corpus;
use crate::fixture::{self, on_pool};
use editor_core::{
    Bodies, CancelToken, EvalCounters, EvalOptions, Evaluation, Node, ProfileDoc, RecipeNodeId,
    Rehearsal, Underway, evaluate_seen,
};
use geom_core::Tol;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier, Mutex};
use std::time::Duration;

type Ran = Result<Evaluation<f64>, Underway<f64>>;

fn eval(doc: &ProfileDoc, opts: &EvalOptions) -> Ran {
    editor_core::evaluate(doc, None, &CancelToken::new(), opts, Tol::witness())
}
fn parallel() -> EvalOptions {
    EvalOptions {
        parallel: true,
        ..EvalOptions::default()
    }
}
fn drawn(seed: u64) -> EvalOptions {
    EvalOptions {
        rehearsal: Some(Rehearsal {
            draw: Some(seed),
            before: None,
        }),
        ..parallel()
    }
}
fn before(f: impl Fn(RecipeNodeId) + Send + Sync + 'static) -> EvalOptions {
    EvalOptions {
        rehearsal: Some(Rehearsal {
            draw: None,
            before: Some(Arc::new(f)),
        }),
        ..parallel()
    }
}

/// Everything a run says of each node, its records among them.
fn said(ran: &Ran) -> Vec<String> {
    match ran {
        Ok(ev) => ev
            .stands()
            .map(|(id, s)| {
                format!("{id:?} {s:?} {:?}", ev.node_error(id)).replace("run: true", "run: false")
            })
            .chain([
                format!("{} {} {}", ev.recomputed, ev.reused, ev.part_evaluations),
                format!("{:?}", ev.appearance),
            ])
            .collect(),
        Err(run) => run
            .stands()
            .map(|(id, s)| format!("{id:?} {s:?}"))
            .chain([format!("{:?}", run.halted())])
            .collect(),
    }
}
fn same(a: &[String], b: &[String], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (a, b) in a.iter().zip(b) {
        if a != b {
            let at = a
                .bytes()
                .zip(b.bytes())
                .position(|(x, y)| x != y)
                .unwrap_or(0);
            let cut = |s: &str| {
                s.get(at.saturating_sub(200)..(at + 200).min(s.len()))
                    .map(str::to_owned)
            };
            panic!("{what}: {:?}\n--- {:?}", cut(a), cut(b));
        }
    }
}

/// `n` blocks that read nothing of one another.
fn wide(n: u32) -> ProfileDoc {
    (0..n).fold(
        ProfileDoc::empty_derived("rev-wide", Tol::witness()),
        |doc, k| {
            let at = 2.0 * f64::from(k);
            block(doc, (at, at + 1.0), (0.0, 1.0), 0.5).0
        },
    )
}

/// Green. The whole corpus under many schedules, on pools whose threads
/// have run the documents before it (so with whatever those left).
#[test]
fn the_corpus_says_the_serial_walk_on_used_threads() {
    let rounds = 2;
    for d in corpus::documents() {
        let opts = [EvalOptions::default(), parallel(), drawn(7)];
        let serial = said(&eval(&d.doc, &opts[0]));
        for threads in [4] {
            on_pool(threads, || {
                for round in 0..rounds {
                    for (k, o) in opts.iter().enumerate().skip(1) {
                        same(
                            &said(&eval(&d.doc, o)),
                            &serial,
                            &format!("{} {threads} {round} {k}", d.name),
                        );
                    }
                }
            });
        }
    }
}

/// Green. The counts of a run are the serial walk's.
#[test]
fn the_counters_are_the_serial_walks() {
    for d in corpus::documents() {
        let counted = |o: &EvalOptions| {
            let from = (
                EvalCounters::on_this_thread(),
                topo::finishes_on_this_thread(),
                editor_core::gathers_on_this_thread(),
            );
            let _ = eval(&d.doc, o);
            (
                EvalCounters::on_this_thread().since(from.0),
                topo::finishes_on_this_thread() - from.1,
                editor_core::gathers_on_this_thread() - from.2,
            )
        };
        let serial = on_pool(1, || counted(&EvalOptions::default()));
        for seed in 0..3 {
            let ran = on_pool(4, || counted(&drawn(seed)));
            assert_eq!(ran.0, serial.0, "{}", d.name);
            if (ran.1, ran.2) != (serial.1, serial.2) {
                println!(
                    "LOST {}: finishes {} of {}, gathers {} of {}",
                    d.name, ran.1, serial.1, ran.2, serial.2
                );
            }
        }
    }
}

/// RED at `ecd9258de`: hangs. A run in the process's shared pool whose `seen` maps in parallel: a
/// hired seat is in no pool, so its map goes to the shared pool, whose
/// workers are the callers and wait for the seat. Ends, or says it hung.
#[test]
fn a_seen_that_maps_while_the_callers_fill_the_shared_pool() {
    use rayon::prelude::*;
    let (say, said) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let doc = wide(12);
        let n = rayon::current_num_threads();
        let all = Barrier::new(n);
        let opts = before(|_| std::thread::sleep(Duration::from_millis(3)));
        let seen = |_: &Underway<f64>| {
            let s: usize = (0..64usize).into_par_iter().map(|x| x * 2).sum();
            assert_eq!(s, 4032);
        };
        (0..n).into_par_iter().with_max_len(1).for_each(|_| {
            all.wait();
            evaluate_seen(
                &doc,
                None,
                &CancelToken::new(),
                &opts,
                &seen,
                Tol::witness(),
            )
            .unwrap();
        });
        say.send(()).unwrap();
    });
    said.recv_timeout(Duration::from_secs(30))
        .expect("HUNG: the runs end");
}

/// RED at `ecd9258de`. The panic a run hands on where two nodes panic: the serial walk's is
/// always the earlier node's.
#[test]
fn of_two_panics_the_run_hands_on_the_serial_walks() {
    let doc = wide(2);
    let extrudes: Vec<_> = doc
        .ids()
        .into_iter()
        .filter(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
        .collect();
    let (first, second) = (extrudes[0], extrudes[1]);
    let run = |par: bool| {
        let met = Barrier::new(2);
        let o = EvalOptions {
            parallel: par,
            ..before(move |id| {
                if id == first || id == second {
                    if par {
                        met.wait();
                    }
                    if id == first && par {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    std::panic::panic_any(id);
                }
            })
        };
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            on_pool(2, || eval(&doc, &o))
        }));
        *caught.err().unwrap().downcast::<RecipeNodeId>().unwrap()
    };
    assert_eq!(run(false), first);
    assert_eq!(run(true), first, "the later node's panic was handed on");
}

fn threads() -> usize {
    std::fs::read_dir("/proc/self/task").unwrap().count()
}

/// Counts, printed: run alone.
#[test]
#[ignore = "prints counts of the whole process; run alone"]
fn threads_are_counted() {
    for (n, callers) in [
        (2usize, 1usize),
        (4, 1),
        (8, 1),
        (32, 1),
        (32, 4),
        (3, 1),
        (5, 1),
        (7, 1),
        (4, 1),
    ] {
        let doc = wide(60);
        let base = threads();
        let most = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..callers {
                s.spawn(|| {
                    on_pool(n, || {
                        let most = &most;
                        let seen = |_: &Underway<f64>| {
                            most.fetch_max(threads(), Ordering::Relaxed);
                        };
                        evaluate_seen(
                            &doc,
                            None,
                            &CancelToken::new(),
                            &before(|_| std::thread::sleep(Duration::from_millis(1))),
                            &seen,
                            Tol::witness(),
                        )
                        .unwrap();
                    })
                });
            }
        });
        std::thread::sleep(Duration::from_millis(200));
        println!(
            "N n={n} callers={callers}: base {base}, most {} (callers' own {}), left {}",
            most.load(Ordering::Relaxed),
            callers * (n + 1),
            threads()
        );
    }
}

/// How many threads a run starts afresh once other widths are kept: the
/// distinct threads that ten runs' nodes ran on, printed. Run alone.
#[test]
#[ignore = "prints counts of the whole process; run alone"]
fn a_width_that_is_not_kept_is_started_anew_each_run() {
    let started = |n: usize, runs: usize| {
        let ids = Arc::new(Mutex::new(std::collections::BTreeSet::new()));
        let log = Arc::clone(&ids);
        let o = before(move |_| {
            log.lock()
                .unwrap()
                .insert(format!("{:?}", std::thread::current().id()));
            std::thread::sleep(Duration::from_millis(1));
        });
        let doc = wide(30);
        on_pool(n, || {
            for _ in 0..runs {
                eval(&doc, &o).unwrap();
            }
        });
        ids.lock().unwrap().len()
    };
    let most = 3 * std::thread::available_parallelism().unwrap().get();
    println!(
        "K fresh: n=4 over ten runs ran on {} threads",
        started(4, 10)
    );
    println!("K then n={most}: {}", started(most, 10));
    println!("K then n=5: {}", started(5, 10));
    println!("K then n=7: {}", started(7, 10));
    println!("K then n=4 again: {}", started(4, 10));
}

/// Green or a crash: a deep document on a hired seat's stack.
#[test]
fn a_deep_document_runs_on_a_hired_seat() {
    let tol = Tol::witness();
    let depth: u32 = std::env::var("DEPTH")
        .ok()
        .and_then(|d| d.parse().ok())
        .unwrap_or(12);
    let mut doc = ProfileDoc::empty_derived("rev-deep", tol);
    let mut ends = Vec::new();
    for lane in 0..3u32 {
        let y = 3.0 * f64::from(lane);
        let (d, stock) = block(doc, (0.0, 2.0 * f64::from(depth)), (y, y + 1.0), 1.0);
        let mut on = stock;
        doc = d;
        for k in 0..depth {
            let at = 2.0 * f64::from(k) + 0.3;
            let (d, tool) = block(doc, (at, at + 0.6), (y + 0.2, y + 0.7), 1.0);
            let (d, tool) = fixture::slid(d, stock, tool, [0.0, 0.0, 0.55]);
            let (d, cut) = fixture::insert(
                d,
                Node::Subtract {
                    from: on.into(),
                    tool: tool.into(),
                },
            );
            (doc, on) = (d, cut);
        }
        ends.push(on);
    }
    let serial = eval(&doc, &EvalOptions::default());
    let ran = on_pool(4, || eval(&doc, &parallel()));
    for &end in &ends {
        assert!(ran.as_ref().unwrap().usable(end).is_ok());
    }
    same(&said(&ran), &said(&serial), "deep");
}

/// What a caller took mid-run is what the finished run says of it, and
/// each node settles once, after all it reads.
#[test]
fn what_is_seen_is_what_is_said() {
    for d in corpus::documents() {
        let took: Mutex<Vec<Underway<f64>>> = Mutex::new(Vec::new());
        let opts = parallel();
        let ran = on_pool(4, || {
            evaluate_seen(
                &d.doc,
                None,
                &CancelToken::new(),
                &opts,
                &|run: &Underway<f64>| took.lock().unwrap().push(run.clone()),
                Tol::witness(),
            )
        })
        .unwrap();
        let mut last = 0;
        for run in took.into_inner().unwrap() {
            let settled: Vec<_> = run.stands().map(|(id, _)| id).collect();
            assert!(settled.len() == last || settled.len() == last + 1);
            last = settled.len();
            for &id in &settled {
                for up in d.doc.upstream(id) {
                    assert!(run.owed(up).is_none(), "{}", d.name);
                }
                assert_eq!(
                    format!("{:?}", run.stand(id).ok()).replace("run: true", "run: false"),
                    format!("{:?}", ran.stand(id).ok()).replace("run: true", "run: false")
                );
            }
        }
        assert_eq!(last, ran.stands().count());
    }
}

/// Green; red with [`Spawner`] taken out of the crew, which no row of the
/// PR notices. A run asked for inside a check records checks, whichever
/// seat a node ran on.
#[test]
fn a_run_inside_a_check_records_checks_on_every_seat() {
    let (doc, _) = fixture::two_blocks_and_their_union("rev-role");
    let roles = |o: &EvalOptions| -> Vec<_> {
        let ran = on_pool(4, || geom_core::k_stats::checking(|| eval(&doc, o)));
        let ev = ran.unwrap();
        ev.stands()
            .filter_map(|(id, s)| {
                Some((
                    id,
                    s.ok()?
                        .value()?
                        .verdicts
                        .iter()
                        .map(|v| v.role)
                        .collect::<Vec<_>>(),
                ))
            })
            .collect()
    };
    let serial = roles(&EvalOptions::default());
    assert!(serial.iter().any(|(_, r)| !r.is_empty()));
    for _ in 0..10 {
        // Both seats run something, so a hired one runs a node that decides.
        assert_eq!(
            roles(&before(|_| std::thread::sleep(Duration::from_millis(2)))),
            serial
        );
    }
}

/// Green; red where a step canceled inside itself stays `Running`.
#[test]
fn a_family_stopped_inside_its_step_is_stopped() {
    let doc = ProfileDoc::empty_derived("rev-family", Tol::witness());
    let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, _, family) = fixture::row(doc, body, ("k", 5), editor_core::TargetAxis::X, 2.0);
    let cancel = CancelToken::new();
    let stop = cancel.clone();
    let o = before(move |id| {
        if id == family {
            stop.cancel();
        }
    });
    let run = on_pool(3, || {
        editor_core::evaluate::<f64>(&doc, None, &cancel, &o, Tol::witness())
    })
    .expect_err("stopped");
    assert_eq!(run.owed(family), Some(editor_core::Owed::Stopped));
}

/// Green; red where an instance whose part is being built is not said to run.
#[test]
fn an_instance_runs_while_its_part_is_built() {
    let tol = Tol::witness();
    let part = ProfileDoc::empty_derived("rev-part", tol);
    let (part, made) = block(part, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (part, _) = fixture::insert(part, fixture::stood(made));
    let mut store = fixture::resolver::PartStore::default();
    let part = store.insert(part, tol);
    let (doc, instance) = fixture::insert(
        ProfileDoc::empty_derived("rev-asm", tol),
        fixture::mated_instance(part),
    );
    let opts = fixture::resolver::with_resolver(store);
    let said = Mutex::new(Vec::new());
    evaluate_seen::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &opts,
        &|run| {
            said.lock()
                .unwrap()
                .push((run.owed(instance), run.part_evaluations()))
        },
        tol,
    )
    .unwrap();
    assert_eq!(
        said.into_inner().unwrap().first(),
        Some(&(Some(editor_core::Owed::Running), 0))
    );
}

/// RED at `ecd9258de`. Four takers of one `⊔`: the first to ask the
/// gather's census logs what it asks of its own, and which taker is first
/// is the schedule's. The PR's drawn documents hold no such gather.
#[test]
fn four_takers_of_one_gather_hold_the_serial_walks_records() {
    let (doc, _, takers) = crate::a_gather_records_its_gate_once_at_every_taker::gathered(0.01, 4);
    let logs = |o: &EvalOptions, n| {
        let ran = on_pool(n, || eval(&doc, o)).unwrap();
        takers
            .iter()
            .map(|&t| ran.stand(t).unwrap().verdicts().len())
            .collect::<Vec<_>>()
    };
    let serial = logs(&EvalOptions::default(), 1);
    let mut met: Vec<_> = (0..8)
        .map(|seed| logs(&drawn(seed), 1))
        .chain((0..12).map(|_| logs(&parallel(), 4)))
        .collect();
    met.sort();
    met.dedup();
    assert_eq!(met, [serial.clone()], "serial {serial:?}");
}

/// A body that keeps pieces, and four readers of it, by how it is made.
fn read_by_four(what: &str) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty_derived("rev-doors", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, b) = block(doc, (3.0, 4.0), (0.0, 1.0), 1.0);
    let (doc, b) = fixture::slid(doc, a, b, [0.0, 0.0, 0.0]);
    let (doc, tool) = block(doc, (0.21, 3.73), (0.27, 0.71), 3.0);
    let (doc, tool) = fixture::slid(doc, a, tool, [0.0, 0.0, -1.0]);
    let all = |of: &[RecipeNodeId]| Bodies::spelled(of.iter().map(|&n| n.into()).collect());
    let (mut doc, door) = fixture::insert(
        doc,
        Node::Assemble {
            members: all(&[a, b]),
        },
    );
    let mut ats = vec![door; 4];
    match what {
        "gather" => {}
        "cut" | "meet" => {
            let node = if what == "cut" {
                Node::Subtract {
                    from: door.into(),
                    tool: tool.into(),
                }
            } else {
                Node::Intersect {
                    members: all(&[door, tool]),
                }
            };
            let (d, made) = fixture::insert(doc, node);
            doc = d;
            ats = vec![made; 4];
        }
        "copies" => {
            for at in &mut ats {
                (doc, *at) = fixture::slid(doc, a, door, [0.0, 0.0, 0.0]);
            }
        }
        _ => unreachable!(),
    }
    let mut readers = Vec::new();
    for at in ats {
        let (d, reader) = fixture::insert(
            doc,
            Node::Union {
                members: all(&[at]),
            },
        );
        doc = d;
        readers.push(reader);
    }
    (doc, readers)
}

/// Prints, for each way to keep pieces and at `f64` and `Interval`, which
/// of the things a run says of a node differ from the serial walk's.
#[test]
fn what_a_first_reader_is_left_with() {
    macro_rules! ran { ($t:ty, $what:expr) => {{
        let what: &str = $what;
        let tol = Tol::witness();
        let (doc, readers) = read_by_four(what);
        let of = |o: &EvalOptions, n| {
            on_pool(n, || {
                editor_core::evaluate::<$t>(&doc, None, &CancelToken::new(), o, tol)
            })
            .unwrap()
        };
        let clean = |s: String| s.replace("run: true", "run: false");
        let says = |ev: &Evaluation<$t>| {
            ev.stands()
                .map(|(id, s)| {
                    let v = s.unwrap().value().unwrap();
                    (
                        id,
                        [
                            ("verdicts", format!("{:?}", v.verdicts)),
                            ("escalations", format!("{:?}", v.escalations)),
                            ("marks", format!("{:?}", v.marks)),
                            ("coincidences", format!("{:?}", v.coincidences)),
                            ("keys", format!("{:?} {:?}", v.content_key, v.naming_key)),
                            ("payload", clean(format!("{:?}", v.payload))),
                            ("carry", clean(format!("{:?}", v.carry))),
                            ("sym", format!("{:?}", v.sym)),
                            ("witness", format!("{:?}", v.witness)),
                        ],
                    )
                })
                .collect::<Vec<_>>()
        };
        let count = |ev: &Evaluation<$t>| {
            readers
                .iter()
                .map(|&r| ev.value(r).unwrap().verdicts.len())
                .collect::<Vec<_>>()
        };
        let first = of(&EvalOptions::default(), 1);
        let serial = says(&first);
        let mut counts = std::collections::BTreeMap::new();
        let mut differ = std::collections::BTreeSet::new();
        // The leaked decisions, by role and question; whether the ε audit's
        // summary and a name's diagnosis would tell the two runs apart.
        let mut leaked = std::collections::BTreeMap::new();
        let (mut audit, mut branch) = (0, 0);
        let tally = |ev: &Evaluation<$t>| {
            let mut all = std::collections::BTreeMap::new();
            for &r in &readers {
                for v in ev.value(r).unwrap().verdicts.iter() {
                    *all.entry(format!("{:?} {:?}", v.role, v.predicate)).or_insert(0i64) += 1;
                }
            }
            all
        };

        for k in 0..20 {
            let ev = if k < 10 {
                of(&drawn(k), 1)
            } else {
                of(&parallel(), 4)
            };
            *counts.entry(count(&ev)).or_insert(0) += 1;
            let (was, now) = (tally(&first), tally(&ev));
            for (q, n) in &now {
                let more = n - was.get(q).copied().unwrap_or(0);
                if more != 0 {
                    leaked.insert(q.clone(), more);
                }
            }
            use editor_core::resolve as r;
            audit += usize::from(!r::diff_summaries(&r::verdict_summary(&first), &r::verdict_summary(&ev)).is_empty());
            branch += usize::from(!readers.iter().all(|&at| r::compare_at(&first, &ev, at).records.unwrap().branch == r::FirstTurn::Agree));

            for ((id, was), (_, now)) in serial.iter().zip(&says(&ev)) {
                for (was, now) in was.iter().zip(now) {
                    if was != now {
                        differ.insert((was.0, readers.contains(id)));
                    }
                }
            }
        }
        println!(
            "DOOR {what} {}: serial {:?}, met {counts:?}, differ (field, at a reader) {differ:?}",
            std::any::type_name::<$t>(),
            count(&first)
        );
        println!("   leaked {leaked:?}; of 20 runs the audit summary differs in {audit}, a branch in {branch}");
    }}; }
    for what in ["gather", "cut", "meet", "copies"] {
        ran!(f64, what);
        ran!(geom_core::Interval, what);
    }
}

/// Prints. One reader reads the gather and nothing else, the other the
/// gather and the end of a chain that is deeper: by levels the first is
/// always first.
#[test]
fn a_reader_a_level_deeper_can_be_first() {
    let tol = Tol::witness();
    let (doc, _) = read_by_four("gather");
    let ids = doc.ids();
    let door = ids
        .iter()
        .copied()
        .find(|&n| matches!(doc.node(n), Some(Node::Assemble { .. })))
        .unwrap();
    let a = ids
        .iter()
        .copied()
        .find(|&n| matches!(doc.node(n), Some(Node::Extrude { .. })))
        .unwrap();
    let (mut doc, far) = block(doc, (8.0, 9.0), (0.0, 1.0), 1.0);
    let mut end = far;
    for _ in 0..4 {
        (doc, end) = fixture::slid(doc, a, end, [0.0, 0.0, 0.0]);
    }
    let (doc, deep) = fixture::insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![door.into(), end.into()]),
        },
    );
    let mut met = std::collections::BTreeMap::new();
    for k in 0..60 {
        let o = if k == 0 {
            EvalOptions::default()
        } else {
            drawn(k)
        };
        let ev = on_pool(1, || {
            editor_core::evaluate::<f64>(&doc, None, &CancelToken::new(), &o, tol)
        })
        .unwrap();
        let n = ev.value(deep).unwrap().verdicts.len();
        if k == 0 {
            println!("DEEP serial {n}");
        }
        *met.entry(n).or_insert(0) += 1;
    }
    println!("DEEP met {met:?}");
}
