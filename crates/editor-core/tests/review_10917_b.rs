//! Review 10917 B: measurements of a document's kept results
//! (`KeptResults`) on real cuts, and one row. The measurements print and
//! assert only that a run ends; run them with `--ignored --nocapture`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::{Duration, Instant};

use crate::blocks::{block, block_on};
use crate::fixture::{self, insert, on_pool};
use editor_core::{
    Bodies, BodyRead, CancelToken, DocEdit, EvalOptions, Evaluation, KeptResults, Node, Operand,
    ProfileDoc, RecipeNodeId, RunOf, RunWatch, SlotId, TargetAxis, Underway, evaluate,
    evaluate_kept,
};
use geom_core::Tol;

type Ran = Result<Evaluation<f64>, Underway<f64>>;

/// `cuts` plates, each cut by a row of `holes` blocks; the plates and the
/// cuts.
fn plates(cuts: usize, holes: i64) -> (ProfileDoc, Vec<RecipeNodeId>, Vec<RecipeNodeId>) {
    let mut doc = ProfileDoc::empty_derived("review-10917-b", Tol::witness());
    let (mut stocks, mut made) = (Vec::new(), Vec::new());
    for cut in 0..cuts {
        let long = 0.5 * (holes as f64) + 0.5;
        let (next, plate) = block(doc, (0.0, long), (0.0, 1.0), 0.2);
        let (next, hole) = block_on(next, plate, (0.25, 0.5), (0.25, 0.75), -1.0, 3.0);
        let name = format!("k{cut}");
        let (next, _, row) = fixture::row(next, hole, (&name, holes), TargetAxis::X, 0.5);
        let (next, cut) = insert(
            next,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(plate)),
                tool: Bodies::Family(BodyRead::plain(Operand::Node(row))),
            },
        );
        doc = next;
        stocks.push(plate);
        made.push(cut);
    }
    (doc, stocks, made)
}

fn deep(doc: &ProfileDoc, node: RecipeNodeId, depth: f64) -> ProfileDoc {
    let edit = DocEdit::SetParam {
        node,
        slot: SlotId::Distance,
        value: fixture::len(depth).into(),
        fresh: Vec::new(),
    };
    doc.apply(&edit, Tol::witness()).expect("a depth").doc
}

fn kept_run(doc: &ProfileDoc, kept: &KeptResults<f64>, of: RunOf, cancel: &CancelToken) -> Ran {
    let opts = EvalOptions {
        parallel: true,
        ..EvalOptions::default()
    };
    evaluate_kept(
        doc,
        (kept, of),
        cancel,
        &opts,
        &RunWatch::new(),
        Tol::witness(),
    )
}

/// The process's resident bytes.
fn resident() -> usize {
    let statm = std::fs::read_to_string("/proc/self/statm").unwrap();
    let pages: usize = statm.split_whitespace().nth(1).unwrap().parse().unwrap();
    pages * 4096
}

/// **Three cuts settle on a pool of one, two, three and four threads**,
/// alone, and when the run is given up for an edit of every plate a moment
/// after it began (the brief's claim 9). Prints how long each takes.
#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
fn three_cuts_settle_whatever_the_threads() {
    let holes = std::env::var("REVIEW_HOLES").map_or(9, |n| n.parse().unwrap());
    let (doc, stocks, cuts) = plates(3, holes);
    let serial = Instant::now();
    let alone: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("it finishes");
    assert!(cuts.iter().all(|&cut| alone.stand(cut).is_ok()));
    println!(
        "{holes} holes, evaluate, one thread: {:?}",
        serial.elapsed()
    );
    for threads in [1, 2, 3, 4] {
        let kept = KeptResults::default();
        let started = Instant::now();
        let ran = on_pool(threads, || {
            kept_run(&doc, &kept, RunOf::Committed, &CancelToken::new())
        });
        assert!(ran.is_ok());
        let cold = started.elapsed();
        let started = Instant::now();
        let ran = on_pool(threads, || {
            kept_run(&doc, &kept, RunOf::Committed, &CancelToken::new())
        });
        assert_eq!(ran.expect("it finishes").recomputed, 0);
        let warm = started.elapsed();
        // An edit of every plate while the first run is in its cuts.
        let kept = KeptResults::default();
        let edited = (stocks.iter()).fold(doc.clone(), |doc, &plate| deep(&doc, plate, 0.25));
        let started = Instant::now();
        let cancel = CancelToken::new();
        let (first, next) = std::thread::scope(|scope| {
            let first = scope
                .spawn(|| on_pool(threads, || kept_run(&doc, &kept, RunOf::Committed, &cancel)));
            std::thread::sleep(Duration::from_millis(200));
            cancel.cancel();
            let next = on_pool(threads, || {
                kept_run(&edited, &kept, RunOf::Committed, &CancelToken::new())
            });
            (first.join().unwrap(), next)
        });
        assert!(next.is_ok());
        println!(
            "{threads} threads: cold {cold:?}, warm {warm:?}, given up and edited {:?} (the first {})",
            started.elapsed(),
            if first.is_ok() { "finished" } else { "stopped" },
        );
    }
}

/// **What a store says it holds, beside what the process holds**: states of
/// one cut, each a depth of its plate, as a drag's previews.
#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
fn what_a_store_says_it_holds_beside_the_process() {
    let holes = std::env::var("REVIEW_HOLES").map_or(16, |n| n.parse().unwrap());
    let states = std::env::var("REVIEW_STATES").map_or(12, |n| n.parse().unwrap());
    let (doc, stocks, _) = plates(1, holes);
    let kept = KeptResults::default();
    let before = resident();
    let mut shown = Vec::new();
    for state in 0..states {
        let doc = deep(&doc, stocks[0], 0.2 + 0.01 * f64::from(state));
        let started = Instant::now();
        let ran = on_pool(4, || {
            kept_run(&doc, &kept, RunOf::Preview, &CancelToken::new())
        });
        let took = started.elapsed();
        // What a window holds of the newest state: its evaluation.
        shown = vec![ran.expect("it finishes")];
        println!(
            "state {state}: {took:?}, the store says {kept:?}, the process grew {} MB",
            (resident().saturating_sub(before)) >> 20
        );
    }
    drop(shown);
}

/// **A run in which nothing changed**, over a memo and over the kept
/// results, at 10, 400 and 3,000 nodes.
#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
fn a_run_in_which_nothing_changed() {
    for blocks in [5_usize, 200, 1500] {
        let mut doc = ProfileDoc::empty_derived("review-10917-b-idle", Tol::witness());
        for at in 0..blocks {
            let x = 2.0 * (at as f64);
            doc = block(doc, (x, x + 1.0), (0.0, 1.0), 0.5).0;
        }
        let opts = EvalOptions::default();
        let none = CancelToken::new();
        let first: Evaluation<f64> =
            evaluate(&doc, None, &none, &opts, Tol::witness()).expect("it finishes");
        let rounds = 10;
        let started = Instant::now();
        for _ in 0..rounds {
            let ran = evaluate(&doc, Some(&first), &none, &opts, Tol::witness());
            assert_eq!(ran.expect("it finishes").recomputed, 0);
        }
        let memo = started.elapsed() / rounds;
        let kept = KeptResults::default();
        on_pool(4, || kept_run(&doc, &kept, RunOf::Committed, &none)).expect("it finishes");
        // Eight states beside it, as a drag leaves.
        for state in 0..8 {
            let doc = deep(&doc, doc.ids()[1], 0.6 + 0.01 * f64::from(state));
            on_pool(4, || kept_run(&doc, &kept, RunOf::Preview, &none)).expect("it finishes");
        }
        let started = Instant::now();
        on_pool(4, || {
            for _ in 0..rounds {
                let ran = kept_run(&doc, &kept, RunOf::Preview, &none);
                assert_eq!(ran.expect("it finishes").recomputed, 0);
            }
        });
        let over = started.elapsed() / rounds;
        // As the window runs one: on a thread of its own, outside any pool.
        let started = Instant::now();
        for _ in 0..rounds {
            let ran = std::thread::scope(|scope| {
                scope
                    .spawn(|| kept_run(&doc, &kept, RunOf::Preview, &none))
                    .join()
                    .unwrap()
            });
            assert_eq!(ran.expect("it finishes").recomputed, 0);
        }
        let threaded = started.elapsed() / rounds;
        println!(
            "{} nodes: over a memo {memo:?}, over kept results {over:?}, on a thread of its own {threaded:?}",
            doc.ids().len()
        );
    }
}

/// Writes the plates as a file for the window's driver: `REVIEW_SCENE` is
/// the path, `REVIEW_CUTS` and `REVIEW_HOLES` its size.
#[test]
#[ignore = "writes a scene for the driver"]
fn write_the_plates_for_the_driver() {
    let Ok(path) = std::env::var("REVIEW_SCENE") else {
        return;
    };
    let cuts = std::env::var("REVIEW_CUTS").map_or(3, |n| n.parse().unwrap());
    let holes = std::env::var("REVIEW_HOLES").map_or(25, |n| n.parse().unwrap());
    let (doc, ..) = plates(cuts, holes);
    let text = editor_core::persist::save(&doc, Tol::witness()).expect("it saves");
    std::fs::write(path, text).unwrap();
}

/// The threads of this process.
fn threads() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|line| line.starts_with("Threads:"));
    line.unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}

/// **How many threads the runs of quick edits hold at once** (the brief's
/// claim 3): `REVIEW_CUTS` cuts that all read an edit, each edit giving up
/// the run before it and beginning its own a moment later, as a window's
/// seam does. Prints the most threads seen and how long the last run took,
/// beside that run alone.
#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
fn how_many_threads_quick_edits_hold() {
    let cuts = std::env::var("REVIEW_CUTS").map_or(8, |n| n.parse().unwrap());
    let holes = std::env::var("REVIEW_HOLES").map_or(6, |n| n.parse().unwrap());
    let edits = 10_u8;
    let (doc, stocks, _) = plates(cuts, holes);
    let state = |edit: u8| {
        let depth = 0.2 + 0.01 * f64::from(edit);
        (stocks.iter()).fold(doc.clone(), |doc, &plate| deep(&doc, plate, depth))
    };
    let alone = {
        let (kept, last) = (KeptResults::default(), state(edits));
        let started = Instant::now();
        on_pool(4, || {
            kept_run(&last, &kept, RunOf::Preview, &CancelToken::new())
        })
        .unwrap();
        started.elapsed()
    };
    let kept = KeptResults::default();
    let idle = threads();
    let most = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::atomic::AtomicBool::new(false);
    let started = Instant::now();
    let took = std::thread::scope(|scope| {
        scope.spawn(|| {
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                most.fetch_max(threads(), std::sync::atomic::Ordering::Relaxed);
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let mut before: Option<CancelToken> = None;
        let mut last = None;
        for edit in 0..=edits {
            if let Some(cancel) = before.take() {
                cancel.cancel();
            }
            let cancel = CancelToken::new();
            before = Some(cancel.clone());
            let (doc, kept) = (state(edit), &kept);
            let run = scope.spawn(move || {
                let began = Instant::now();
                // As a window's seam runs one: on a thread of its own, in no pool.
                let ran = kept_run(&doc, kept, RunOf::Preview, &cancel);
                (ran.is_ok(), began.elapsed())
            });
            last = Some(run);
            std::thread::sleep(Duration::from_millis(150));
        }
        let (whole, took) = last.unwrap().join().unwrap();
        assert!(whole, "the last run was not given up");
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        took
    });
    println!(
        "{cuts} cuts of {holes} holes, {edits} edits 150 ms apart: {} threads at the most over {idle} idle; \
         the last run took {took:?} ({:?} from the first edit), and alone {alone:?}",
        most.load(std::sync::atomic::Ordering::Relaxed),
        started.elapsed(),
    );
}
