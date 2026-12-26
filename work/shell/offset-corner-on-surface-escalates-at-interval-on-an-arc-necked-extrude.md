---
id: offset-corner-on-surface-escalates-at-interval-on-an-arc-necked-extrude
kind: issue
title: The general offset door refuses offset_corner_on_surface at Interval on an extruded profile with arc necks (bulge), so a curved twin of the OFF-D dumbbell cannot be shelled at certifying scalars
status: open
opened: 2026-10-30
priority: P2
cost: M
---


## Finding

Found by CLEAR's SHELL-4 lane (`clear/shell4` at `623daf636b`, WIP test
module `shell_cavity_embedded`). Filed by the CLEAR orchestrator.

SHELL-4 needs a curved twin of the OFF-D dumbbell: an extruded profile
whose neck is arcs (`bulge_loop`), shelled at a `t` whose walls cross.
At `Interval`, every variant tried refuses in the general offset door
before the cavity gate is reached: six bulge/`t` pairs, including a thin
wall at bulge 0.2, `t = 0.05`. Each fails as
`Face { Escalated offset_corner_on_surface }`, with enclosures of about
4–5e-6. At `f64`, bulge 0.2 / `t = 0.15` shells Ok.

So at certifying scalars an arc-necked extrude cannot be shelled at all.
The decision `offset_corner_on_surface` does not settle at `Interval`
widths that are far from in-band. Either its margin is too wide at the
arc–line corner, or the corner point is enclosed by a wide evaluation.
The site is `crates/topo/src/offset_derive.rs`.

What it blocks: SHELL-4's curved-twin row, a refusal with a witness at
`Interval`. SHELL-4 can land without it by pinning the twin at `f64`
and saying so. The certifying-scalar row then waits on this one.

- 2026-11-02 — moved from OFFSET to SHELL by `git mv` when OFFSET merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and OFFSET had fallen far under it).

## Measured (CLEAR's verdict-door lane, 2026-11-12)

The fixture this row was found on did not have an arc neck. A bulge in
`bulge_loop` rides the segment its vertex starts, and the SHELL-4
dumbbell put its bulges on `(3, 0.8)` and `(2, 1.2)`. Those start the
blob walls `x = 3` and `x = 2`, so its neck stayed straight and 0.4
wide, and at `f64` its cavity certifies embedded (bulge 0.2,
`t = 0.15`: 56 candidates, nothing refused). With the bulges moved to
`(2, 0.8)` and `(3, 1.2)`, the neck walls are arcs. At `f64`, with the
cavity gate asking there (PR 6885's branch, before that switch moved to
`clear/the-f64-cavity-gate-refuses-thirty-two-valid-shells`), it refuses `CavityCrosses` at bulge −0.2 and at +0.2 (`t = 0.15`),
and shells Ok at −0.2, `t = 0.05`. At `Interval` all three refuse here,
`Face { Escalated offset_corner_on_surface }`, with enclosures of
1.3–1.6e-6. The row's finding holds for a real arc neck. Its exhibit,
`shell_cavity_embedded`'s `the_curved_dumbbell_waits_on_the_offset_door_at_interval`,
now builds the arc neck.

- 2026-11-14 — **Gone at ε = 1e-6** (BOXFINISH `boxfinish/sweep-frames`): with the extrude's caps and walls its sketch frame, `shell_cavity_embedded::the_curved_dumbbell_waits_on_the_offset_door_at_interval` reaches the cavity gate at 1e-6 and refuses `CavityCrosses` (faces 5v1 and 11v1, distance 9.9e-15); at 1e-9 and 1e-12 it still escalates at `offset_corner_on_surface`. The row asserts both.

## Also on a rounded box

A 60 × 40 × 30 block with some edges rounded at 4, shelled closed at 2,
refuses here at `Interval` wherever two rounds meet in a mitre. At ε = 1e-9:

| edges rounded | enclosure |
|---|---|
| two bottom edges that meet; three bottom edges | `[0, 2.4e-7]` |
| all four bottom edges | `[0, 2.2e-7]` |
| all four top edges | `[0, 7.2e-8]` |
| a vertical edge and one bottom edge that meets it | `[0, 4.7e-9]` |

One edge alone builds there, and so do the four vertical with the four bottom
edges, whose corners are balls and not mitres.

The root is an edge's on the other round's offset cylinder, by the Newton in
`offset_derive::analytic_root`. Every input is a point interval, and the
iterate ends at a width near the square root of the arithmetic's. A line on a
cylinder has a closed form that divides by no iterate.

The decision asks whether the root's distance from the cylinder is zero, so
it settles only where the whole enclosure lies within the band's zero: at
ε = 1e-9 its upper end has to be at most 1e-9, which is five to 240 times
under what is read, and at 1e-12 a thousand times more.

## What is left (2026-12-26)

`analytic_root` now reads a root again by a closed form where the Newton's
own end is undecided: a plane on a circle or an ellipse, and a cylinder or a
sphere on a line. With it

- the arc-necked dumbbell places every corner at every ε, and refuses at its
  neck (`shell_cavity_embedded::the_curved_dumbbell_refuses_at_its_neck_at_interval`);
- a block with two or all four of its bottom edges rounded shells closed at
  1e-9 and at the least ε
  (`shell_rounded_box::rounds_that_meet_in_a_mitre_shell_closed_at_interval`).

At ε = 1e-6 both blocks still refuse. With two edges rounded it is here, its
enclosure `[0, 1.04e-5]`. With all four it is later, where a re-anchored edge
is certified (`geom_brep::CertifyRead::TangentNormalParallel`), its enclosure
`[0, 1.03e-6]`. Why the coarse ε alone was not traced. The
other two rounded blocks of the table were not run again.
