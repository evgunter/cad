---
id: the-tie-check-calls-two-edges-apart-on-a-splines-fitted-slope
kind: issue
title: Tier 3's tied-vertex check calls two edges apart on a spline edge's fitted slope, which its certificate does not bound, and no reader on main looks again
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
---

Found by EMBEDGATE from the code, 2026-12-24, on main `458085c7a7`, while
fixing [the self-touch reading's trust in a fitted slope](../censusread/a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing.md).
**No body has been built that shows it here.**

A spline edge's certificate bounds where the fitted curve runs (within ε of
both faces, its ends on their vertices) and says nothing of its slope. An
extra slope `s` that is gone after a length `h` strays by at most `4/27·s·h`,
so `s = 2.7ε/h` fits inside ε: at a small enough `h`, any slope does. A
direction read off the fit is no evidence.

## What reads the slope

`tied` (`crates/topo/src/tied_vertex.rs`), asked of every pair of sides at a
vertex by `tied_vertex_errors` (line 688), calls two edges apart where the
sine between their fitted slopes, levered at the shorter one's extent, clears
the band. Their direction is `walk_tangents`' derivative, normalised
(`leaving`, line 115). A pair called apart is dropped: no tie is kept and
nothing is refused. Two edges whose true curves leave along one ray, which the
check owes a decision or a refusal, pass if one fit's slope is off by more than
the band over that extent. A pair called tied goes on to its curvatures, which
a fit does not bound either.

## What reads the pair afterwards

- **On main, nothing independent reads such a pair, which is why this is P1.**
  A corner's sector
  readings (check 9's corner arm and `loop_crossing.rs`) ask the same `tied` of
  the same slopes (`validate.rs` `ray_pair`, line 11322) and answer two rays. The
  certificate's kept ties (`injective.rs`, line 1446) hold none for the pair.
- **On main, two edges that also run together along a length** are still met by
  the census's curved edge pairs (`pair_curved_edge_edge`), which read where the
  curves are, not their slopes.
- **On the gate** (`embedgate/gate` at `fa3f767035`), the same `tied` also
  decides `ties_across` (the pairs a record ties) and the edge-in-corner
  reading. The embedding question reads a tie as help and never its absence as
  evidence: with none kept it must part the two faces itself, or refuse. So a
  hidden tie should end there as a refusal, `Uncertified`. That is read from the
  code and not run.

## First, a body

This is from reading the code, so the first step is a body that passes and should
not. The pockets in `crates/topo/src/census/fitted_slope_rows.rs`, which land with
the self-touch fix, carry a spline edge whose slope is set by hand and are the
place to start.

## What a fix takes

The direction from the two faces the edge is certified on, with its error, as
the self-touch fix reads it; where the faces give none, the typed refusal this
reader already has. A conic, an ellipse, a spiric and a line keep their own.

A row: two sides on one ray, one of them a fit whose slope is off by `2.7ε/h`,
red on main where the pair passes with no tie and no refusal; and the same with
the slope off the other way.
