//! **Review of PR 10701 (B): what the schedule costs where it gains
//! nothing.** An ignored row that prints times, for a reader to run on the
//! head and on main, each built alike:
//! `--ignored --nocapture --test-threads 1 review_10701_b_time`. It asserts
//! nothing about a clock.
//!
//! What it stands beside counts, and needs no clock:
//! [`a_run_reads_each_nodes_seats_once`].

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::time::Instant;

use crate::blocks::block;
use crate::fixture::{self, on_pool};
use editor_core::{CancelToken, EvalOptions, ProfileDoc, RecipeNodeId};
use geom_core::Tol;

/// A plate, and `posts` posts that each stand on it: what a person makes
/// who puts many small things on one body. Three nodes a post.
pub(crate) fn plate_with_posts(posts: u32) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("review-10701-b-plate", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 40.0), (0.0, 40.0), 1.0);
    let (doc, plate) = fixture::insert(doc, fixture::stood(plate));
    (0..posts).fold(doc, |doc, k| {
        let (x, y) = (f64::from(k % 10) * 3.0, f64::from(k / 10) * 3.0);
        let (doc, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 2.0);
        fixture::slid(doc, plate, post, [x + 0.5, y + 0.5, 1.0]).0
    })
}

/// `stacks` stacks of `high` posts, each post on the one below it: at
/// most `stacks` nodes can run at once, and each waits for one.
pub(crate) fn stacks(stacks: u32, high: u32) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("review-10701-b-stacks", Tol::witness());
    let mut tops: Vec<RecipeNodeId> = Vec::new();
    let mut doc = doc;
    for s in 0..stacks {
        let at = 5.0 * f64::from(s);
        let (next, base) = block(doc, (at, at + 1.0), (0.0, 1.0), 1.0);
        let (next, base) = fixture::insert(next, fixture::stood(base));
        doc = next;
        tops.push(base);
    }
    for _ in 1..high {
        for top in &mut tops {
            let (next, post) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
            let (next, placed) = fixture::slid(next, *top, post, [0.0, 0.0, 1.0]);
            doc = next;
            *top = placed;
        }
    }
    doc
}

/// `n` blocks that read nothing of one another.
pub(crate) fn wide(n: u32) -> ProfileDoc {
    (0..n).fold(
        ProfileDoc::empty_derived("review-10701-b-wide", Tol::witness()),
        |doc, k| {
            let at = 2.0 * f64::from(k);
            block(doc, (at, at + 1.0), (0.0, 1.0), 0.5).0
        },
    )
}

fn timed(name: &str, doc: &ProfileDoc, threads: usize, parallel: bool) {
    let opts = EvalOptions {
        parallel,
        ..EvalOptions::default()
    };
    let run = || {
        on_pool(threads, || {
            let from = Instant::now();
            let ran =
                editor_core::evaluate::<f64>(doc, None, &CancelToken::new(), &opts, Tol::witness());
            let took = from.elapsed();
            let ev = ran.ok().expect("nothing stops it");
            assert_eq!(ev.recomputed, doc.ids().len(), "every node builds");
            took.as_secs_f64() * 1e3
        })
    };
    for _ in 0..3 {
        run();
    }
    let mut ms: Vec<f64> = (0..21).map(|_| run()).collect();
    ms.sort_by(f64::total_cmp);
    println!(
        "TIME {name:<22} nodes {:>4} pool {threads} parallel {parallel:<5} min {:>7.2} q1 {:>7.2} med {:>7.2} q3 {:>7.2} max {:>7.2} ms",
        doc.ids().len(),
        ms[0],
        ms[5],
        ms[10],
        ms[15],
        ms[20]
    );
}

#[test]
#[ignore = "prints times; asserts nothing about a clock"]
fn review_10701_b_time_of_cheap_documents() {
    let docs = [
        ("plate with 66 posts", plate_with_posts(66)),
        ("4 stacks of 25", stacks(4, 25)),
        ("2 stacks of 50", stacks(2, 50)),
        ("1 stack of 100", stacks(1, 100)),
        ("200 blocks apart", wide(100)),
    ];
    // `REVIEW_QUICK` in the environment: one round, on a pool of four.
    let quick = std::env::var_os("REVIEW_QUICK").is_some();
    for round in 0..(if quick { 1 } else { 2 }) {
        println!("TIME round {round}");
        for (name, doc) in &docs {
            for (threads, parallel) in [(4, true), (4, false), (1, true), (2, true)] {
                if !quick || threads == 4 {
                    timed(name, doc, threads, parallel);
                }
            }
        }
    }
}

/// **A run reads each node's seats once before it starts**
/// (`EvalCounters::seats_read`), on documents whose nodes read many others.
/// Red if it walks the document again for each node, which made a plate
/// with 66 posts take twice as long.
#[cfg(debug_assertions)]
#[test]
fn a_run_reads_each_nodes_seats_once() {
    use editor_core::eval::EvalCounters;
    for doc in [plate_with_posts(6), stacks(2, 8), wide(10)] {
        // Loaded, so that nothing is held of what its edits read.
        let text = editor_core::persist::save(&doc, Tol::witness()).unwrap();
        let doc = editor_core::persist::load(&text, Tol::witness()).unwrap();
        let before = EvalCounters::on_this_thread();
        let opts = EvalOptions::default();
        let ran =
            editor_core::evaluate::<f64>(&doc, None, &CancelToken::new(), &opts, Tol::witness());
        assert!(ran.is_ok());
        let read = EvalCounters::on_this_thread().since(before).seats_read;
        let nodes = doc.ids().len() as u64;
        assert!(read <= nodes, "{read} reads of {nodes} nodes' seats");
    }
}
