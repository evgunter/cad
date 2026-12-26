---
id: a-short-ruling-ring-run-refuses-joindesync-at-a-fine-eps
kind: issue
title: a ring run along a short ruling refuses JoinDesync 'ring-run winding is degenerate' at ε 1e-12, where at 1e-9 it escalates
status: open
opened: 2026-10-16
priority: P2
cost: M
---

Filed by TANG (U2p review, PR 5203), split out of
`work/pcert/a-short-ruling-on-a-cylinder-chart-mints-its-pcurve-at-the-seams-u.md`.

## What

`crates/topo/src/boolean/join.rs:4572` (`ring_winding_order`) reads a
ring run's decided winding. A margin in band escalates
`SelfCheck(RingWinding)`, but a margin decided Zero returns
`JoinDesync { what: DEGENERATE_RING_WINDING }` (`join.rs:4584`). That
is a desync, the kernel's own error class, reached by a geometric
input. The only Zero it rewrites is the pinch-ray tie
(`pinch_ray_refusal`, `join.rs:4530`).

## Reproduction (main)

B is a unit rod about `y` over `[−2, 2]`, its seam turned 0.4 rad about
its axis. The second operand is the brick `x ∈ [0, 2]`, `y ∈ [−h, h]`,
`z ∈ [0.301, 2]`, whose bottom face cuts B's wall along a ruling `2h`
long. Both operands are re-posed (a rigid motion off the axes), every
op:

| ε | h = 1e-8 | h = 1e-6 | h = 1e-3 |
|---|---|---|---|
| 1e-9 | escalates `SelfCheck(RingWinding)` | builds | builds |
| 1e-12 | `JoinDesync` "ring-run winding is degenerate" | `JoinDesync` | builds |

The direct poses fail earlier, at the ruling's pcurve (the pcert item
above).

## The question

A run along a ruling `2h` wide encloses an area of order `h`, whatever
the band's scale. So a Zero at ε 1e-12 for an `h` of 1e-6, where 1e-9
builds, suggests the area margin is levered or read so that the run's
true area falls inside the zero band at the finer ε. Either the
reading is wrong, or a definite Zero here is a degenerate input that
deserves a typed refusal with a recourse, not a desync.

- 2026-12-23 — a Zero no longer asks a tie by itself. A run that a record
  shows going back along its chord is known first (`join::folds_back`), a
  Zero on a run of straight edges whose corners stand within ε of its
  chord goes back along it too (`join::corners_on_chord`), and any other
  Zero refuses, still a `JoinDesync`. The poses above were not run again;
  the question stands.

## Read 2026-12-26 (nothing run)

- The names above have moved: `ring_winding_order`, `pinch_ray_refusal` and `DEGENERATE_RING_WINDING` are no longer in `topo/src`. The reading is `ring_run_turn` in `boolean/join.rs`.
- A cylinder wall that is unrolled goes through `IslandClosing::Wall` to `flat_run_turn`, which has no `JoinDesync` for a Zero: a turn it does not read hands on the loop reader's own report. The desync ("a ring run's area reads as nothing…") is left on the `Quadric` and `Carried` arms.
- So the 1e-12 rows of the table can only still end that way if the brick's run reaches the `Carried` arm (a chord carried on the wall). Which arm it takes was not traced.
- Next step: re-run the h = 1e-8 and 1e-6 poses and name the arm. The table's refusals are of code that is gone.
