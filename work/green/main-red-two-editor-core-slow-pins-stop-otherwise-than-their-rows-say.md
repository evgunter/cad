---
id: main-red-two-editor-core-slow-pins-stop-otherwise-than-their-rows-say
kind: issue
title: Main red (slow set): a headed press fit and a ball's premises each fail in a way no open row describes
status: open
opened: 2026-12-26
---


Two slow rows of `editor-core` fail on main at the default ε, with the same
words at `6d6e2c69068` and at `67358acea42` (2026-12-26), the two sides of
PR 11642's merge. Found by ONEROUND. Not bisected, and the other two ε rows
were not run. Each test is named by an open row, but for something else.

- **`intent_s5_c_quietable::a_headed_press_fit_is_not_quietable`**
  (`crates/editor-core/tests/intent_s5_c_quietable.rs:382`): the row expects
  that no assertion quiets the pin's overlap, and one does (`[true]`, where
  `[false]` is pinned). This looks like the better answer: the row says why the
  overlap stayed loud (the head's round rest on the plate was not read), and
  `work/bypiece/a-round-foot-resting-beside-a-sunk-one-is-no-contact-of-its-own.md`
  asks for just that to change. By reading only: whether the rest is now a
  contact of its own was not looked at. Read that before the pin is turned.
- **`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`**
  (`crates/editor-core/tests/witness_premises_rows.rs:145`): pinned red on the
  cup's vectors parting
  (`work/embed/the-cups-witness-and-point-replay-vectors-part-since-7974.md`),
  it now stops earlier, on "the ball's premises are not on the vector: {}". The
  witness of a ball beside a block lists no `props` premise at all, and the row
  stops there, before it compares the ball's vectors or reports the cup's.

`cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=intent_s5_c_quietable::a_headed_press_fit_is_not_quietable) + test(=witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents)'`
