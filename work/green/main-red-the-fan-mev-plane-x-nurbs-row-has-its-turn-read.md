---
id: main-red-the-fan-mev-plane-x-nurbs-row-has-its-turn-read
kind: issue
title: Main red (slow set): the fan-mev plane x NURBS row pins a loop turn as unread, and no such finding comes
status: open
opened: 2027-01-02
priority: P3
cost: E
---


Seen in the gate of PR 11743 (`slow set (the rest)`, 2027-01-02), whose change is
not its cause: the nightly of 2027-01-02 at `bc01f4d6e9` has it red at every ε, in
the same words.

`euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it`
panics at `crates/topo/src/euler.rs:6767`, "the turn is not read": the row takes a
`LoopTurnUndecided` of the plane face out of the findings, in the pillow or in
the split body, and there is none. It is the pillow's that is gone (`Together`);
the split body still has its own (`Thin`). A likely cause, not proved: `eb3e865be6a`
(PR 12231, 2026-12-30) hands a slit on a spline to the at-rest gate, where it was
refused as undecided. The pin dates from `b5c4f0de407`
(2026-12-24).

`live::tests::production_reads_an_edges_curve_only_through_the_view` is red beside
it. `main-red-two-topo-source-scans-name-read-loop-and-a-test-in-validate` holds
its first site; since `cut_parts.rs` came to `sweep` it names `shape` there too.

## Done when

The row is green at the three ε, with what the plane face's turn is read by
named, or with the pin restored if it should not be.
