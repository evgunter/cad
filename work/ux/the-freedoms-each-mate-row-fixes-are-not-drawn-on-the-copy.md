---
id: the-freedoms-each-mate-row-fixes-are-not-drawn-on-the-copy
kind: issue
title: the freedoms each mate row fixes are not drawn on the copy, so a doubly fixed one is only said
status: open
opened: 2026-12-22
priority: P2
cost: M
refs: [an-overconstrained-mate-refusal-names-no-way-out, a-mates-seats-are-said-not-drawn]
---


## Finding

Split from `an-overconstrained-mate-refusal-names-no-way-out`, whose fix
asked for two things: an offer of the one mate that says both, and a
drawing of the freedoms each row fixes. The offer is built
(`crates/viewer/src/one_mate.rs`); the drawing is this row.

When two mates are refused as overconstrained, nothing in the picture
says what each one fixes, or which freedom they both fix. The offer
covers the pairs one mate can say. For the rest (two plane mates sharing
a direction, say) a person has only the refusal's words.

## Fix

On the copy, at the mated point, draw what the focused row fixes: an
arrow for each slide and an arc for each turn, and the freedoms two rows
fix marked apart. It needs three things the viewer does not have:

- the freedoms each mate fixes as directions at a point. A mate's
  family (`editor_core::mate::SubgroupFamily`) gives their number and
  kind; the directions are its poses' (`Seat::mates`);
- the doubly fixed ones, which the fault does not carry
  (`work/msolve/an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate.md`);
- a viewport mark that is a glyph rather than a lit face, edge or
  vertex. `a-mates-seats-are-said-not-drawn` adds the marks per mate row
  that this one should stand beside.

## Read 2026-12-26 (nothing run)

- **Directions.** `editor_core::mate::Subgroup`
  (`crates/editor-core/src/mate/coset.rs`), public beside `SubgroupFamily`,
  already carries what the family leaves out: a plane's `normal`, an axis's
  `point` and `direction`, a ball's `point`. It says what is left FREE, so
  what a row fixes is its complement.
- **Doubly fixed.** `MateFault::Overconstrained` still carries only the
  constraints' ids, `finer` and `free`, a count. The function that refuses,
  `overconstrained` (`crates/editor-core/src/mate/solve.rs`), has each
  constraint's `Equations` in hand and hands on just the ids that
  `already_fixed` names.
- `a-mates-seats-are-said-not-drawn` is now closed, so the row to stand
  beside is there; whether it draws any glyph was not looked at.
