//! **A proof over a boolean fits the smallest stack it runs on.**
//!
//! The viewer proves inline in the browser, on the page's one mebibyte
//! (`test_utils::own_thread::WASM_STACK`), and on worker threads of two
//! on the desktop. Two proofs replay a document's booleans at a symbolic
//! scalar, and the join is their deepest call: a value's certified range
//! at `Sym<Interval>`, the deeper, and a coincidence proof at
//! `Sym<f64>`. A stack that overflows ends the page with whatever was
//! unsaved, and no refusal is typed.
//!
//! **What a row measures.** Both doors are concrete, so the library
//! holds the code they run at the level cargo builds it (`opt-level` 1),
//! whichever level this binary is built at. Those frames are larger than
//! the shipped build's, so a row here is red before the page is. Neither
//! row reads `RUST_MIN_STACK`: the thread's size is its own.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::{corpus, fixture};

use editor_core::range::{RangeBudget, RangeField, RangeSeed, certified_range};
use editor_core::{
    Bodies, ChecksConfig, EvalOptions, Node, ProfileDoc, RecipeNodeId, SlotId, Stop, Subject,
    product_recorded, run_checks_at_rest_on,
};
use fixture::{insert, len, run, slid, square, tol};
use test_utils::own_thread::on_the_smallest_stack;

/// A unit box, and the extrude.
fn block(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(
        doc,
        Node::Profile(fixture::desc(vec![square(0.0, 0.0, 1.0)])),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
        },
    )
}

/// A box less a box over its corner, and the first box's extrude: every
/// face the tool crosses is joined across.
fn notched() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty(
        editor_core::DocumentId::derive("proofs-fit-the-smallest-stack"),
        tol(),
    );
    let (doc, base) = block(doc);
    let (doc, tool) = block(doc);
    let (doc, tool) = slid(doc, base, tool, [0.25, 0.25, 0.5]);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: base.into(),
            tool: Bodies::spelled(vec![tool.into()]),
        },
    );
    (fixture::place(doc, cut).0, base)
}

/// The certified range of the notched box's height, on the page's stack.
#[test]
fn a_range_over_a_boolean_fits_the_smallest_stack() {
    let (doc, base) = notched();
    let field = RangeField::Slot {
        node: base,
        slot: SlotId::Distance,
    };
    let proven = on_the_smallest_stack(move || {
        certified_range(
            &doc,
            &field,
            RangeSeed::symmetric(1e-6),
            &RangeBudget::new(1, 2),
            None,
            &Stop::default(),
            tol(),
        )
        .map(|range| !range.nothing_proven())
    });
    assert_eq!(
        proven,
        Ok(true),
        "the replay reached the join and proved it"
    );
}

/// The coincidence proof of the die less its pips, on the page's stack.
#[test]
fn a_coincidence_proof_over_a_boolean_fits_the_smallest_stack() {
    let doc = corpus::die_pips::document().doc;
    let ev = run(&doc, &EvalOptions::default());
    let product = product_recorded(&doc, &ev, tol()).expect("the die is a product");
    let (_, job) = run_checks_at_rest_on(
        &doc,
        &ev,
        Subject::Product(&product),
        &ChecksConfig::default(),
        tol(),
    )
    .expect("the checks run");
    let job = job.expect("the pips leave coincidences to prove");
    let answered = on_the_smallest_stack(move || job.run(&doc, &Stop::default()).is_ok());
    assert!(answered, "the proof ran to its answer");
}
