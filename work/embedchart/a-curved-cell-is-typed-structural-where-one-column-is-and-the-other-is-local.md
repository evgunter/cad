---
id: a-curved-cell-is-typed-structural-where-one-column-is-and-the-other-is-local
kind: issue
title: present_curved types a cell Structural where one column axis reads no graph at any depth and the other is only unread at this depth, so a wall/parallel run whose u column a smaller cell reads reads stuck
status: open
opened: 2026-12-02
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
