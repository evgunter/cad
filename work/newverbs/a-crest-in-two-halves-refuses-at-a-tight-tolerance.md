---
id: a-crest-in-two-halves-refuses-at-a-tight-tolerance
kind: issue
title: A thread whose crest is drawn in two halves is refused at a tolerance of about 1e-12
status: open
opened: 2026-12-27
priority: P3
cost: M
---

An M6 x 1 thread of 1.2 turns whose outline starts in the middle of its crest
has a wall for each half of it, and the two meet smoothly along a helix. At
1.37e-12 the sweep refuses it: "whether two faces meeting smoothly at an edge
curve apart there is undecided". At 1e-9 and 1e-6 it is made, and so are the
same thread with its crest whole and one whose root is a corner, at all three.

Both halves are fits, so it was so before a crest could be a cylinder
(`crates/sweep/src/screw.rs`): the same section refuses in the same words with
every wall a fit. The likely cause, not traced, is that two fits of one
cylinder differ in their bend by more than so tight a band allows.

`a_side_that_only_measures_as_parallel_keeps_its_fit` in
`crates/sweep/tests/a_threads_crest_is_a_cylinder.rs` expects the refusal.

## Done when

That test has no arm for a refusal.
