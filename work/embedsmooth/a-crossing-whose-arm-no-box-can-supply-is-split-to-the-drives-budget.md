---
id: a-crossing-whose-arm-no-box-can-supply-is-split-to-the-drives-budget
kind: issue
title: A crossing whose arm no box can supply is logged as one a narrower box may decide, so a drive splits to its budget at a pole
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of PR 10275, by reading. No drive over such a document
has been run.

## What

The contact reader levers a crossing over the faces' arm along the edge.
Where the arm is refused, `contact::factor_margin` answers with
`dihedral_side::unread`: an escalation with an invalid margin and
`terminal_sliver: false`. A drive reads that flag alone and takes it as a
reading that a narrower box may decide, so it splits the leaf.

At a pole no box helps. The refusal comes from the chart: a cell that holds
the pole has no bounded curvature (`ChartArmRefusal::Unbounded`), at a point
as over a box. The drive then splits to its budget and refuses the region on
the budget, and never names the pole.

**The pose.** A loft with a pinned corner, driven over a box on a parameter
that its loft does not read. `sweep`'s `pinned_corners_build` has the
bodies, and their unread pieces are measured in
`an-edges-chart-arm-is-bounded-over-whole-knot-spans-so-a-wide-or-polar-span-gives-none`.

## The likely shape

The refusal says which it is. An arm refused by the chart at the lane's
nominal point is refused at every box around it, so its escalation is
terminal. One refused only because the box is wide is not. A reading of the
crease up to the pole would remove the refusal itself, which is the row above.

## Its neighbours

- `certread/a-gate-rejection-of-a-decided-enclosure-bisects-to-budget`: the
  same flag on a gate's rejection of a decided enclosure.
- The crossing's own case of that one (one sign in band at every member, the
  other decided against) was cured in PR 10275
  (`contact::tests::a_crossing_in_band_is_terminal_at_either_sign`).

**Fewer poles refuse now** (2026-12-24): one on a wall ruled along its
collapsed side bounds its curvature (`PatchCell::divided`). That reading
asks for control points that are exact points, so over a box that moves
them the pole refuses as before, and there a narrower box does help once it
is a point. An apex refuses at a point as well. The flag is unchanged, and
this row stands.
