---
id: a-union-with-a-solid-inside-both-of-two-overlapping-pieces-refuses-in-one-run
kind: issue
title: A union with a solid that lies inside both of two overlapping pieces refuses in one run, where the assembly should come back as it was
status: open
opened: 2026-12-29
priority: P3
---

Found by a reviewer of PR 11130. The assembly of `[0, 2]³` and
`[1, 3] × [0.2, 1.8] × [0.2, 1.8]`, united with
`[1.2, 1.8] × [0.5, 1.5] × [0.5, 1.5]`, which lies inside both. The block adds
nothing to either piece, so the assembly should come back as it was
(`crates/topo/README.md`, `[topo.one-run]`). `topo::boolean_op_with` refuses it
`Pieces(Overlapping)`, a refusal about how the result's solids stand to each
other.

`topo::boolean_by_solid` answers it: a solid inside each of several is of each
and joins none to another
(`crates/topo/tests/a_boolean_of_overlapping_solids.rs`,
`a_union_with_a_solid_inside_both_of_two_overlapping_pieces_leaves_them`). A
document's union reaches the one run.

## Done when

One run gives the assembly back, or the document's union goes through the door by
solid.
