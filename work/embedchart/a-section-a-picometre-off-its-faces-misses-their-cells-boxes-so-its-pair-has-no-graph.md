---
id: a-section-a-picometre-off-its-faces-misses-their-cells-boxes-so-its-pair-has-no-graph
kind: issue
title: A section spline lies picometres off the faces it bounds, the cells' boxes miss it by that, and the graph that should part the pair is short or absent: small cross-drilled rods and donuts with a rod refuse Departure
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [edge-piece-misses-a-chart-sides-stored-carrier-by-the-charts-rounding, a-curved-side-a-rounding-past-the-edges-piece-is-read-under-no-graph]
---

## Finding

From the rest ask's hunt (2026-12-24), on main `f268050575`, f64, ε 1e-9.
Valid bodies refuse `Uncertified`, `Departure`, at the depth floor, across one
section spline and away from its ends. Both faces are presented, each by that
edge as its curve, and in the last cells their slopes across it are far apart
(−1 and +1 on the cross-drilled rod). No tangent and no sign is in doubt. What
is missing is a separator that holds the edge.

**Why the graph fails.** `edge_piece` (`crates/topo/src/injective.rs`) finds
the piece of the shared edge that the graph is built on by asking which of the
edge's points lie in the two cells' image boxes. A fitted section is not on
its faces: it is within ε of them. On the crossed rods its top is 1.7e-12 m
inside the rod of radius 1 mm, and on the hollow one 3.9e-14 m. A small cell
square to the axes has a box thinner than that, so the edge's own points fall
outside it:

- no point meets a box, and there is no graph (`edge_piece` is `None`): 209 of
  the 365 cell pairs of the crossed rods that split;
- or the piece found is shorter than the parameters a face's curve carries, and
  that face is read under no graph (`Along::under_graph`): 529 of 643 on the
  rod that breaks out of another's side, where the piece ends 2.7e-9 of the
  parameter short.

A smaller cell has a thinner box, so no halving mends it.
`Curved::misses_by_a_rounding` grows the piece by the rounding of a chart
coordinate, and this gap is the section's own error, which may be as large as
ε.

**The other separators.** The face's own carrier signs no such partner:
`Form::psi` is `None` for a row read by its enclosures, which every section
spline's is. The one plane offered is chosen from the spline's control points,
and the edge is not planar.

**The bodies**, as built and moved half a metre. Most of them hold at 20 mm or
turned. The tube cut through one side and the countersunk rod were not traced to
the graph; they refuse in the same presentation.

| body | size | pair | edge |
|---|---|---|---|
| rod r 1 mm ∪ a cross rod r 0.4 mm | 2 mm | `3v1`, `7v3` | 12v1 |
| the same as a tee | 2 mm | `3v1`, `6v3` | 10v1 |
| a tube with a cross hole through it, or through one side | 2 mm | `3v3`, `9v3` | 23v1, 19v1 |
| a rod with two cross holes | 2 mm | `5v7`, `7v3` | 8v5 |
| a rod countersunk from the side | 2 mm | `3v1`, `5v7` | 13v1 |
| a rod ∪ a cone out of its side | 2 mm | `4v1`, `7v5` | 9v1 |
| donut R 2 mm, r 0.5 mm ∪ a rod r 0.2 mm through the tube, along the donut's axis | 2 mm | torus `8v1`, `11v1` | 9v3 |
| the same donut ∩ a rod r 0.2 mm off the tube's centre by r | 2 mm | `1v9`, torus `2v3` | 14v1 |
| the same donut ∪ a rod r 0.7 mm, wider than the tube | 2 mm | `1v7`, torus `8v1` | 13v1 |
| the first donut and rod at ten times the size, parted at its top and bottom circles, ∩ | 20 mm | torus `1v7`, `9v5` | 20v3 |
| rod r 10 mm ∪ a cross rod r 4 mm, 8.4 mm off its axis | 20 mm | `3v1`, `4v3` | 9v3 |

They take 3 to 80 s to refuse. On the donut with the wider rod the last cell
is beside the section's end, and holds no point of the edge on the rod's side;
in 302 of
its 605 splits the graph signs neither face.

`embedgate/the-departure-arm-refuses-valid-bodies-at-the-merged-gate` has the
same exit on a ball against a cylinder (its row "edge Cylinder/Sphere (9)").

**No door asks these pairs today.** A draft asks plane faces against curved
ones, and the shell does not ask at `f64`. The gate at rest will.

**Near by.** `edge-piece-misses-a-chart-sides-stored-carrier-by-the-charts-rounding`
is the same search missing by a rounding, where a side is read as zero with
nothing said. `a-curved-side-a-rounding-past-the-edges-piece-is-read-under-no-graph`
mended a curve a rounding past the piece.

## Read 2026-12-26 (nothing run)

- Question: may the boxes be widened by the section's own error without a
  soundness cost? In `crates/topo/src/injective.rs`, `graph_pieces` hands
  `edge_piece` the two images' boxes (`px.whole()`, `py.whole()`) as they
  are, and `edge_piece`'s `meets` compares them by `overlap`, with no slack.
- `edge_piece`'s own work-bound note says that a wider piece "can only
  withhold a certificate", and `graph_pieces` already grows the piece after
  the search (the fold over `along.ending`), before the root, the slope and
  the signs are read. So boxes widened for the search alone would likely
  move no sign, only lengthen the piece.
- That covers both shapes in the finding: no piece (`None` at the `?`), and
  a piece shorter than a curve's parameters. For the second,
  `misses_by_a_rounding` is the gate that says no, on `chart_slack`.
- `edge_piece` has a second caller, which passes one image (`&[image]`), so
  a change inside it reaches that reader too. Its needs were not read.
- Next step: which certified bound of the edge to widen by, and what the
  longer piece costs the slope at a small cell.

## 2026-12-25: the piece is read a band wider (`sect/fitted-spans`)

`graph_pieces` now gives `edge_piece` each image's box widened by the band's
zero, since a fitted edge stands off its faces by up to that. The unit row is
`injective.rs`'s `the_piece_reaches_a_side_whose_face_stands_off_the_edge`.

What brought it: at ε 1e-6 the drum pair of
`a_near_right_angle_drum_pair::the_unions_solid_is_embedded_where_a_seam_pierces_its_wall`
spent the pair budget (65,536 splits) once its section was fitted on fewer
spans, the piece 6e-8 of the parameter shorter than the wall's side. With the
wider box it is `Embedded` in 418 splits at ε 1e-5, 5e-6, 1e-6, 5e-7 and 1e-9.
Before either change it was refused at 1e-5 and 5e-6.

Not done here: none of the bodies in the table above was read again, so the
row stays open. `graph_run`'s own call of `edge_piece` is as it was.
