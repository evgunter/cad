//! **A range over a boolean leaves room on the smallest stack.**
//!
//! A value's certified range replays the document at `Sym<Interval>`,
//! the widest scalar the app runs, and the edge a boolean certifies is
//! the deepest call of that replay: deeper than a coincidence proof,
//! which makes the same calls at `Sym<f64>`. The viewer runs it inline
//! in the browser, on the page's one mebibyte, and on workers of two on
//! the desktop. An overflow there is no refusal: it ends the page, with
//! whatever was unsaved.
//!
//! The door is concrete, so the library holds the code it runs at the
//! level cargo builds libraries at, whatever level this binary has.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::range::{RangeBudget, RangeField, RangeSeed, certified_range};
use editor_core::{Bodies, Node, ProfileDoc, RecipeNodeId, SlotId, Stop};
use fixture::{insert, len, slid, square, tol};
use test_utils::own_thread::{WASM_STACK, on_a_stack_of};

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
            slide: editor_core::straight(),
        },
    )
}

/// A box less a box over its corner, and the first box's extrude: every
/// face the tool crosses is joined across.
fn notched() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty(
        editor_core::DocumentId::derive("range-over-a-boolean-stack"),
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

/// The stack the range below must fit: five eighths of the smallest
/// (640 KiB).
///
/// Measured 2026-12-24 at `opt-level` 1, to 16 KiB: the range takes 533
/// KiB, and took 698 while an edge's description and its curve held
/// their chart image by value. The rest of the page's stack is for what
/// the row does not run: the page's own frames under the call, a longer
/// chain of poses (12 KiB a slide), a document that reaches a deeper
/// certificate.
const ROOM: usize = WASM_STACK / 8 * 5;

/// The stack the range is run on: [`ROOM`] at the levels the page is built
/// at, and four times it where the kernel's libraries are built at
/// opt-level 0 (a plain `cargo test`), where the same range took between
/// 1.5 and 2 MiB (2027-01-02) and the page's budget says nothing. There
/// the row still holds that the replay reaches the boolean and proves it
/// (`work/green/a-range-over-a-boolean-overflows-the-smallest-stack-test-at-opt-0.md`).
fn room() -> usize {
    if test_utils::own_thread::LIBRARY_OPT_LEVEL == "0" {
        ROOM * 4
    } else {
        ROOM
    }
}

/// The certified range of the notched box's height.
#[test]
fn a_range_over_a_boolean_leaves_room_on_the_smallest_stack() {
    let (doc, base) = notched();
    let field = RangeField::Slot {
        node: base,
        slot: SlotId::Distance,
    };
    let proven = on_a_stack_of(room(), move || {
        certified_range(
            &doc,
            &field,
            RangeSeed::symmetric(1e-6),
            &RangeBudget::new(1, 1),
            None,
            &Stop::default(),
            tol(),
        )
        .map(|range| !range.nothing_proven())
    });
    assert_eq!(
        proven,
        Ok(true),
        "the replay reached the boolean and proved it"
    );
}
