---
id: a-thin-loop-whose-corners-keep-their-order-refuses-as-if-they-passed
kind: issue
title: A drilled rod whose loop's corners keep their order still refuses at some poses, in words that are false
status: review
opened: 2026-12-26
priority: P1
cost: M
pr: 12102
branch: shell/thin-loops
---

Found by the review of PR 11538, which made most rods with a slanted hole
shell. These refuse though no seam passes another on the loop, so the body
exists and the refusal's sentence is false. None builds a wrong body.

Lengths are in mm and angles in rad. Each is a run of radius 10 less a
through hole of radius `r`, its axis `off` from the run's, walls inset by `t`.
A hole or a run with `n` seams has them evenly round it, the first at the
angle given. The refusals are as they read on PR 11538's head ac7a8404a0, which
marches a pair's section once for all its edges; the review measured an earlier
head, where some differed.

**1. The loop's tip stands outside the ball, between two corners inside it.**
`replace_face::past_its_reading` asks of the corners alone. The whole loop is
marched, over a ball that holds every edge's, and the edge then leaves its own
(`replace_face::inside_its_reading`): `MovedEdgeOffRegion`, "There is no way
through yet". Where the march is cut open at the tip, the edge reads backward
and refuses `MovedCornersPass`.

- 20°, `r` 1, `t` **0.1**, two hole seams from 0.296, three run seams from 0:
  `MovedEdgeOffRegion` at 8 of 10 poses that the whole body was turned to; it
  shells at 2.
- 20.8°, `r` 3, `off` −1, `t` **0.2**, two hole seams from 0.25, one run seam at
  0.227: the same.
- 18°, `r` 1.5, `t` 2.5, two hole seams from 2.002 and two run seams from 1.015:
  `MovedCornersPass`.

**2. The old middle's nearest foot is on the loop's other side.**
`replace_face::on_its_turn` tells an edge's own arc by that foot, finds it
outside the right arc, and leaves the ends as they were: `MovedCornersPass`.

- 39.3°, `r` 1, `off` 5.3, `t` 1.129, three hole seams from 1.724, run seam
  −1.022. The seams are 2.09 apart at the closest.
- 39.7°, `r` 1, `off` 5.93, `t` 1.5, three hole seams and two run seams from 0.
- 26.8°, `r` 0.7, `off` 1, `t` 1, three hole seams from 0 and three run seams
  from −1.59, opened.

**3. A corner's foot is sought up to the turn's end and not past it.**
`replace_face::read_ends` starts at the old end's parameter. Where a loop's
parameter starts is the march's choice, so which poses meet this moves with it.
The review met it at 30.6°, `r` 1.5, `t` 2.5, two seams each from 0
(`VertexDisagreement`, 0.54 mm; the foot stood at 1.00645 of the turn). That
body now shells, and so do 157 like it from 20° to 60°, so no pose is known to
show it, and the search is as it was.

**4. The section is lost** (`SectionVerdict::NoBranch`, "the moved surface no
longer meets the neighbour there. There is no way through yet"). The cause is
not traced.

- 48.65°, `r` 2, `t` 2.5, two hole seams from −1.05 and two run seams from
  −3.07, 0.68 apart at the closest.
- 54.2°, `r` 1, `t` 1.5, two hole seams from −0.47 and two run seams from 0.031.
- A tapered hole at 37°, `r` 1.5 where the axes cross and growing by 0.015 a
  mm, `t` 2, three run seams from 1.154. Its seams' order was checked without
  the taper.

**5. Two edges place one corner 14.8 mm apart** (`VertexDisagreement`), not
traced: 57.3°, `r` 1, `off` 0.5, `t` 2.5, one hole seam at 0.83 and two run seams
from 0.011, 0.95 apart. The review met it as cause 4.

Where the seams do pass, the verdict of cause 4 is right to refuse and has the
wrong words:
`work/shell/a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through.md`.

## Done when

Each pose above shells to its closed volume and passes tier 3, with one row a
cause (for the third, a unit row that starts a loop beside the foot), and a
loop whose seams do pass still refuses.

## What mended each

1. The edge is read again over a ball that holds its own points
   (`replace_face::over_a_wider_ball`).
2. A loop's arcs are told by the order of its corners where three or more are
   known, and otherwise by where on the loop its walls face as they did at the
   old middles (`replace_face::on_its_turn`).
3. Nothing: no pose shows it, and neither did 2,300 readings of thin loops
   whose corners stand at, just before and just after the place where the
   parameter starts. `replace_face::net_about` opens a loop half a turn from the
   foot it seeks from, and a unit row now holds it to that
   (`a_corner_just_past_its_loops_start_is_found`).
4. The section's component was picked by its tangent at the foot nearest the
   old point. By a loop's tip that foot is on the flank, so the right loop was
   passed over, and the one at the run's far side taken where the ball held it.
   The direction there is no longer asked: the component shown nearest over its
   whole run is taken (`offset_derive::continuing_at`).
5. The same as 4: the edge was put on the far side's loop.

Loops that a ball cuts open still refuse, at other poses than these:
`work/shell/a-moved-loop-that-its-ball-cut-open-refuses-as-if-its-corners-passed.md`.
