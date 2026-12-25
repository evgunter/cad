//! Review of PR 10917 (A): runs over a document's kept results, under real
//! threads, at every small thread count, and what the store keeps when runs
//! never finish.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::blocks::block;
use crate::fixture::{self, on_pool};
use editor_core::{
    Bodies, BodyRead, CancelToken, DocEdit, EvalOptions, Evaluation, KeptResults, Node, Operand,
    ProfileDoc, RecipeNodeId, RunOf, RunWatch, SlotId, Underway, evaluate_kept,
};
use geom_core::Tol;

fn plate(doc: ProfileDoc, holes: usize, z: f64) -> (ProfileDoc, RecipeNodeId) {
    let size = f64::from(u32::try_from(holes).unwrap()) + 0.25;
    let mut loops = vec![vec![(0.0, 0.0), (size, 0.0), (size, size), (0.0, size)]];
    for i in 0..holes {
        for j in 0..holes {
            let at = |k: usize| 0.375 + f64::from(u32::try_from(k).unwrap());
            let (x, y) = (at(i), at(j));
            loops.push(vec![(x, y), (x, y + 0.5), (x + 0.5, y + 0.5), (x + 0.5, y)]);
        }
    }
    let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(loops)));
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(z),
        },
    )
}

/// `cuts` cuts of a plate by one shifted beside it, `holes` a side in each;
/// the cuts, and the extrudes of the plates they are taken from.
fn cuts(cuts: usize, holes: usize) -> (ProfileDoc, Vec<RecipeNodeId>, Vec<RecipeNodeId>) {
    let seed = format!("review-10917-a-{cuts}-{holes}");
    let mut doc = ProfileDoc::empty_derived(&seed, Tol::witness());
    let (mut made, mut from) = (Vec::new(), Vec::new());
    for _ in 0..cuts {
        let (next, one) = plate(doc, holes, 0.5);
        let (next, two) = plate(next, holes, 0.5);
        let (next, two) = fixture::slid(next, one, two, [0.17, 0.13, 0.25]);
        let (next, cut) = fixture::insert(
            next,
            Node::Subtract {
                from: BodyRead::plain(Operand::Node(one)),
                tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(two))]),
            },
        );
        doc = next;
        made.push(cut);
        from.push(one);
    }
    (doc, made, from)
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

fn run(
    doc: &ProfileDoc,
    kept: &KeptResults<f64>,
    of: RunOf,
    cancel: &CancelToken,
    opts: &EvalOptions,
) -> Result<Evaluation<f64>, Underway<f64>> {
    evaluate_kept(
        doc,
        (kept, of),
        cancel,
        opts,
        &RunWatch::new(),
        Tol::witness(),
    )
}

fn parallel() -> EvalOptions {
    EvalOptions {
        parallel: true,
        ..EvalOptions::default()
    }
}

/// How long three cuts take at 1 to 4 threads, first and then with nothing
/// changed. `HOLES` a side.
#[test]
#[ignore = "a measurement"]
fn review_time_of_three_cuts() {
    let holes = std::env::var("HOLES").map_or(3, |h| h.parse().unwrap());
    let (doc, made, _) = cuts(3, holes);
    for threads in 1..=4 {
        let kept = KeptResults::default();
        for _ in 0..2 {
            let from = Instant::now();
            let ev = on_pool(threads, || {
                run(
                    &doc,
                    &kept,
                    RunOf::Committed,
                    &CancelToken::new(),
                    &parallel(),
                )
            })
            .unwrap();
            println!(
                "{threads} threads: {:?}, recomputed {}",
                from.elapsed(),
                ev.recomputed
            );
            assert!(made.iter().all(|&cut| ev.stand(cut).is_ok()));
        }
        println!("{kept:?}");
    }
}

/// **It always ends**: runs begun one after another on threads of their own,
/// each canceled a moment later but the last, at 1 to 3 threads each, with
/// edits upstream of each cut. `REVIEW_SECONDS` of it. The last lands each round.
#[test]
fn review_the_newest_run_always_lands() {
    let seconds = std::env::var("REVIEW_SECONDS").map_or(3, |s| s.parse().unwrap());
    let (doc, made, from) = cuts(3, 2);
    let began = Instant::now();
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    let mut draw = move |below: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % below
    };
    let (mut rounds, mut worst) = (0, Duration::ZERO);
    while began.elapsed() < Duration::from_secs(seconds) {
        let kept = KeptResults::default();
        let threads = 1 + rounds % 3;
        let mut at = doc.clone();
        let mut runs = Vec::new();
        let edits = 2 + draw(12);
        for edit in 0..edits {
            let depth = 0.5 + 0.03125 * f64::from(u32::try_from(draw(6)).unwrap());
            let which = usize::try_from(draw(3)).unwrap();
            at = deep(&at, from[which], depth);
            let (doc, kept, cancel) = (at.clone(), kept.clone(), CancelToken::new());
            let of = if draw(2) == 0 {
                RunOf::Committed
            } else {
                RunOf::Preview
            };
            let stop = cancel.clone();
            let (says, done) = std::sync::mpsc::channel();
            let going = std::thread::spawn(move || {
                let ran = on_pool(threads, || run(&doc, &kept, of, &stop, &parallel()));
                let _ = says.send(());
                ran
            });
            if edit + 1 < edits {
                std::thread::sleep(Duration::from_micros(draw(30_000)));
                cancel.cancel();
            }
            runs.push((going, done));
        }
        let from = Instant::now();
        for (nth, (_, done)) in runs.iter().enumerate().rev() {
            assert!(
                done.recv_timeout(Duration::from_secs(60)).is_ok(),
                "round {rounds}, {threads} threads: run {nth} of {edits} never ended; {kept:?}"
            );
        }
        worst = worst.max(from.elapsed());
        let (last, _) = runs.pop().unwrap();
        let last = last.join().unwrap().expect("the last was not canceled");
        assert!(made.iter().all(|&cut| last.stand(cut).is_ok()));
        for (run, _) in runs {
            let _ = run.join().unwrap();
        }
        rounds += 1;
    }
    println!("{rounds} rounds, the worst ended in {worst:?}");
}

/// What the store holds as committed edits come in runs that never finish:
/// here each goes over its member budget. `EDITS` of them, `HOLES` a side.
#[test]
#[ignore = "a measurement"]
fn review_what_is_kept_while_no_run_finishes() {
    let holes = std::env::var("HOLES").map_or(3, |h| h.parse().unwrap());
    let edits: u32 = std::env::var("EDITS").map_or(10, |h| h.parse().unwrap());
    let (doc, _, from) = cuts(1, holes);
    let (doc, small) = block(doc, (-9.0, -8.0), (0.0, 1.0), 0.5);
    let kept = KeptResults::default();
    let go = |doc: &ProfileDoc, opts: &EvalOptions| {
        on_pool(4, || {
            run(doc, &kept, RunOf::Committed, &CancelToken::new(), opts)
        })
    };
    go(&doc, &parallel()).unwrap();
    let (doc, _, _) = fixture::linear(doc, small, [1.0, 0.0, 0.0], 2.0, 50);
    let tight = EvalOptions {
        member_budget: 10,
        ..parallel()
    };
    for edit in 0..edits {
        let doc = deep(&doc, from[0], 0.5 + 0.001 * f64::from(edit));
        assert!(go(&doc, &tight).is_err(), "over its budget");
        if edit % 10 == 9 {
            println!("{edit}: {kept:?} rss {}", rss());
        }
    }
}

fn rss() -> String {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let find = |key: &str| {
        status
            .lines()
            .find(|l| l.starts_with(key))
            .unwrap_or("")
            .to_owned()
    };
    format!("{} {}", find("VmRSS"), find("Threads"))
}

/// A run in which nothing changed, and one with one small edit, over a store
/// that holds `STATES` states, beside `evaluate` over its prior.
#[test]
#[ignore = "a measurement"]
fn review_what_the_store_costs() {
    let of: u32 = std::env::var("STATES").map_or(10, |s| s.parse().unwrap());
    let nodes = std::env::var("NODES").map_or(400usize, |n| n.parse().unwrap());
    {
        let mut doc = ProfileDoc::empty_derived("review-10917-a-cost", Tol::witness());
        let mut last = None;
        for at in 0..nodes / 2 {
            let x = 2.0 * f64::from(u32::try_from(at).unwrap());
            let (next, id) = block(doc, (x, x + 1.0), (0.0, 1.0), 0.5);
            (doc, last) = (next, Some(id));
        }
        let last = last.unwrap();
        let kept = KeptResults::default();
        let none = CancelToken::new();
        let mut prior =
            editor_core::evaluate::<f64>(&doc, None, &none, &parallel(), Tol::witness()).unwrap();
        run(&doc, &kept, RunOf::Committed, &none, &parallel()).unwrap();
        let mut times = [Duration::ZERO; 4];
        for step in 0..of {
            let edited = deep(&doc, last, 0.5 + 0.01 * f64::from(step + 1));
            for (at, changed) in [(0, &edited), (1, &edited)] {
                let from = Instant::now();
                run(changed, &kept, RunOf::Preview, &none, &parallel()).unwrap();
                times[at] += from.elapsed();
                let from = Instant::now();
                prior = editor_core::evaluate::<f64>(
                    changed,
                    Some(&prior),
                    &none,
                    &parallel(),
                    Tol::witness(),
                )
                .unwrap();
                times[2 + at] += from.elapsed();
            }
        }
        println!(
            "{nodes} nodes: kept edit {:?} same {:?}; prior edit {:?} same {:?}; {kept:?}",
            times[0] / of,
            times[1] / of,
            times[2] / of,
            times[3] / of
        );
    }
}

/// A given-up run's placements: a family of `COUNT` copies of a plate, given
/// up while the plate's extrude runs.
#[test]
#[ignore = "a measurement"]
fn review_what_a_given_up_run_places() {
    let count: i64 = std::env::var("COUNT").map_or(300, |h| h.parse().unwrap());
    let (doc, one, row) = copies(count);
    let kept = KeptResults::default();
    let cancel = CancelToken::new();
    let stop = cancel.clone();
    let at = Arc::new(std::sync::Mutex::new(None::<Instant>));
    let when = Arc::clone(&at);
    let opts = EvalOptions {
        rehearsal: Some(editor_core::Rehearsal {
            draw: None,
            before: Some(Arc::new(move |id| {
                if id == one {
                    stop.cancel();
                    *when.lock().unwrap() = Some(Instant::now());
                }
            })),
        }),
        ..parallel()
    };
    let ran = on_pool(4, || run(&doc, &kept, RunOf::Preview, &cancel, &opts));
    let since = at.lock().unwrap().unwrap().elapsed();
    if let Ok(ev) = &ran {
        println!(
            "{:?}, recomputed {}, {}",
            ev.stand(row).is_ok(),
            ev.recomputed,
            rss()
        );
        let from = Instant::now();
        let again = on_pool(4, || {
            run(
                &doc,
                &kept,
                RunOf::Preview,
                &CancelToken::new(),
                &parallel(),
            )
        });
        println!(
            "again {:?}, recomputed {}",
            from.elapsed(),
            again.unwrap().recomputed
        );
    }
    println!(
        "{count} copies: {since:?} after its cancel; whole: {}, the family stands: {}; {kept:?}",
        ran.is_ok(),
        ran.as_ref()
            .map_or_else(|run| run.owed(row).is_none(), |_| true)
    );
}

/// Ten quick edits to what every one of `CUTS` cuts reads, each run on a
/// thread of its own as the window's are: the most threads at once, and how
/// long past the last edit its run lands, beside the last document alone.
#[test]
#[ignore = "a measurement"]
fn review_threads_during_ten_quick_edits() {
    let holes = std::env::var("HOLES").map_or(4, |h| h.parse().unwrap());
    let many = std::env::var("CUTS").map_or(3, |h| h.parse().unwrap());
    let (doc, _, from) = cuts(many, holes);
    let deepened = |step: u32| {
        from.iter().fold(doc.clone(), |doc, &id| {
            deep(&doc, id, 0.5 + 0.01 * f64::from(step))
        })
    };
    let alone = Instant::now();
    run(
        &deepened(99),
        &KeptResults::default(),
        RunOf::Preview,
        &CancelToken::new(),
        &parallel(),
    )
    .unwrap();
    let alone = alone.elapsed();
    println!("before {}", rss());
    let kept = KeptResults::default();
    let mut runs: Vec<(CancelToken, std::thread::JoinHandle<_>)> = Vec::new();
    let threads = || {
        rss()
            .split_whitespace()
            .last()
            .unwrap()
            .parse::<usize>()
            .unwrap()
    };
    let mut most = 0;
    for step in 0..10 {
        if let Some((cancel, _)) = runs.last() {
            cancel.cancel();
        }
        let (doc, kept, cancel) = (deepened(step), kept.clone(), CancelToken::new());
        let stop = cancel.clone();
        runs.push((
            cancel,
            std::thread::spawn(move || {
                run(&doc, &kept, RunOf::Preview, &stop, &parallel()).is_ok()
            }),
        ));
        let until = Instant::now() + alone / 10;
        while Instant::now() < until {
            most = most.max(threads());
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    let alive = runs.iter().filter(|(_, run)| !run.is_finished()).count();
    let last = Instant::now();
    assert!(runs.pop().unwrap().1.join().unwrap());
    println!(
        "alone {alone:?}; the last landed {:?} after its edit; {alive} runs alive; at most {most} threads; {}",
        last.elapsed(),
        rss()
    );
}

/// The documents of the measurements, written to `DUMP`, for the window.
#[test]
#[ignore = "writes files"]
fn review_dump() {
    let dir = std::env::var("DUMP").unwrap();
    for (many, holes) in [(3, 5), (1, 7), (3, 3), (1, 3)] {
        let mut doc = cuts(many, holes).0;
        for id in doc.ids() {
            if let Some(Node::Subtract { .. }) = doc.node(id) {
                doc = fixture::insert(doc, fixture::stood(id)).0;
            }
        }
        let text = editor_core::persist::save(&doc, Tol::witness()).unwrap();
        std::fs::write(format!("{dir}/cuts-{many}-{holes}.pncad"), text).unwrap();
    }
}

/// **A run canceled before its copy was placed says that it was canceled**,
/// over the kept results as over none. A block and its copy in the world, as
/// a window's documents end; the cancel comes while the block's extrude runs.
/// Red at c684dac135 over the kept results: every step left follows the one
/// that ran, so the canceled run is whole, and the window shows the edit that
/// was canceled.
#[test]
fn review_a_canceled_run_says_so() {
    let doc = ProfileDoc::empty_derived("review-10917-a-cancel", Tol::witness());
    let (doc, slow) = block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
    let (doc, _) = fixture::insert(doc, fixture::stood(slow));
    for kept in [None, Some(KeptResults::default())] {
        let cancel = CancelToken::new();
        let stop = cancel.clone();
        let opts = EvalOptions {
            rehearsal: Some(editor_core::Rehearsal {
                draw: None,
                before: Some(Arc::new(move |id| {
                    if id == slow {
                        stop.cancel();
                    }
                })),
            }),
            ..EvalOptions::default()
        };
        let ran = match &kept {
            Some(kept) => run(&doc, kept, RunOf::Committed, &cancel, &opts),
            None => editor_core::evaluate(&doc, None, &cancel, &opts, Tol::witness()),
        };
        assert!(ran.is_err(), "whole; over kept results: {}", kept.is_some());
    }
}

/// How much `kept` says that it holds.
fn held(kept: &KeptResults<f64>) -> usize {
    let said = format!("{kept:?}");
    let digits: String = said.chars().filter(char::is_ascii_digit).collect();
    digits.parse().expect("it says a number")
}

/// A holed plate and `count` copies of it in a row.
fn copies(count: i64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("review-10917-a-copies", Tol::witness());
    let (doc, one) = plate(doc, 5, 0.5);
    let (doc, _, row) = fixture::linear(doc, one, [1.0, 0.0, 0.0], 0.01, count);
    (doc, one, row)
}

/// **A placed copy weighs what it holds**: its body is its source's, and its
/// names are its own. Forty copies hold more than twenty by twenty tables of
/// names, at the size of the names alone. Red at c684dac135, where a copy
/// weighs its slot and its records.
#[test]
fn review_a_copy_weighs_its_names() {
    let weighs = |count| {
        let (doc, one, _) = copies(count);
        let kept = KeptResults::default();
        let ev = run(
            &doc,
            &kept,
            RunOf::Committed,
            &CancelToken::new(),
            &parallel(),
        )
        .unwrap();
        (held(&kept), ev.table_at(one).unwrap().iter().count())
    };
    let ((few, names), (many, _)) = (weighs(20), weighs(40));
    let table = names * size_of::<editor_core::StableName>();
    assert!(
        many - few >= 20 * table,
        "a copy weighs {}, and its {names} names {table} at the least",
        (many - few) / 20
    );
}

/// A drag of what `COUNT` copies read, `EDITS` steps: what the store says it
/// holds, and what the process does. With `FRESH`, each step over a store of
/// its own: what the process grows by where nothing is kept.
#[test]
#[ignore = "a measurement"]
fn review_a_drag_under_a_pattern() {
    let count: i64 = std::env::var("COUNT").map_or(300, |h| h.parse().unwrap());
    let edits: u32 = std::env::var("EDITS").map_or(10, |h| h.parse().unwrap());
    let (doc, one, _) = copies(count);
    let fresh = std::env::var("FRESH").is_ok();
    let mut kept = KeptResults::default();
    for edit in 0..edits {
        let doc = deep(&doc, one, 0.5 + 0.001 * f64::from(edit));
        if fresh {
            kept = KeptResults::default();
        }
        run(
            &doc,
            &kept,
            RunOf::Preview,
            &CancelToken::new(),
            &parallel(),
        )
        .unwrap();
        println!("{edit}: held {} MB, {}", held(&kept) >> 20, rss());
    }
    drop(kept);
    println!("dropped: {}", rss());
}
