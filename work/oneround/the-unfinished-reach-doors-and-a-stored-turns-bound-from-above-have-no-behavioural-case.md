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
`wedge_reach::wedge_reach_rows::an_unfinished_reader_reads_no_cover_and_refuses_a_zero`.
The wiring is read off the doors' code, comments and literals blanked:
`the_unfinished_doors_read_their_reaches_unfinished`. Holding the wiring by a
type instead is `the-finished-wedge-reader-takes-no-evidence-the-body-is-finished`.

**A stored edge's turn on the mark.** On the fix head, dropping a stored
edge's bound from above (`TurnReach::of`) fails five tests, each a turn on the
mark between stored edges:
- `pcurves::pole_slit_tests::a_two_edge_slit_turns_by_its_loops_winding_on_the_faces_side`;
- `pcurves::pole_slit_tests::a_split_beside_a_two_edge_slit_keeps_its_turn`;
- three rows of `a_slit_tip_at_a_cone_apex_reads_its_full_turn`.

The case reviewer r1 found inside a cover read (the swept cusp's revolve)
decides no turn there now. The fold's arm sets those reaches, so no cover is
read and the face's lift does not run again.

## Done when

Both halves are pinned as above.
