---
id: a-thin-region-on-a-chart-whose-density-varies-still-climbs-cell-by-cell
kind: issue
title: A thin trimmed region on a chart whose area density varies past a factor of two still reads its area cell by cell
status: open
opened: 2026-12-23
priority: P2
cost: M
---


The trimmed lane reads a face's area for one use, the convergence
meter's lever, which needs it within a factor of three (`climb_area`,
`crates/geom-brep/src/props/quad/trimmed.rs`). The cell rule's `u` pads
are the size of the chords' climb times the density, first order in the
cells, so a strip `t` high needs about `1/t` times the cells. Where the
density `g` stays within a factor of two over the trim box
(`AreaRule::density`, `DENSITY_SPREAD`), the area is read instead as `g`'s
range times the region's area in the chart (`AreaRule::by_density`), and
the climb costs next to nothing.

Where `g` varies more than that over the box, a thin region still climbs
on the cell rule. On the quarter cylinder with the density's reading
removed, a strip `1e-3` high takes a question's whole constant (64M
units) on its area alone, and at `1e-4` the climb ends short of the
lever.

No body measured so far does this: it needs a chart whose density varies
strongly (a pole, a steep weight ratio) under a thin trim.

## Done when

A strip of `1e-4` on a chart whose density varies by ten over the trim
box settles its area within a tenth of the kernel's constant: the
density read per column with the region's chart area over that column, or
a second-order rule under a slanted chord.
