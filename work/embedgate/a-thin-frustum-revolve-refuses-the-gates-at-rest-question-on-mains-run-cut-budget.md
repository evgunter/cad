---
id: a-thin-frustum-revolve-refuses-the-gates-at-rest-question-on-mains-run-cut-budget
kind: issue
title: A thin frustum's revolve refuses the gate's at-rest question on main's run-cut budget after main's merge, so tess-meter's MESH-5 reach probe mints no cone wall
status: review
opened: 2026-12-20
priority: P1
cost: M
branch: embedgate/thin-frustum-runcuts
pr: 9752
---


## Finding

`tools/tess-meter/tests/r1_mesh5_reach.rs`
`a_public_door_mints_the_removed_refusal` (its assert at `:188`, "the
sweep minted no cone wall at all") is red on EMBEDGATE's merge of main
into the gate (PR 9689; CI's `tools` job 156411105042 on `15492450c9`,
and locally on the merge, 176 s at dev). Locally at dev it passes on
both parents:
- main `1f6c5958fc`, in 0.13 s;
- the gate `c4175e1de3`, in 336 s.

The probe revolves frustum wedges, and only one of its rows mints a cone
wall: `r 1..1.0000001`, height `1`. On the merge that row's revolve
refuses at the finish:
`NotFinished { EmbeddingUncertified { Budget { stop: RunCuts {
max_run_cuts: 4096 }, a: 3v1, b: 5v1 }, width: Cell } }`. That is main's
part reading beside a shared cell (`CellBudget::RunCuts`,
`crates/topo/src/clearance.rs`), stopping inside the gate's at-rest
question. Main asks no embedding question of a revolve, and the gate
before main had no part reading, so neither parent reaches it. The
other rows refuse on both parents in the same way (`OutsideSessionBox`,
`LaminaWedge`).

The body is a wedge of a frustum whose radii differ by `1e-7`, so its
cone wall is within a few bands of a cylinder's.

## Cause

`3v1` is the cylinder `r = 1` and `5v1` the cone, of half-angle about
`1e-7`, whose frame origin (its apex) stands `1e7` below, at
`y = −9999999.994`. The two share the bottom rim. The part beside it that
the reading stalls on is the cylinder's top arc (edge `5v1`, `y = 1`,
`r = 1`, about the cone's own axis), asked its distance to the cone face;
the same arc stalls the top plane `4v1` against the cone the same way.
A probe on `part_distance` (2026-12-22, default ε, dev) read:

- A point on the face was found at `1e-7` (the high end), ten bands off;
  every low end read `0`: the whole arc's floor off the cone's carrier,
  and after 4096 cuts all 1158 live pairs.
- The whole arc's floor is `geom::cover::carrier::circle_off_round`,
  which reads a circle about the carrier's axis "however long the arc
  is". It formed `ρ² = |c − o|² − h²` from the apex `o`, two terms near
  `1e14` cancelling to about `1` with `ulp(1e14) ≈ 0.016` of width, so
  `ρ = 1 ± 0.008` and the cone's distance straddled zero.
- With that floor lost, each piece is read off the carrier by
  `cone_lines`' first-order form over its box and by box separations,
  both first order in the piece's size: a `6e-4` rad piece reads about
  `2e-7` of width against a gap of `1e-7`, so clearing the arc that way
  takes pieces of about `1e-4` rad over its `0.3` rad, past the budget.

A conditioning of the reading's evaluation, not a missing reading: the
quantity is well conditioned, and its evaluation from a far apex was not.
`cone_lines` reads from the apex too, but at a point it reads within a few
`1e-9` there (each vertex of the body cleared at once), so it is left as
it is.

## Fix

`circle_off_round` also reads a cone's `(ρ, h)` from the axis point level
with the circle's centre, `o + k·a` with `k = a·(m − o)`: `ρ` is the
same distance from the axis line, and `h` is the height above that point
plus `k`, so the value is the same real, each term read in interval
arithmetic over the same enclosures. The greater of the two floors is
kept, so the floor is never below the apex form's. Only the cone is read
both ways: a torus's frame origin is its centre, so its `ρ²` cancels
nothing large. The thin wedge's arc then reads its floor off the cone
near its `1e-7` (the geom row reads it within 10%), and the body finishes.

The acceptance row is tess-meter's probe,
`tools/tess-meter/tests/r1_mesh5_reach.rs`
`a_public_door_mints_the_removed_refusal`: green on this branch
(2026-12-22, local, dev: "cone walls minted: 1", 548 s for the file's two
tests).

`cone_lines` reads from the apex, first order in `|p − o|`'s rounding,
and reads within a few `1e-9` at the vertices here (its doc says so). The
other far-apex readers were swept for the same squared cancellation and
have none: `Cover::cone` (`crates/geom/src/cover.rs`, the frustum's
height off a base along the axis), `pole_form::cone_generator`, and
`chart_point`'s cone foot, each first order in the apex's distance.

Rows: `geom cover::carrier::rows::a_coaxial_circle_reads_its_distance_off_a_thin_cone_far_from_its_apex`
(red on the apex form alone) and
`off_the_axis_past_and_at_the_apex_the_floor_bounds_every_member` (a short
cone and the thin one, circles off the axis, tilted, past the apex and
level with it, each cone's data also widened on purpose and each floor
checked against the line forms sampled along the arc at every corner
member);
`sweep a_thin_frustum_wedge_revolves::a_thin_frustums_wedge_revolves_and_finishes_with_its_cone_wall`.
