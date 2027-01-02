---
id: main-red-six-slow-rows-at-the-least-eps-at-e8d662c96e
kind: issue
title: Main red (slow set, the least ε): five rows of a rod crossing a cone's side, and bisector_nodes' seam near a node, at e8d662c96e
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## Finding

Run on main `e8d662c96e` at the least ε (`1.37e-12`, `.config/least-eps`), release profile, `sweep` alone, by the rim unit (`oneround/rim-near-a-node`), which reads the same six messages on its own head. All are in the slow set.

In `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`:

| Row | What it reads |
|---|---|
| `a_moved_rod_crossing_a_moved_cones_side_builds_in_every_order` | `K first, ∪` builds, where `escalates_at_the_finest` pins the ruling tangency in band |
| `a_moved_turned_rod_crossing_a_moved_cones_side_builds_in_every_order` | the same |
| `a_rod_near_the_generator_builds_in_every_order` | `K first, ∪` escalates at `RulingRead::CutStraddle` (enclosure `−3.87e-11` to `3.26e-11`), where the ruling tangency is pinned |
| `a_rod_crossing_a_cones_side_builds_in_every_order` | `K first, ∩` builds at the oracle's volume to `6.4e-8`, inside the oracle's own `1.7e-7`, and 178 of 313 points are not answered: `EdgeCarrierUnsupported { Uncrossable { carrier: Spline } }` |
| `a_rod_turned_in_the_tangent_plane_builds_in_every_order` | the same, 167 of 297 points |

**Main has since changed the first three rows** (PR 10718, `392f83c7d7`): the two moved rods stand down at the least ε, and the rod near the generator is pinned to `CutStraddle`. They were not run again here at that ε, so what is left to look at is the last two of the table and `bisector_nodes`' row.

The first three pins, as they were at `e8d662c96e`, were measured at `1e-12`, before the least ε moved (PR 9580). Whether that move is what turned any of the five was not checked: no earlier main was run.

In `crates/sweep/tests/bisector_nodes.rs`, `a_seam_near_a_node_answers_alike_in_either_operand_order`: at `θ = 0.2`, `A` off 0 zero and `B` off 1 zero, `∪` refuses `CurvedPierceUnsupported` one way and `Containment` the other. One zero is an edge of the band, where the two orders' `f64` readings of one distance can land on either side; that this is the cause here is not traced.

Not run on main: the file's two narrow-cone rows, which on the unit's head had each run over 36 minutes at this ε when the run was stopped.

## Reproduce

`CAD_TOLERANCE_EPS=$(cat .config/least-eps) cargo nextest run --cargo-profile release -p sweep --ignore-default-filter --no-fail-fast -E 'test(a_rod_crossing_a_cones_side) or test(a_seam_near_a_node_answers_alike)'`

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, `a_rod_crossing_a_cones_side_builds_in_every_order`
and `a_rod_turned_in_the_tangent_plane_builds_in_every_order` stop earlier and
on a defect, at their first boolean, `K first, ∪` (the rod along z; the rod at 0.6):
`JoinDesync { what: "a marched arc's end names another ray than its tube's last box's sector" }`.
Two siblings in the file are pinned on the same words
(`work/lathe/the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall.md`,
`work/sect/the-rod-by-a-cones-base-rim-desyncs-its-join-at-the-least-eps-since-fitted-spans.md`).
Not traced. `bisector_nodes`' row reads as in the finding.
