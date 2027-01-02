---
id: main-red-the-fan-mev-plane-x-nurbs-row-finds-no-unread-turn
kind: issue
title: Main red: topo's fan-mev plane × NURBS row pins a loop turn that is not read, and the finding is gone
status: open
opened: 2027-01-02
priority: P2
cost: E
---

**`euler::tests::a_fan_mev_rebases_the_plane_x_nurbs_class_through_the_policy_lane_and_mev_null_splits_it` is red on main at every ε.** It panics at `crates/topo/src/euler.rs:6767`, `the turn is not read`: the row takes one `ValidationError::LoopTurnUndecided` out of the findings of a plane face, and there is none.

Seen in main's nightly of 2027-01-02 (run 53253741203, at `bc01f4d6e92`), in the kernel part at the default ε, 1e-6 and the least ε, and here at 1e-9 on a branch with that main in it, whose change does not touch `topo`.

The pin came with `b5c4f0de407` (2026-12-24). The row has been red for other causes: `main-red-the-fan-mev-plane-x-nurbs-row-misses-a-tied-vertex-finding-at-the-default-eps` is closed, and `main-red-a-fan-mev-plane-x-nurbs-row-escalates-its-general-lane-at-1e-12` is open.

Not measured: which commit made the turn read, and whether the reading or the pin is right.

## Done when

The row is green at the three ε, with the change that moved the pin or the reading named.
