---
id: a-stored-chart-is-credited-with-a-corner-reading-at-its-own-pole-or-apex
kind: issue
title: A stored chart is credited with a corner reading at its own pole or apex, where the reading presents no cell
status: open
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

From EMBED's lane `embed/one-unread-corner` (2026-12-06), the class
sweep its review asked for (finding M1, F3 of PR 8404's review).

`unread_corners` (`crates/topo/src/injective.rs`) calls a corner read
where a chart reads it by coordinate lines or by `corner_read`, which
asks `reading_in`, `vertex_corner_in` and `curves_corner_in` with no
cell. The review found a pose credited with reading a corner at its own
pole, where `posed_cell` places no rectangle (the pie: a cap `x ≥ 0.6`
between two great circles through the `x` axis). PR 8404 fixes that at
the predicate (`places`: a pose reads nothing at its pole).

**What the sweep found beside it, not fixed there.** `reading_in`
decides a reading from the two edges' kinds alone (its doc: "one fixed
by the two edges' kinds"). Its line reading (`Reading::Line`, a
coordinate line and a curve on a cone, a sphere, a cylinder or a torus)
is presented by `present_line_corner`, which refuses every rectangle
that `chart_regular` refuses: a sphere chart's rectangle reaching a pole,
a cone chart's reaching its apex. So at a vertex that IS the stored
chart's pole (a meridian and an off-axis circle meeting there) or a
cone's apex (a ruling and a section curve), `corner_read` can credit a
line reading that no cell holding the vertex presents. `unread_corners`
then calls the corner read, and the cell reads `Local` where it is
stuck: the walk splits on to its budget.

Not fixed in PR 8404: `corner_read` and `reading_in` are EMBEDCORNER's
ground, and whether the stored chart presents a cell at its own pole or
apex depends on which reading `corner_read` found. The line reading
does not; the curve readings (`Reading::Curve`, `Conic`) were not
followed to a cell there. Two-meridian corners at the stored pole are no
candidate (neither wall is curved). Unmeasured on any body: the sweep's
`beside_curve` counts on cones (8,526 first-order cells typed
`Vertices` at ε 1e-9) were not split by whether the vertex is the
apex.

**A second reader of the same shape**: `unsigned_against` exempts a
corner from `Stuck` where `reading_in` gives it `Reading::Conic`, from
the kinds alone.

**A third, an edge rather than a corner** (the delta review of PR 8404):
`beside_curve`'s last arm types a curved shared edge `Structural(Edge)`
only where `reads_curve` finds no `Form` and there is no wall image, so
it answers `Local` wherever `reads_curve` finds a `Form`. A curved shared
edge through a cone's apex, or one that only a rectangle `chart_regular`
refuses could present, would then be `Local` where `Structural(Edge)` is
true. By inspection; no fixture built.

`corner_read`'s other two arms are not of this class: `vertex_corner_in`
and `curves_corner_in` are gated by `alone_pair`, which asks
`quadrant_chart` (a plane or a cylinder, and not the whole face), and
those charts are regular everywhere.

**Why P2 and not P0**: a credited reading only declines to type a
corner stuck, which sends the cell to `Local` and the walk to a split; a
certificate is read only from a presentation of a cell, which carries
its own guards. No certificate rests on this.

## What is needed

Measure first: on the cone census and the sweep, how many cells reach
`beside_curve`'s corner test at a cone's apex or a sphere chart's pole
with a curved wall, and what `corner_read` credits there. Then either a
"places" test for the stored chart's singular points in `unread_corners`
keyed by the reading found, or a `reading_in` that asks it.
