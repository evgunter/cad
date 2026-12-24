---
id: doc-bit-eq-does-not-read-the-product-slot
kind: issue
title: Doc::bit_eq, the replay-identity comparator, answers equal for two documents that differ only in their product slot
status: closed
closed: 2026-12-24
opened: 2026-12-23
priority: P3
cost: E
---

## Finding

`Doc::bit_eq` (`crates/editor-core/src/doc.rs:3894`) compares every field of `Doc` but `product` (`crates/editor-core/src/doc.rs:883`). Its own doc calls it "spec D7's replay-identity comparator" and says to use it "for replay pins and audits". Two documents that differ only in what their product reads are equal to it.

Seen by running: `review_9783_delta::a_worker_never_answers_for_another_document` keyed kept answers by it, and got the answer of a document whose product read a group for one whose product was empty. The two print the same but for that field.

What it costs: every test that says "one undo puts the document back" or "replay gives the same document" with it says nothing about the product. The viewer's tests do so in many places. No code outside tests was found to call it on a document.

## What it wants

`self.product == other.product` in the comparison, and the struct destructured there, so that a field added later has to say how it compares, as `FreeVar::bit_eq` beside it does. Then the tests that go red are looked at one by one: each was passing over a difference. `common::same_document` (`crates/viewer/tests/common/mod.rs`) goes with it.

## Closed

`Doc::bit_eq` destructures `Self` and compares the product slot, so a
new field cannot fall outside it. The viewer suites' `same_document`,
which compared the slot beside it, is gone.
