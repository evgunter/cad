---
id: the-spline-carrier-walk-names-the-first-undecided-cell-and-not-what-it-rests-on
kind: issue
title: the spline carrier walk names the first undecided cell it met, and not one its refusal rests on
status: open
opened: 2026-12-25
priority: P1
cost: M
---


## The finding

`spline_region::carrier_walk` keeps the first undecided reading it takes
(`keep`), of a cell's floor, of its placement in the trim, or of its
centre's distance. That cell is quartered afterwards. Where the walk ends
unsettled, its answer rests on the cells left at the floor, and the reading
it hands its caller is that first cell's.

So a refusal names a margin that a deeper cell may have settled, and
whether the drive splits the leaf or ends it as a sliver turns on a reading
that the outcome does not rest on. By reading, no leaf certifies by it: an
undecided reading is on the record whichever one is named.

Found by the ladders lane (PR 11053), with a second fault in the same walk
that has its own row there: the trim's way reaches the band as an `f64`
over a box.

## A fix

What `ray_walk`'s count and `k_stats::Wanting` do: hold the readings of the
cells that stay open, and report over those.
