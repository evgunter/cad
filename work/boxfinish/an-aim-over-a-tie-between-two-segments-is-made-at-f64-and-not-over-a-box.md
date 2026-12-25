---
id: an-aim-over-a-tie-between-two-segments-is-made-at-f64-and-not-over-a-box
kind: issue
title: An aim over a tie between two boundary segments is made at f64 and not over a box, so the two records part
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`topo/src/census/depth_gap.rs:418-428` (`toward`) aims a direction from an axis at the nearer of the other face's boundary
segments. It keeps one of each two offsets by `select_le_zero`, component by component. Where two segments are equally near,
`f64` keeps one of them by the last place of a rounding. Over a box the select answers the hull of both. The two seams of a
round wall stand opposite each other about the axis of a coaxial one, so the hull holds zero, has no direction, and is dropped.

The records then differ inside `toward`, with nothing undecided: `f64` leaves a `DepthGapRead::Toward` and the box none.
Measured on opposite segments at both scalars (main d62e6b56e91).

**No drive that was made is refused by it.** Two equal discs stacked and assembled, under a union with a block that turns, on
that main at ε 1e-9: each certifies in one leaf, mass 1.0, with the discs coaxial and the block over ±0.01 rad and over
±1e-4 rad, and with the axes 1 mm apart over ±0.01 rad. How many directions a pair is read along no longer reaches the
record, since they are one question (`separating::parted_by`).

It would be a blocker where the `Toward` answer itself reached the record of a certified drive.

## The cure, written and not merged

On `boxfinish/an-aim-over-a-tie-keeps-the-first-segment`: the pick is `k_stats::steer_at` on the run's band, under a ledger
row of its own, a tie keeps the first segment at every scalar, and the segment's offset is carried whole. Its unit row
(`a_tie_between_segments_aims_at_the_first_at_every_scalar`) is red on main and green there at ε 1e-6, 1e-9 and 1.37e-12.
Not measured: at `f64`, how many aims move over the suites, and whether any pair loses its clear by it. topo's and
editor-core's fast suites pass with it at 1e-9.

`nearest_offset` in the same file clamps a place along one segment and mixes no two segments. `across` picks nothing.
