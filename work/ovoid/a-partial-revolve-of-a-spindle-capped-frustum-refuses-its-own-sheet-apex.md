---
id: a-partial-revolve-of-a-spindle-capped-frustum-refuses-its-own-sheet-apex
kind: issue
title: A frustum capped by a spindle sheet, revolved through a part turn, is refused at home: SheetApexReached, the cap loop's walk through the sheet chart unread
status: open
opened: 2026-12-05
---


Found by BOXFINISH's spindle-turn lane (branch `boxfinish/spindle-turn`),
measured on main `533ea02208` at ε = 1e-9 and 1e-6.

## Measured

The profile is `[(0, −100), (300, −100), (200, 200) bulge 0.8·tan(π/8),
(0, 320)]`: a frustum whose cap is an arc on a spindle sheet, meeting the
axis at `(0, 320)`. Revolved about the sketch `y` axis
(`sweep::test_support::try_revolved_about_y_at`):

| revolution | result |
|---|---|
| `Full` | finished |
| `Partial(π)` | finished |
| `Partial(1.1)`, `Partial(3.0)` | `NotFinished [SheetApexReached { face: 3v1, point: SheetApexDown }]` |
| `Partial(−2.3)` | `NotFinished [SheetApexReached { face: 5v1, point: SheetApexDown }]` |

So the revolve door refuses its own output, at home, with no motion.

## The reading

The finding is raised by the chart-singularity arm of tier 3's check 6
(`topo::validate`, the flattened-face loop, `SheetApexReached` raised
where `holds` errs). The lower apex is not on the cap. The cap reaches
the axis only at the upper apex, a vertex. Neither boundary placement
nor the point door places the lower apex, so its side falls to
`geom_brep::chart_singularity::holds`. That returns
`Unread::Loop { loop: 0 }`: `walk_loop` gives no walk of the cap's
outer loop through the sheet's chart (`left_holds`). It says why only
as one of three things: a sample with no chart point away from every
singular point, a step not certified under an eighth of a turn, or more
than one winding. Which of the three it is here is unmeasured. The loop
runs through the upper apex at a vertex.

## History

At main `a3d5ce89c1` (2026-11-22) these partial revolves finish. At
`1abeb839d6` (2026-11-26, the parent of PR 7414's merge) they refuse as
above. Nothing between those two commits was bisected.

## What closes it

The lower apex of a part-turn cap is shown outside the face. Either
`walk_loop` walks a loop through the other apex, or the reading is
refused with a typed `ChartSingularityUndecided` that names why. Then
the partial revolves of this profile finish or refuse truthfully. A row
pins them (`a_finished_revolved_body_moved_rigidly_stays_finished`
reads them today as having no subject).
