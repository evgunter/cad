---
id: a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph
kind: issue
title: Where a level or slanted cut ends the seam of two loft walls, the seam side runs an ulp past the seam's end and is read under no graph, so a cut loft refuses Departure
<<<<<<< HEAD
status: dispatched
=======
status: closed
>>>>>>> origin/main
opened: 2026-12-24
priority: P1
cost: E
refs: [a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner, edge-piece-misses-a-chart-sides-stored-carrier-by-the-charts-rounding]
<<<<<<< HEAD
=======
closed: 2026-12-24
pr: 10808
>>>>>>> origin/main
branch: embedsmooth/seam-ulp
---

## Finding

From the rest ask's hunt (2026-12-24), on main `f268050575`, f64, ε 1e-9.

The loft of degree 1 from a square of side `z` to a circle of radius `0.4z` at
height `z` is `Embedded`. Cut level at `0.6z`, or by a plane leaning 0.3 rad at
`0.5z`, it refuses at 20 mm:

    Uncertified { a: 3v1, b: 4v1, shared: Edge(6v1), arm: Departure }

in 3 to 4 s, as built and moved half a metre. The two faces are neighbouring
walls, and 6v1 is the straight seam between them, which the cut ends at vertex
14v1. A loft of degree 2 with straight sides, cut level at `0.6z`, refuses across
the same seam in 2 s once it is turned so that its cap is read
(`embedcorner/a-corner-of-two-spline-edges-square-to-the-chart-is-read-by-no-run`).

**What is not read.** Each wall is presented by the seam as a side, and the
seam's graph is the one separator offered: a spline wall has no carrier, and a
straight edge gives no plane. One cell away from 14v1 the graph signs both
walls and parts them. In a cell that reaches the cut it signs neither, or only
the one that stays short of it (227 and 201 of 510 splits).

The seam's image ends at `v` = `[0.5999999999999999, 0.6]`, one ulp wide, and
the cut's row clips the wall at 0.6. So the side runs an ulp past the seam's
end and is not said to lie on its edge (`Along::on_edges`). A side on a spline
chart carries no parameters, so `Along::under_graph` has only that to go by,
and answers no. Every smaller cell at the corner reads the same ulp.

`a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner`
(closed, PR 8821) is the same reading with a gap of 2.5e-14. There the side
named the corner as a stop. Here it names none (`stops` is empty), and the
pair's cell counts the vertex as out of reach.

**No door asks it today**: a draft asks no two curved faces, and the shell does
not ask at `f64`. A cut loft is an ordinary body, so the gate at rest will.

## Closed (2026-12-24, PR 10808)

**The side ran past the seam's end by a real length, not by an ulp.** Traced on
the level cut: the reading in a cell that reaches 14v1 is
`present_line_corner`'s, whose side is the seam's chart line over the whole
cell, so it ran past the vertex by what the cell does (`v` to `0.60000038` at
the depth floor), in every cell that holds it. That reading never said
its side lay on its edge, so on a spline chart it was read under no graph at
any depth. The ulp is only the width of the joint's one enclosure
(`Use::image`), and no reader compared two values of it.

The corner's rectangle now carries a second cover of the same part of the face,
the wedge at the vertex whose side is the seam's own edge (`injective.rs`'s
`wedge_on_edge`): the side starts at the joint's reading and ends short of the
edge's far end, and the wedge's other side leans past the vertex by the slope
the cut leans at. The planes and graphs through the shared cell read the wedge,
since they need a side that is the edge; every other reader reads the rectangle
(`Presented::on_its_edge`). The gap was not a rounding, and nothing is
conceded for one. What is conceded is the vertex's own band: where the cut's
stored edge starts within ε of the vertex and not at it, the wedge starts at
the vertex, as `present_plane_corner`'s does.

The wedge is not presented in the rectangle's place, because the quadric
between two spline walls reads a rectangle of the chart: the lofted wedge-0
kiss, cut across, refused `SecondOrder` under the wedge alone.

`Embedded` at f64, ε 1e-9, as built and moved half a metre, below the cut and
above it: the degree-1 loft cut level at `0.6z` and leaning 0.3 rad at `0.5z`,
and the degree-2 loft turned 0.2, 0.5 and 0.78 rad cut level at `0.6z`. None
stops at another refusal. Pinned by
`self_intersection_proves_injectivity::a_ruled_loft_cut_across_its_seams_is_embedded`
and `a_flared_loft_cut_across_its_seams_is_embedded`, the kiss by
`a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end`, and in the chart by
`presentation_rows::a_spline_charts_line_corner_is_read_by_its_edges_own_side`.
