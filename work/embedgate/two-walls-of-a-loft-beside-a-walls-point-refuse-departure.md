---
id: two-walls-of-a-loft-beside-a-walls-point-refuse-departure
kind: issue
title: Where a loft's wall comes to a point, the two walls either side of a strut to that point refuse Departure beside it, so valid lofts are refused
status: closed
opened: 2026-12-28
closed: 2026-12-29
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding]
---

## Finding

**The gate would lose bodies that main builds.** A loft from a section of four
corners to one of three has a wall that comes to a point. Main's finish passes it,
and main's `clearance::embedded` refuses it, as the gate's finish does.

The body is that of `crates/sweep/tests/a_seam_that_turns_is_two_edges.rs`: the
square (0,0), (2,0), (2,2), (0,2) under a triangle a unit up, (0.5, 1), (1.5, y),
(1.5, 2), the square's first side going to the triangle's first corner. Main
`4c336bbfb19` with the graph over a turned seam's two pieces, `f64`, ε 1e-9:

| y | seams that turn | whole body | 3v1/4v1 alone | 3v1/6v1 alone |
|---|---|---|---|---|
| 1.5 | none | 8,112 splits | 5,592 | 5,221 |
| 1.2 | none | 12,450 | 10,240 | 5,221 |
| 0 | one, and cured | 8,777 | 6,862 | 5,223 |

`3v1` is the wall that comes to a point, and the other two are its neighbours. Each
refusal is `Uncertified`, `Departure`, at the edge that the two share, at the
depth floor. **No turn is needed for it.** At ε 1e-6 all three spend the pair budget
instead, 65,536.

The test that builds such a body, and that the gate would turn red, is
`a_strut_to_a_walls_point_turns_flat_and_refuses_a_fold_and_a_pinch`.
`a_turn_that_is_not_told_stays_whole_within_the_band_alone` builds another, whose
turn is too shallow to be told. The gate passes it since its merge 6 (1b13fb3827d).

## The cause

**The cell in the corner of the strut and the point is read under no graph.** The
wall's chart has a collapsed side, which is the point, so a cell there has two zero
sides: the strut and that one (`Zero::Corner`, `crates/topo/src/injective.rs`).
`sign_on` reads such a corner under a plane alone. Two spline walls on a straight
strut are offered no plane, only the strut's graph, so the cell is never signed, at
any size.

The cells beside it follow from that. The wall narrows to nothing at the point, so a
cell off the strut and off the point stands within the band of the strut there:
6e-5 of the wall's width off it and 6e-5 of the height below the point is some
4e-9 m. The smaller the corner's cell is cut, the more of them there are: 984 of
the first 1,636 pairs asked of 3v1/6v1. Each cell is asked as it is:
`injective::strip`, which grows a cell to a shared edge, is asked of routed pairs
alone, and never of these.

## Closed 2026-12-29

`sign_on` reads that corner under the graph too, where the wall's side is the strut's
own stored curve, number for number, and the graph has no step: `Φ_x` is zero on the collapsed side, so the rate
off the strut has the sign of the graph's gradient against `Φ_xy`. The three embed, in
126, 155 and 493 splits at 1e-9.

**One body is left**: a wall 4 mm wide at its foot (`a_turn_that_is_not_told…`'s) at
ε 1e-6. The walls either side of it share the point alone, and that pair spends the
pair budget, as it did before. Of the 19,985 pairs asked of it 19,878 have a cell
beside the point and none that holds it, which is
`a-cell-beside-a-shared-vertex-is-grown-to-it-between-two-planes-that-share-no-edge-alone`'s
gap: two spline walls are not grown to a vertex.

## Not this row

- `embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`
  (closed) is a wall against itself.
- `embedsmooth/the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it`
  is a pair that `f64` holds.
- `embedsmooth/the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`
  is about a rim's class, which the finish asks for.
