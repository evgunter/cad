---
id: a-spheroids-lattice-is-finer-than-its-own-bound-asks
kind: issue
title: A spheroid's lattice is finer than its own bound asks: it is sized for cells that it does not lay, and its rows are uniform
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`sizing::spheroid_grid_steps` (`crates/mesh/src/sizing.rs`) sizes a face
within its bound, and three things make its lattice finer than the bound
asks. `[mesh.sizing]` (`crates/mesh/README.md`) marks this *Not yet*. All
three were found by the review of PR 11524.

**1. The bound is held for a cell centred on each end of the face's
latitudes.** The outermost cell of a lattice is centred half a row inside.
At a prolate pole the bound's scale falls fast away from the end, so the
lane pays for a cell that it never lays. Against the best uniform lattice
that stays within δ by the true distance:

| Radii a, c | Face | δ | Lane, columns × rows | Triangles | Best uniform | Triangles | Ratio |
|---|---|---|---|---|---|---|---|
| 1, 100 | ball | 0.1 | 8 × 36 | 560 | 9 × 9 | 144 | 3.9 |
| 1, 100 | ball | 0.01 | 23 × 112 | 5106 | 23 × 73 | 3312 | 1.5 |
| 10, 1 | ball | 0.1 | 32 × 16 | 960 | 29 × 10 | 522 | 1.8 |
| 10, 1 | ball | 0.03 | 58 × 29 | 3248 | 59 × 24 | 2714 | 1.2 |
| 1, 10 | half ball | 0.1 | 8 × 6 | 88 | 9 × 4 | 63 | 1.4 |

It goes to nothing as δ does.

**2. The rows are uniform**, as a sphere's are, where a prolate pole asks
rows closer than the equator does. This does not go with δ. On a 10:1
prolate ball, graded rows would save an estimated 1.6 times; that is a
sum over the bound and no lattice was built.

**3. A column step past the angular cap leaves room that the rows are not
given** (`sizing::turn_step`, after the steps are solved). A round cap from
latitude 0.9 to the pole at δ 0.1 of the radius takes 8 × 2 cells, 24
triangles, where 8 × 1, 8 triangles, meets the bound at both ends. The
sphere's lane has the same shape.

**A short way to the first.** Solve the steps twice, the second time on the
window drawn in at each end by half the row that the first solve gives,
counted. Where the rows of the second are no closer than those, every whole
cell of the lattice is centred in the drawn-in window, and the proof holds
as it stands. Two things have to be shown. The second solve can trade
closer rows for wider columns, and must then not be taken. And a triangle
at a trim is no whole cell: its box can be lower than a row and centred
nearer the end. Its meridian part is then less, and whether by enough is
open. The certificate catches it either way, at a correction's cost.
