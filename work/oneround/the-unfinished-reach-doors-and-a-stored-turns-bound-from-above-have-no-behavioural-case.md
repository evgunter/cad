---
id: the-unfinished-reach-doors-and-a-stored-turns-bound-from-above-have-no-behavioural-case
kind: issue
title: topo: the three doors that read their reach unfinished, and a stored edge's turn on the mark, have no behavioural test
status: closed
closed: 2026-12-01
opened: 2026-12-01
---


## What

PR 7262's first head left two gaps, and its mutants showed them.

**The three unfinished doors: no behavioural case exists.** The doors are
`euler::certify_rebased_run`, `attach::set_face_surfaces_certifying` and the
boolean graft. On PR 7262's fix head, every time a Zero at the bound from
below met a reach typed unfinished was logged over the `ci` profile of topo
and sweep at 1e-9 (`CAD_FUZZ_SEED=0x7262`): 7,396 tests, zero events.

Without a Zero, a finished reader and an unfinished one read the same: no
cover. And all four doors feed certification, which refuses a Zero either way
(reviewer r1, M11). So the half of this row that asked for a door-level case
cannot be met, and is retired.

What the type does is pinned at the reader instead:
`wedge_reach::tests::an_unfinished_reader_reads_no_cover_and_refuses_a_zero`.
The wiring is read off the doors' code, comments and literals blanked:
`the_unfinished_doors_read_their_reaches_unfinished`. Holding the wiring by a
type instead is `the-finished-wedge-reader-takes-no-evidence-the-body-is-finished`.

**A stored edge's turn on the mark.** Pinned by
`a_swept_cusp_is_legal_at_rest::the_cusps_turn_between_stored_edges_reads_its_bound_from_above`.

## Done when

Both halves are pinned as above.
