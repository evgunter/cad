---
id: a-rounded-rim-builds-over-a-hole-beside-a-turn
kind: issue
title: Rounding a rim whose arcs meet at a corner can build over a hole that ends in what the fillet takes, and the wrong body passes in silence
status: open
opened: 2026-12-25
priority: P0
cost: M
---


**A wrong body, in silence.** Found by the review of PR 11184, with the top's
rim alone and no patch. By reading it is on main since PR 11084 (`runs_past`,
`crates/sweep/src/blend/`); it was run on PR 11184's head, and not on main yet.

Two of 157 bodies that were built with a hole near a corner of the rim pass
`validate_geometric`, although the end of a blind hole stands outside the
rounded solid. The plate is 1 high, all of the top's rim is filleted, and a
2 mm square blind hole goes up from z = -0.5. Vertices are (x, y; bulge of the
side that follows):

- `(0.902123,0.133136; 0.12939) (0.071635,1.096969; 0) (-0.3812,0.793429;
  -0.42301) (-0.790093,0.339192; 0.640241) (-0.529609,-0.811652; 0)`, radius
  0.137803, hole at `(-0.749707, 0.314839)` up to z = 0.958659.
- `(0.050983,1.524097; 0) (-1.443336,-0.233646; -0.101002)
  (-0.77865,-1.284503; -0.157721) (0.642273,-1.324278; 1.17785)`, radius 0.56,
  hole at `(-0.235286, -0.885586)` up to z = 0.972.

**The cause, by reading.** The screen that refuses a hole in what a blend takes
bounds a round rim's reach by the other wall's side at a corner. Where two
bands pass each other that bound is too tight. PR 11084 lifts it in some poses,
and not in these. PR 11184's draft has the same hole beside a patch.

**What is wanted** is one statement of what a round rim's band takes at each of
its ends, whatever the corner is, with the bound derived from it.

Probes: `analysis/review/round-corner-patch/` at `776d4907ba7`.
