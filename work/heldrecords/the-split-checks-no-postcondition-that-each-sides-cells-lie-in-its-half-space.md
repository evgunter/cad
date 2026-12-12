---
id: the-split-checks-no-postcondition-that-each-sides-cells-lie-in-its-half-space
kind: issue
title: The split checks no postcondition that each side's cells lie in its closed half-space; the sides rest on cached vertex verdicts
status: closed
opened: 2026-11-23
priority: P1
cost: M
pr: 8661
closed: 2026-12-07
---

Filed with the parted-record build (Ev, PR 7489;
`a-record-the-split-parts-has-no-consumption-rule`), on the
orchestrator's word.

## What

The carry now consumes a record the split parts when each of its cells
reaches the cut by a vertex the split decided ON
(`crates/topo/src/boolean/records.rs` `reaches_the_cut`). That leans on
each side holding only material in its own closed half-space: a record
whose cells the split put on the wrong side, but which touch an ON
vertex, would be consumed as a meeting across the cut. Nothing checks
that postcondition.

- The sides are sorted by the reduce's cached per-vertex verdicts
  (`SplitReduction::sides`), read again by
  `crates/topo/src/splitting/finish.rs` `classify_shell` (cut path) and
  `whole_body_side` (uncut path); no cell of a finished side is measured
  against the plane afterwards.
- The side's gate re-measures nothing against the plane either:
  `validate_closed` reads topology and orientation, and
  `AtRestPolicy::finish` confirms the records it is handed and tiers 1
  to 3, none of which knows the plane.

## Direction

A postcondition on each side before its gate: every vertex the side
holds is ON or on the side's half-space by the reduce's verdict, and
every face's sample point (or every edge's midpoint) lies in the closed
half-space at the run's band, refusing typed where it does not. Pin it
with a mutant that sends a shell to the wrong side.

## 2026-12-06 — the postcondition, built

`crates/topo/src/splitting/finish.rs` `held_in_half_spaces` reads each
side at the end of `split_finish`, on the cut and the uncut path, before
the side's tier-2 gate, and refuses `SplitFinishError::CellOffItsSide`
naming the side, the cell and its `HalfSpaceReading`. What it measures:

- every vertex: the reduce's verdict (`SplitReduction::sides`), ON or the
  side's own; no verdict refuses (`Unrecorded`);
- every curved edge: its mid-parameter point's offset, decided at the
  run's band (`split_edge_side`, shared with `shell_side`); only a sign
  decided across refuses. With both ends ON only a conic gets there
  (the carrier gate keeps a spline clear), and a conic's offset in its
  angle is symmetric about the span's middle, so the midpoint is its
  extreme and an in-band midpoint holds the span within the band. Any
  other curved carrier with both ends ON refuses (`NotConic`), an edge
  with no certified carrier `Uncertified`; a line is affine, so its
  ends bound it;
- every face of a kind the gate does not arm (`classify::armed`, the
  one set both read): its reach along the normal
  (`census::face_reach_toward`), read clear of the plane on the side's
  side (`split_side_face_reach`). An armed kind is ruled: its offset is
  affine along each ruling, whose face segments end on its boundary, so
  its edges bound it.

Pinned in `finish.rs` `half_space_rows`, the mutant among them (one
shell carved onto the wrong side refuses at its vertex).

## 2026-12-07 — closed by PR 8661

Merged after a single FULL review (APPROVE-WITH-FIXES, no MAJOR) and the orchestrator's read of the fix pass. `finish.rs` `held_in_half_spaces` refuses `CellOffItsSide` before either side is gated; the real-pipeline mutants (28/28 moved shells, 14/14 swapped sides) all refuse there. (HELDRECORDS orchestrator)
