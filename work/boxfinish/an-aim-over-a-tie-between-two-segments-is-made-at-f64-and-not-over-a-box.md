---
id: an-aim-over-a-tie-between-two-segments-is-made-at-f64-and-not-over-a-box
kind: issue
title: An aim over a tie between two boundary segments is made at f64 and not over a box, so the two records part
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
pr: 11231
---

`toward` (`topo/src/census/depth_gap.rs`) aimed a direction from an axis at the nearer of the other face's boundary
segments. It kept one of each two offsets by `select_le_zero`, component by component. Where two segments are equally near,
`f64` kept one of them by the last place of a rounding. Over a box the select answered the hull of both. The two seams of a
round wall stand opposite each other about the axis of a coaxial one, so the hull held zero, had no direction, and was dropped.

The records then differed inside `toward`, with nothing undecided: `f64` left a `DepthGapRead::Toward` and the box none.
Measured on opposite segments at both scalars (main d62e6b56e91).

**It refuses a drive once an assembly keeps its record at its own node.** On main the assembly's checks run where the box's
body is taken, and no drive that was made there is refused by it. With the sweep-leaf switch deleted, the tour's chain (a pin
in a ring) parts at its assembly: `f64` leaves a `Toward` where the box leaves none, with nothing undecided, so no width
certifies (`demos/tour`, `lanes_at_the_nominal`).

A pair of round parts stacked end to end is no witness of it: they are read apart along their axis before an aim is made.

## The cure

The pick is `k_stats::steer_at` on the run's band (ledger row F91): a tie keeps the first segment at every scalar, and the
segment's offset is carried whole. A member may take another segment than its box kept, so the `Toward` on the record is
asked of all the distances as one question, which holds of the member's own nearest whichever it is.

`nearest_offset` in the same file clamps a place along one segment and mixes no two segments. `across` picks nothing.
