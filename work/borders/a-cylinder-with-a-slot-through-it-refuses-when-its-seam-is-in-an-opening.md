---
id: a-cylinder-with-a-slot-through-it-refuses-when-its-seam-is-in-an-opening
kind: issue
title: A cylinder or a pipe with a slot cut straight through it refuses when its seam falls in one of the openings
status: closed
priority: P0
cost: M
opened: 2026-12-25
closed: 2026-12-25
pr: 11206
---

## What a user meets

A cylinder of radius 1 and height 2 made as one full revolve, less a slab
that goes right through it (x -2 to 2, z -0.2 to 0.15 across, height 0.7 to
1.3). It builds or not by where the revolve's seam stands. With the seam in
either opening the subtract refuses:

> the operands' sections could not be joined: which piece of a face being
> divided holds one of its hole loops cannot be decided: every vertex of the
> loop lies on the piece's boundary, or no reading of it settles. Recourse:
> move the geometry

(`JoinError::RingHomingAmbiguous`, `crates/topo/src/chord_join.rs`.) Moving
the geometry is no recourse: the seam is no part of what the user drew.

P0: a cut through a pipe or a cup is a normal verb on normal geometry. A
revolve puts its seam in its sketch plane, so what is drawn as a half
section and turned refuses a slot through its walls along the plane that it
was drawn in. Radius 1, height 2, bore 0.55, slot 0.4 wide, through both
sides, by the default recipes, through Python and not in the window:

| Made as | Slot along the sketch plane | Slot across it |
|---|---|---|
| Pipe, revolved | refuses, at every width from 0.1 to 1 and off centre too | builds |
| Cup, revolved | refuses (one width tried) | not tried |
| Rod, revolved, the seam in the slot's middle | builds | builds |
| Stepped shaft, revolved, the same | builds | not tried |
| Rod, revolved, the seam 4 degrees off the middle | refuses in one placement, builds at offsets the other way | |
| Rod or pipe, extruded from circles | builds | builds |

## Measured

`f64`, the default ε, through Python, alike on `61e3382bf6` and on
`d5f57c120d` (`borders/ring-through-a-wall`). Angles are the seam's, in
degrees from the middle of one opening.

| Shape | Seam | |
|---|---|---|
| Solid, slab through | -3, 1, 4, 8 | refuses |
| Solid, slab through, open at the top | 4 | builds |
| Pipe, bore 0.55, window through both walls | 0, 4, 180 | refuses |
| The same | 12, 90 | builds |
| The same, bore 0.05, 0.3, 0.8, 0.95 | 4 | refuses |
| Pipe united with the beam, or intersected with it | 4 | refuses |
| Pipe, a round bore of 0.2 through both walls | 4 | builds |
| Pipe, two windows: the one on the seam first | 4 | builds |
| Pipe, two windows: the one on the seam second | 4 | refuses |
| The same, the second window through the outer wall alone | 4 | builds |
| Solid, a pocket on each side, the one on the seam second | 4 | builds |
| Rod extruded from a circle (two arcs) and drilled, window on its seams | | builds |

The windows' heights do not matter: they were shifted by 0.001 to 0.7, and
made taller and shorter.

So it takes a wall that has a hole away from its seam, and a cut across the
seam through that wall. Found under `n2 rnd_120`, a random scene of PR
10527's poses, where it looked like a dependence on member order.

## The cause

`path_ring_side` (`crates/topo/src/chord_join.rs`) ran a path from the
hole's loop to a point known to be off the new piece, and took those points
from the boundary of the piece that was left. With the seam in the opening
the new piece is the whole rest of the wall and the piece left is half the
opening, so its whole boundary lies on the new piece's and no such point
exists. PR 11206 reads the new piece's own boundary instead.

`work/orbit/a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune.md`
is another fault: there the face is divided at a place that asks no reading.

## Done when

Every row of the table builds, with one volume for one shape wherever the
seam stands, in each member order.

## A ball does it too (BOXFINISH, 2026-12-25)

At `f64`, main `dd5bc9d18e`, from Rust: a ball of radius 1 (a half disc revolved about y) and a square tube,
0.4 outside and 0.2 inside, right through it along x, its middle 0.3 up the ball's pole axis. All three of −,
∩ and ∪ refuse with `RingHomingAmbiguous`. With the tube through the ball's centre they build, and with it
0.3 off the plane of the seam. The tube lies in the seam's plane where it refuses, so the seam falls in
an opening. That this is one fault with the cylinder's is inferred from the refusal and the seam.

## Done

PR 11206. Rows: `crates/sweep/tests/a_wall_drilled_through_its_seam.rs`.
