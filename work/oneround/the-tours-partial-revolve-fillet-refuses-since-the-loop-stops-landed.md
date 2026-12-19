---
id: the-tours-partial-revolve-fillet-refuses-since-the-loop-stops-landed
kind: issue
title: The tour's wall-2 fillet on a partial revolve refuses UnsupportedChain since PR 9446 landed
status: open
opened: 2026-12-19
priority: P0
cost: M
---


**Main is red** in `demos/tour`'s scene walk at ε 1e-12
(`eps_regression::tour_runs_green_at_eps_1e_12`) and at the least ε
(`tour_runs_green_at_the_least_eps`). Wall 2, "fillet the neck→flare corner
on a partial revolve (open rim) at the radius the band authors for that
wall", now refuses typed:
`BlendRefusal { verb: Fillet, error: UnsupportedChain { edge: EdgeKey(20v1), detail: "an open chain link is not plane–plane, ruled, or a band of revolution b…" } }`
(`demos/tour/tests/eps_regression.rs:84`, `demos/tour/src/walls.rs:85`). At the least ε, wall 3 (the annular mate)
also refuses with a different refusal from the one it pins (`SplineCrossingUnsettled … why: Floor`).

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

**Owed:** the loop-stops lane finds which stop changed the band-of-revolution
reading on that chain link, and fixes it on a branch off main (the tour authors this fillet as
geometry a user writes naturally, so a new refusal here is not an acceptable
refusing class under PR 8299's word).
It also says why the filter skipped the walk.
