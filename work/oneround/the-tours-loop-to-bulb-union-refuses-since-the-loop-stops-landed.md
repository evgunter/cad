---
id: the-tours-loop-to-bulb-union-refuses-since-the-loop-stops-landed
kind: issue
title: The tour's wall 3 (join the loop to the bulb) refuses SplineCrossingUnsettled since PR 9446 landed
status: closed
opened: 2026-12-19
priority: P0
cost: M
closed: 2026-12-19
---


**Main is red** in `demos/tour`'s scene walk at ε 1e-12
(`eps_regression::tour_runs_green_at_eps_1e_12`) and at the least ε
(`tour_runs_green_at_the_least_eps`). Wall 3, "join the loop to the bulb
(annular mate)", a union, now refuses
`SplineCrossingUnsettled { operand: A, edge: EdgeKey(14v1), face: FaceKey(3v3), face_of: B, why: Floor }`
in place of the `GermFrameUnsupported` it pins, and the walk panics at
`demos/tour/src/walls.rs:85` ("the wall MOVED"). The refusal comes from the
spline-face crossing reader, whose end seeds go through
`spline_face::end_state`, which PR 9446 moved onto the door's `foot`.

Wall 2's line in the log ("REFUSED TYPED … UnsupportedChain") is the
refusal wall 2 pins, the same before and after PR 9446; this file first
named it as the failure by mistake (corrected 2026-12-19 by the loop-stops
lane's reading of the hosted jobs 155680121193 and 155681505290).

**Bisected locally** (release `ci-tour` profile, the hosted command):
- `origin/main` @ `02e8b146d2` refuses after 252 s;
- `09d0cba2895^1` (main just before PR 9446, the loop-stops unit, merged)
  passes in 1304 s.

The only other merges in that window are PR 9578 (one documentation file)
and PR 9600 (eight lines of a topo roster). So the cause is PR 9446
(`the-projectors-the-refinement-loop-and-the-tube-ladder-stop-on-their-own-progress`),
which changed how geom's projectors and refinement loop stop. Seen hosted on
PR 7948 @ `453f6e59d7` and PR 9580 @ `6f69955100`, both of which carry main.

**Coverage gap.** PR 9446's own runs recorded both demos tour-walk jobs
as `skipped` (head `5144893c08`), so the change merged without the walk
running. Why the change filter skipped them for a diff into geom,
geom-brep and topo is the second half of this issue.

**Owed:** the loop-stops lane finds which stop moved wall 3's crossing
reading (`end_state` on the door's `foot` first), and fixes it on a branch off main (the tour authors this union as
geometry a user writes naturally, so a new refusal here is not an acceptable
refusing class under PR 8299's word).
It also says why the filter skipped the walk.

## Closed

PR 9604 (`oneround/tour-fillet-stop`) merged to main on 2026-12-19 (`b0abcb38a7`), at head `55092f038c`. A spline end's sector is now read on every chart edge, nearest first, so a foot at the chart corner, one float inside, clears on its rim edge. The tour walk passes at 1e-12 (local, 1,707 s). At the least ε (1.37e-12) the bottle passes, and the walk then stops at lily wall 8, where the build before PR 9446 also stops; that stop is not this row's. The pinned row is `sector_rows::an_end_at_a_corner_of_the_chart_is_cleared_on_its_rim_edge` (mutant `sector-nearest-edge-only`). The skipped walk on PR 9446 is filed as `work/vigil/a-kernel-diff-the-tour-depends-on-skips-the-tour-walk.md`.
