---
id: main-red-three-editor-core-slow-rows-whose-failure-no-row-describes
kind: issue
title: Main red (slow set): a headed press fit, two short tangent rods and a ball's premises each fail in a way no open row describes
status: open
opened: 2026-12-26
---


Three slow rows of `editor-core` fail on main at the default ε, with the same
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
- **`union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase`**
  (`crates/editor-core/tests/union_fold_face_face_touch.rs`): two rods of
  height 3e-5, both seams at phase 0, are refused with
  `ClassificationInvariant`, "odd number of surviving crossing records at a
  vertex pair". They built when
  `work/heldrecords/two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase.md`
  closed (2026-12-18). A body that built is refused, as a kernel fault, so of
  the three this is the regression.
- **`witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents`**
  (`crates/editor-core/tests/witness_premises_rows.rs:145`): pinned red on the
  cup's vectors parting
  (`work/embed/the-cups-witness-and-point-replay-vectors-part-since-7974.md`),
  it now stops earlier, on "the ball's premises are not on the vector: {}". The
  witness of a ball beside a block lists no `props` premise at all, and the row
  stops there, before it compares the ball's vectors or reports the cup's.

`cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=intent_s5_c_quietable::a_headed_press_fit_is_not_quietable) + test(=union_fold_face_face_touch::two_rods_touching_along_a_ruling_build_at_every_seam_phase) + test(=witness_premises_rows::a_point_replay_states_the_witnesss_vector_on_curved_documents)'`
