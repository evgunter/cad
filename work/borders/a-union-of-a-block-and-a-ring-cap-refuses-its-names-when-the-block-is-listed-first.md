---
id: a-union-of-a-block-and-a-ring-cap-refuses-its-names-when-the-block-is-listed-first
kind: issue
title: A block united with a ring's flat-cut cap refuses its names when the block is listed first, where main built it before PR 10527
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P0
cost: M
---


## Witness

`tube(1, 0.3)` less a block x < 0.8, which leaves the ring's cap at x > 0.8;
then its union with a block x from 0 to 3, y from -2 to 2, z from 0.02 to 1.
Measured at `f64` and the default ε, through Python:

| Ring's seam | Main before PR 10527 (`61e3382bf6`) | With it (`96624bd591`) |
|---|---|---|
| 0, 15, 30 | builds in both member orders, 3 names tied | cap first builds, no ties; **block first refuses** |
| 60, 90, 180, 270 | refuses the cut | cap first builds, no ties; block first refuses |

The refusal is name emission's: "edge ... runs on a nurbs carrier, which gives
no parameter for a point, so whether the edge holds a point ...".

So a document that built refuses, and the result turns on the member order,
against `docs/DESIGN.md` `[operations.operators]`.

## Why

The rim is one spline edge that the output joined from pieces of the cap's. With
the block first, the cap is grafted, and one piece had been cut before the
graft. `root_of` in `crates/editor-core/src/names/emit_topo.rs` followed the
kills back to that piece's dead key and looked it up among the grafted live
edges only, so it read as the block's. The join then lay along no set of the
cap's edges, and the next reading asks the spline for a point.

## Why it was missed

PR 10527 compared 1,328 poses with main and lost none, but all but 40 of its
scenes list a union's members in one order.

## Done when

- The cap and the block unite in both orders, with the ring's seam at 0 and at
  60, and each order gives the same names.
- The vertex at (0.8, 1.024, 0.02), a `Crossing` before PR 10527 and an
  `EdgeCrossing` of three seams since, is
  `work/splice/a-unions-flush-reading-cannot-follow-a-nurbs-carrier.md`'s.
- The comparison over the poses of PR 10527 runs every union in every member
  order, and loses none.

## Closed

PR 11096. Both orders build with the same names, wherever the seam stands. The
1,328 poses were run with the unions reversed too, and none is lost.
