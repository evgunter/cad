---
id: two-copies-of-one-cut-edge-are-measured-as-sector-bounds
kind: issue
title: Two copies of one cut edge, as the bounds of two sectors at a corner, are read against each other by their fitted tangents
status: closed
opened: 2026-12-24
closed: 2026-12-29
priority: P0
cost: M
branch: splice/torus-halves
---


Traced by the guard lane, 2026-12-24, on #10706's head `1454d4179cd` with
main merged in. Not reproduced since.

## What

The union of the two halves of a torus (`R` 2, `r` 1, about `y`) cut by the
plane `x = 1.7` refuses at the least ε, 1.37e-12, in both operand orders:
`Escalated`, `Coincidence(SectorSide, Moot)`, on `EntersRead::Enters` with
margin −4.0e-12. At the corner `(1.7, 0.9539, 0)` each half has the cut edge
as a bound of its sector. The two are one fitted spline of 2332 control
points, one list the other reversed with no difference.
`boolean::sectors::bounds_overlap` still reads which side of the partner's
sector the bound leaves on, by its end tangent
(`within_curve_signs`, `curve_side`, `charged_side`), and that is in band.

The same reading stops, at the same ε, not traced:

| R | r | plane `x =` | margin |
|---|---|---|---|
| 2 | 1 | 1.2 | 2.8e-12 |
| 2 | 1 | 2 | 3.6e-12 |
| 2 | 1 | 2.6 | 1.4e-12 |
| 2 | 0.5 | 2 | −3.0e-12, 2.3e-12 |

At 1e-9 and 1e-6 none of the five stops here.

## Where an answer could come from

`sectors::one_run` tells two copies of one edge from two curves, and
`one_segment` asks it for a germ's two edges. `bounds_overlap` does not ask.
Two bounds that are one edge leave the corner along each other, with no
side to read.

## Done when

The five poses pass this corner at the least ε, 1e-9 and 1e-6 in both
orders, or refuse at another reading, with a row that is red without the
question.

## Read 2026-12-26 (nothing run)

Is the question still not asked on main? By reading, it is not: `one_run`
(`crates/topo/src/boolean/sectors.rs`) has one caller outside tests in that
file, `one_segment`. `bounds_overlap` goes to `within_curve_signs`,
`curve_side`, and then `wall_side` or `charged_side`.

- What `one_run` needs is at hand there: `BoundCurve`
  (`crates/topo/src/bound_side.rs`) carries the bound's `carrier`, `params`
  and end, and `curve_side` holds both bounds' at once. `one_run` takes two
  `curve_pair::Span`s, built from a carrier and its parameters.
- A divider can hold a `BoundCurve` too (its `recorded` doc says so), and is
  no edge, so "one edge" has to be asked of edges' bounds alone.
- `one_run` escalates where its own reading is in band, so asking it first
  could refuse a pair of bounds that the present reading decides.
- Not followed: what `bounds_overlap` should report for such a pair. A side of
  `Zero` read by `Charged` is a tie today, and goes on to the reading one order
  down (`BoundsOverlap::Tied`).

## Two more bodies (SECTARMS, 2026-12-29)

A cylinder and a cone's frustum, each cut by a rod across it, stop at this
reading at the least ε when `A ∖ B` meets `B ∖ A`, with margins −2.0e-12 and
2.2e-12. The cylinder also stops at 1e-9, margin 1.17e-9, when the rod meets
`A ∪ B`. `each_cut` in
`crates/sweep/tests/a_body_cut_by_a_rod_combines_again.rs` pins the first two,
and goes red when they are cured.

## Measured 2026-12-29: the five poses build, and another refuses

At `0d822e6b72e`, at 1.37e-12, all five poses of this row build the torus in
both orders. PR 11224 (merge `2db5e2c2fe7`) did it by fitting the section with
fewer spans, which moved the end tangents. `bounds_overlap` still does not ask
whether the two bounds are one edge, so the poses pass by how well the fit
agrees and not by an answer.

`R` 2, `r` 1, cut at `x = 2.3` still refuses at 1.37e-12, in both orders:
`Coincidence(SectorSide, Moot)` on `EntersRead::Enters`, margin −1.4e-12. It
builds at 1e-9 and 1e-6. So it is the pose for the row that "Done when" asks
for, being red today, and a change to the fit can bring any of the five back.

## Closed 2026-12-29 (`splice/torus-halves`)

A corner asks whether two bounds are one edge (`sectors::one_edge`) before it
reads a wall or a direction, wherever it reads two bounds' curves: a bound's side
of another (`curve_side`), two sectors' bounds pairwise (`bounds_overlap`) and an
edge along a face's own (`runs_into`). One edge has no side.

A question left open is no answer, and the directions are read as before. It
leaves nothing on the record where no member of the box shows one edge, or where
the directions answer as one edge would. Where some member shows one edge and the
box answers otherwise, it goes on the record, and the box is split. So a pair that
main decides at a point is not refused for the asking, and over a box a leaf that
holds both kinds of member is divided where main certified it on the directions.

The cut at `x = 2.3` unites at 1.37e-12 in both orders
(`a_torus_cut_in_two_unites_again`), and
`two_copies_of_one_edge_have_no_side_whatever_their_directions_say` holds the
question without a torus: a direction a milliradian off its own edge read as an
overlap.
