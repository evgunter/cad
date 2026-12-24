---
id: a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph
kind: issue
title: Where a level or slanted cut ends the seam of two loft walls, the seam side runs an ulp past the seam's end and is read under no graph, so a cut loft refuses Departure
status: dispatched
opened: 2026-12-24
priority: P1
cost: E
refs: [a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner, edge-piece-misses-a-chart-sides-stored-carrier-by-the-charts-rounding]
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

## The ulp is not the cause (EMBED, 2026-12-24, on main `bece6ee156`)

The same loft cut at half its height, where the vertex reads exactly
`[0.5, 0.5]` and no side runs past the seam by an ulp, is refused too, across
the same seam. What answers no is `Along::under_graph`, on a side that
`present_line_corner` makes: it writes `on_edges: false` as a constant and
presents the cell's whole span along the seam, past the seam's end. Forced to
yes, all three poses are embedded, which is a trace and no sound reading.
Computing `on_edges` there from the joint's enclosure does not clear it (1,862
splits become 1,514, still refused). So the fix is in how far that side is
presented. The probes are on `embed/joint-probes`.
