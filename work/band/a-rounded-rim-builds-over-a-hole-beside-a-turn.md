---
id: a-rounded-rim-builds-over-a-hole-beside-a-turn
kind: issue
title: Rounding a rim whose arcs meet at a corner can build over a hole that ends in what the fillet takes, and the wrong body passes in silence
status: closed
opened: 2026-12-25
closed: 2026-12-25
branch: band/round-rim-corner-carve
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

## It was on main, and at straight corners too

Run on main's reach on 2026-12-25: random outlines of 3 to 6 sides, straight
and round, both verbs, holes 2 mm wide, about half of them ending near the
edge of what goes. Of 3,600 holes 29 built a wrong body in silence. One of
them stands at a corner of two straight sides that points in: there each
band's window ended at the other wall's plane, before PR 11084 as after it. A
bit of material floating over a pocket's floor or at a boss's foot was built
over too.

## Closed

Each band's own reach ends at its edge's own end, and what the two take beside
the vertex past both ends, which only a corner that points in has, is one
region: under the shared face, short of both trims, outside both bands, within
the ball that holds their seam (`reach::turn_reach`; the crate README, "The
band's reach"). Its docs say why nothing else goes. The other wall's carrier
bounds a band beside a round rim only near the vertex of a corner that points
out (`reach::walls_near`). Rows:
`crates/sweep/tests/band_turn_bits.rs`, both poses above among them.

**Straight sides too, far from any corner.** A 2 by 2 plate with an arched top
and one clipped corner, chamfered at 0.08 over a blind hole at (1.97, 0.45)
ending 0.01 under the face, built wrong: the arch's circle cut the side's
reach. The review found it.
