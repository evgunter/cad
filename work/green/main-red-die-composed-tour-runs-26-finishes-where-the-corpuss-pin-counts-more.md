---
id: main-red-die-composed-tour-runs-26-finishes-where-the-corpuss-pin-counts-more
kind: issue
title: Main is red on the corpus's pinned count of finishes: 355 against 417, and die_composed_tour alone fell far
status: open
opened: 2026-12-24
priority: P2
cost: E
---


`editor-core::all`
`corpus_finish_count::the_corpus_runs_its_pinned_count_of_finishes`
(`crates/editor-core/tests/corpus_finish_count.rs:42`, slow set) counts 355
finishes on main at `b8229ddc55`, default ε, where `PINNED` is 417. The pin was
last set on 2026-12-23 (`f65df71e93`).

`die_composed_tour` runs 26. The last count that the pin's note gives for it is
69 (PR 9873), so it holds at least most of the 62 that are gone: the note gives
no count for every document, so whether others moved was not told apart. `die`
(114), `kitchen_sink` (20) and `revolves_on_one_axis` (8) read what the note
says they do.

**Fewer finishes may be right**, where a door stopped replaying a body it need
not, or wrong, where a verdict is carried that should be derived. The row asks
that a move be read and stated, and not silenced. What moved it was not looked
for.

Met by PR 10479, which gives the same 355, document by document.
