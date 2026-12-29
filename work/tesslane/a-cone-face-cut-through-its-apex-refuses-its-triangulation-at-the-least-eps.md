---
id: a-cone-face-cut-through-its-apex-refuses-its-triangulation-at-the-least-eps
kind: issue
title: A cone's face cut through its apex by a second cone refuses its triangulation at the least ε, a point of the mesher's landing on a vertex
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart` (PR 10689), at `1ccba5b9f9b`,
which has main `0ca6da2425f`. Before that PR no body here meshes, at any ε.

`K` is a cone of base radius 1 and height 2 about `y`, its apex at `(0, 2, 0)`.
The other is `K` turned by `ang` about `(0.3, 0.2, 1)` and moved so that its
side's point at height 1 and azimuth `az` stands on `K`'s apex
(`a_cone_whose_side_holds_the_apex`,
`crates/sweep/tests/a_cone_with_a_ball_or_a_cone_in_every_order.rs`, has
`az = 0.4`, `ang = 2`). At ε 1.37e-12:

| az | ang | refuses, `Triangulation` | meshes |
|---|---|---|---|
| 0.4 | 2 | `K ∪ other`, `other ∪ K`, `other ∖ K` | the other three |
| 0.4 | 1.8 | `other ∪ K`, `other ∖ K` | the other four |
| 0.3 | 2 | none | all six |

Each refuses at δ 5e-3 and 2e-3 and meshes at 1e-2. All that build at 1e-9
and 1e-6 mesh at all three δ, and so does `az = 0.5`, `ang = 2.1` at 1e-9 (it
does not build at the other two ε).

**Where**, traced with a print: every one is the check in
`insert_points` (`crates/mesh/src/trimmed.rs`, "A point of the mesher's at an
existing vertex"). A point that the lattice, a fold or a correction adds has
the same place in the triangulation as another. Which of the three adds it,
and whether it is by the apex, is not looked into.

The row's own pose meshed at 1.37e-12 with main `f85cb4ad941` (2026-12-26)
merged. What moved it since is not bisected. PR 11224, which fits a section's
spline on fewer spans, is a guess.

## Done when

The table's bodies mesh. `UNMESHED_AT_THE_LEAST` in that file lists the first
line's three, and the row goes red when one of them meshes.
