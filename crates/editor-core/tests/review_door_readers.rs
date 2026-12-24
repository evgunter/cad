//! **How often a door's counting is run** (`editor_core::product::Census`),
//! whatever number of nodes read it: from the review of the readers' logs.
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI: the row at the `Probe`
//! scalar pins how often a counting is run and reads no K sample, so the
//! K sweep has nothing to take from it. The row at the other scalars runs
//! on every merge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::eval::OwnRecord;
use editor_core::test_support::evaluate;
use editor_core::{Bodies, CancelToken, EvalOptions, Node, ProfileDoc, RecipeNodeId};
use geom_core::{Interval, Sym, Tol};

use crate::blocks::{block, block_on};
use crate::fixture::{self, drive_table, insert, on_table};

fn assemble(doc: ProfileDoc, of: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(of.iter().map(|&m| m.into()).collect());
    insert(doc, Node::Assemble { members })
}

fn stood_block(name: &str) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(name, Tol::witness());
    let (doc, a) = block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    insert(doc, fixture::stood(a))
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
