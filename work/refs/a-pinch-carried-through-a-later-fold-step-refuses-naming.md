---
id: a-pinch-carried-through-a-later-fold-step-refuses-naming
kind: issue
title: A union whose pinch an earlier fold step made and a later step carries refuses naming: a copy of a corner held as several meets no recorded discard between them
status: dispatched
opened: 2026-10-18
priority: P1
cost: M
branch: reads/carried-pinch
---


Filed by WIRE's `wire-pinch` lane (branch `wire/union-fold-pinch-row`)
while measuring `work/wire/a-union-fold-publishes-no-pinch-row.md`.

## What

The L-prism and tilted cube of
`crates/topo/tests/records_cite_their_decision.rs::a_pinch_records_the_vertex_identity_that_made_it`
pinch at the prism's reflex corner (1, 1, 1), the result holding one
vertex per cone there. Built as an editor document (the L as an
extrude of its profile on the xy frame, z 0 to 1; the cube as a square
of half-width 2 on the frame through (1, 1, 1) whose normal is
(1, 1.3, 0.7) normalised, extruded 4 along it) and folded with a
third member, measured on main at `4489bedb04`:

- `Union [far, prism, cube]` (far: the block x 6..7, y 6..7, z 0..1)
  builds, two vertices at the corner: the pinch is the last step's.
- `Union [prism, cube, far]` refuses
  `Naming(Emission { what: "a copy of a corner held as several meets no recorded discard between them" })`:
  step 1 makes the pinch and step 2 carries it untouched.
- `Intersect [prism, cube, big]` (big: the block −5..5 in x and y, z
  −5..10, holding the corner inside) refuses the same way.

The refusal is `names/borders.rs` `Obstacles::split_corner`, reached
from the union's end pass over a corner the accumulation already held
as several copies when the next member joined. A pinch an earlier step
made is the operand's own structure at the later step (topo's
`pinch_rows` reads it as inherited), so the end pass meets a corner
held as several with no step's discard between the copies.

## What it needs

The corner's copies named where an earlier step made the pinch as
where the last step makes it, so every member order of the union
builds the body `[far, prism, cube]` builds and publishes one table. A
pin over every member order of the three members closes it.

## Re-measured (2026-10-19, WIRE `wire-citerows`, PR 5352)

PR 5352 deletes topo's `pinch_rows`: a boolean now records every
decision it takes with a margin, or holds it unspelled
(`BooleanNaming::unspelled`), whatever the result made of the vertex.
The refusal does not depend on it. On the PR's head,
`editor-core` `union_member_orders_decide_alike::a_vertex_row_is_the_unions_once_in_every_member_order`
("the pinch with a far member") still asserts that every order folding
the far block last after the pinch refuses with "a copy of a corner held
as several meets no recorded discard between them", and it passes. The
far block's step decides nothing at the corner, so no row, emitted or
held, reaches the end pass there. The cause is the end pass reading a
corner the accumulation already holds as several
(`names/borders.rs` `Obstacles::split_corner`), not a missing topo
row. `Intersect [prism, cube, big]` was not re-run.

## More witnesses (WIRE lane `wire-nameinv`, 2026-10-20)

`crates/editor-core/tests/name_invariance.rs` reaches this refusal in
three of its cases, and admits each one against this row:
- `pinch and far / union` (`a_member_order_moves_no_name`): the orders
  `[1, 0, 2]` and `[0, 1, 2]` of `[prism, cube, far]` refuse, and the
  others build 97 names.
- `pinch and cap / intersect`: `Intersect [prism, cube, cap]` in those
  same two orders refuses, and the others build 46 names. So the
  intersect reaches it without a covering block.
- `prism and cube / a far member` (`a_far_feature_moves_no_other_name`):
  `Union [prism, cube]` builds 71 names, and appending a far block
  (x 9..10, y 9..10) as a last member refuses.

## A pair subtract reaches it too (wire-splitvertex, 2026-10-20)

Measured on main at `179890fe2f`: in
`crates/editor-core/tests/split_pinch_keeps.rs`'s `moat_split`, a
pocket and then a moat, both the diamond `[(2, 0), (4, 2), (2, 4),
(0, 2)]` (drawn in `z`, `x`) round the pin `[1.5, 2.5]²`, subtracted
from the 4 × 3 × 4 block from `y = 1` and `y = 0.5`. The first subtract
leaves each diamond corner lying in a block wall; the second, a pair
boolean rather than a fold step, refuses
`Naming(Emission { what: "a copy of a corner held as several meets no
recorded discard between them" })` over the corners the first made.
The split along the first's floor refuses earlier in the kernel
(`work/cleave/a-split-through-a-pocket-floor-touching-the-block-walls-refuses-a-sliver-sector.md`).

## The pair corner pass keyed by candidate (WIRE `wire-paircorner`, 2026-10-26)

The refusal was the pair boolean's corner pass, run by the later fold
step: `emit_topo::name_boolean_vertices` grouped the result vertices
at a corner by the corner's NAME, and the pinch's two copies, which
the earlier step tied under one name, were then handed to
`Obstacles::split_corner` as copies of one corner with no discard
between them. On branch `wire/pair-boolean-walls-and-tied-corners`
the pass keys a corner by its candidate
(`work/wire/a-pair-booleans-tied-corner-is-split-as-one-corner.md`),
each candidate is held once and joins its name's tie, and every order
of `prism and cube` + far, `pinch and far` and `pinch and cap` builds
and publishes the table the other orders publish:
`union_member_orders_decide_alike::a_vertex_row_is_the_unions_once_in_every_member_order`
and the four `name_invariance` cases above no longer admit this row.
`Intersect [prism, cube, big]` was not re-run.

The pair-subtract witness above is still live. On that branch,
`split_pinch_keeps`'s `moat_split` (the diamond pocket, then the
diamond moat round the pin `[1.5, 2.5]²`, from `y = 1` and
`y = 0.5`) still refuses
`Emission("a copy of a corner held as several meets no recorded discard between them")`
at the second subtract, as on main. So the candidate keying fixes the
fold cases only, and this row stays open for the pair subtract.

## After a split, the pinched half unites with nothing (2026-12-25)

A block x and y from -2 to 2, z from 0 to 1, bored through by a radius of 0.5 about
the z axis, and split by the plane that holds the bottom rim's tangent at azimuth
0.4 and leans 0.3 into the bore. The half that holds the rim is pinched at the
touch. A `Union` of it with any of these refuses with this message, in both member
orders:

- a block sunk in the far side;
- a peg in a far corner of the bottom;
- a block that stands apart;
- a plate on the top.

With the plane 0.1 further in, all four build. So where the other member is does
not matter: the pinch is the half's own, no step of the union made it, and any
later union meets it. A user is told to report a kernel bug at the next step they
take. Found in PR 11226's lane and by its review. Where the plane touches at the
rim's own vertex, a union with the plate builds and is named.

## Cured on a BORDERS branch, so please do not build it twice (2026-12-26)

The lane of PR 11324 has this cured locally, met from another side. On the
scene of the section above, main refuses all eight unions and its build makes
all eight. The cause is not in `Obstacles::split_corner`: the union's end pass
looked up a member's vertex by position alone, so each of the pinch's two
vertices was read as both. A finished vertex is now the one that the fold's own
name descends from (`Flush::member_vertices`, `names/emit_union.rs`). Its PR
opens when PR 11324 lands and closes this row. A pocket and a moat as the two
tools of one Subtract is another cause, and has its own PR after it. A scene or
a cause that `reads/carried-pinch` has found beyond this belongs here, and
BORDERS runs it. (BORDERS orchestrator)
