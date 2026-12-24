---
id: a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local
kind: issue
title: present_curved types a cell Structural where one column axis reads no graph at any depth and the other is only unread at this depth, so a wall/parallel run whose u column a smaller cell reads reads stuck
status: closed
opened: 2026-12-02
closed: 2026-12-24
priority: P2
cost: E
---


## Finding

Found by `embedchart/torus-wall-corner`. `present_curved` tries both
column axes. A column whose graph returns `Structural` sets the
cell's type to `Structural`. A column that returns `Local` (a smaller
cell may read it) leaves the type as it was. So where one axis is
`Structural` and the other `Local`, the cell is typed `Structural`:
no reading at any depth. But the `Local` axis may read it smaller.

A wall/parallel run through a corner (the wall read as a curve,
`Reading::Wall`'s fallback, `run_from_line`) is no graph over `v` at
any depth: a parallel does not advance in `v`, so `line_onward`
returns `Structural` there every time. It is read over `u`. Every cell
where the `u` column is not read at that depth is then typed
`Structural`. On the measure branch (`TMP_TWC`) the `v` column prints
`graph-run column=V leaves=Reflex` thousands of times per witness. The
pairs that end `split:unpresented Torus:Structural@<present_curved's
column loop>` (the donuts 8, the chord 1, the reflex tests 4–8 each)
are this typing, not a corner unread at every depth.

`departure`'s both-stuck return reads `Structural` on both sides, and
EMBED's `embed/stuck-typing` (PR 7974) changes what it does. The fix
here is the column loop's join: `Local` wins over `Structural` where
the other axis may yet read. Whether that is right for a harmonic
curve too (where the rule is older) is EMBED's to say alongside 7974.

## 2026-12-03: a reflex wall corner with a short parallel (review B, NOTE-5)

Review B of PR 8053 (at `d9a75f535e`, before main's merge) found the
reflex `wall_corner(du, false, 1.0)` of `presentation_rows` refusing
`Structural` for a short parallel (`du` 0.005, 0.02, 0.1, either edge
shared) where the `u` column is only `Local`: this row's typing, on a
unit fixture.

Re-measured on `embedchart/torus-wall-corner` after it merged main
(PR 7974 in): the same six cells now refuse `Local`, and `du = 0.5`
reads the run. `present_curved`'s column loop now joins
`(Structural, Structural)` by `Stuck::meet` and anything else to
`Local`, which is the join this row asks for. What is left is to
confirm it on the witnesses' census (the donuts 8, the chord 1, the
reflex tests' 4–8 each) and close the row.

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

CHANGED. Re-measured through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`, `f64`:

| witness | before (2026-12-02) | now |
|---|---|---|
| `germ_plane_torus_spiric::the_donuts_spiric_poses_build_their_true_bodies` | 67 E / 42 R (8 at this typing) | 103 E / 6 R |
| `germ_torus_doors::a_chord_across_the_hole_is_pierced_not_passed` | 2 E / 1 R (the 1 at this typing) | 3 E / 0 R |
| the six `a_torus_wall_corner_against_its_cutting_plane::*` tests | refusing | 0 R at both scalars (99 asks) |

All 6 donut refusals are `Uncertified { Departure }` across an edge:
4 on `4v1` × `5v5` across `3v1`, and 2 on `8v5` × `12v3` across `1v3`.
They are not stamped, so whether any of them is this row's column typing
is not known.

## Closed (2026-12-24, tracker clean-up): fixed

`present_curved_as` (`crates/topo/src/injective.rs`) now types a cell stuck only where both columns answer `Structural`, at the common part of their loci (`Stuck::meet`). One column `Structural` and the other `Local` is `Local`, which is what this row asked for.
