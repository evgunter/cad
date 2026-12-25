---
id: sym-rs-is-one-file-with-a-347-line-header
kind: issue
title: geom-core's sym.rs is 8,706 lines behind a 980-line header, and the header's sentences keep going false
status: open
opened: 2026-09-06
parent: SYM-2
priority: P4
cost: M
---

`crates/geom-core/src/sym.rs` is 8,706 lines. The first 980 or so are one
`//!` header, which holds the whole tier's argument, and the inline test
module is the last 2,600. (The row was opened at 3,898 lines and a
347-line header. SYM-2 took the coefficient ring and the polynomial out as
`sym/rational.rs` and `sym/form.rs`, and later units added siblings of
their own; the file grew past what they removed.)

The harm is not the size. A contract sentence hundreds of lines from its
code goes false and nobody notices, and that has now been found eight
times (below).

## What is owed

1. The test module moves to `sym/tests.rs`. It was written and reverted
   once, for the reason in
   `work/ciw/register-equal-allowlist-exempts-a-whole-file-and-hides-test-calls.md`;
   read that first.
2. The node table and its ids, the session with its memos, and the walk
   (`form_in`, `combine`, the ladder) become siblings, each with the part
   of the header that is about it. What stays in `sym.rs` is the scalar,
   the doors and the tier as a whole.
3. The false or historical sentences below are corrected as they move.

A pure move and the prose that goes with it, in that order, so that each
can be reviewed.

## Header sentences that the code does not honour

- *What a symbolic Zero claims* says the tier answers Zero exactly when two
  things hold, the second that the normal form is the zero polynomial. A
  zero that a constructor registered meets neither clause as written.
- *Node ids are content hashes* says an id is "never a sequence number".
  An opaque value's id is its minted name.
- *The DAG, and what is opaque in it* says an atom at zero folds "where
  that value is rational" and gives `acos 0 = π/2`. The rule is "where the
  value is expressible in the form's own vocabulary" (`unary_at_zero`). Its
  list of node kinds omits `Opaque`, and later kinds with it.
- *Freezing* ends "Every freeze is counted (`SymCounts::frozen`)". Only the
  plain walk's are: `form_in`'s `frozen` closure counts when `!early`. Say
  so there and on the field.
- The *census* section copies counts from a table that is no longer kept
  (`symbolic-tier-census`, closed), and the *cost* section's counts are
  owed a re-take (`symbolic-tier-costs-95-percent-of-the-m10-3-drive`).

## Item docs that tell how the code came to be

`SymId::UNRECORDED` ("used to be a second thing"), `SymOp::Powi` (the
unit's spec), `form_in` ("the first cut of this unit"), `form.rs`'s
`poisoned` ("the reviewer's row") and `algebra.rs`'s `poly_subst_square`
("the first cut", a 138-second replay). State the invariant each defends
in the present tense, and keep the measurement where it is the reason.

**2026-12-24 (tracker clean-up):** Rewritten with current numbers; four rows about the header and item docs are merged in. P4, from P1: no behaviour is wrong and nothing entrenches by waiting; it is a file split and prose.
