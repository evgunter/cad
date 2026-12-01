---
id: a-plate-against-a-step-wall-runs-out-of-depth-turned-or-mirrored
kind: issue
title: A plate against a wall whose vertex hangs five bands over it, sharing nothing, runs out of depth when the body is turned or mirrored, and a tapering wall against the plate it shares a vertex with in every pose
status: open
opened: 2026-11-30
priority: P2
---

Found by `embed/near-run`, on this unit's base (`embed/verdict-read`
`c2286e8e25`) and unchanged by the unit.

`crates/topo/src/near_run_bodies/rows.rs` builds three plane-faced closed
solids by Euler ops, each with a control whose narrow end stands `5e-8`
(five bands) over a plate. The controls pass tier 3 and the census.
Through `topo::clearance::embedded` over the whole body, at `f64`, with
the default depth and 65,536 cell pairs:

| body (control, `a = 1e-3`) | as built, a hundred units out, non-dyadic | turned 0.7 rad about `(1, 2, 3)` | mirrored across a generic plane |
|---|---|---|---|
| the L | `Embedded` | `Budget { Depth 40 }`, `P` against `step` | `Budget { Depth 40 }` |
| the notch | `Embedded` | `Budget { Depth 40 }`, `P` against a step wall | `Budget { Depth 40 }` |
| the taper | `Budget { Depth 40 }`, `T` against `P` | `Budget { Depth 40 }` | `Budget { Depth 40 }` |

`P` and a step wall share nothing: the wall's lowest vertex hangs five
bands over the plate, so the pair is clear by distance and the walk
does not finish reading it once the body is off the axes. The taper's
`T` and `P` share one vertex. Each is a valid body refused; the pose
dependence says the reading is the walk's and not the shape's.

The taper's row is the first bullet of
`work/embed/a-pair-past-the-band-beside-a-shallow-wedge-refuses-on-its-budget.md`
(on EMBED's tracker branch, 2026-11-24), re-measured here after the
lever changed: it still runs out of depth, in every pose, so that
refusal is not the lever's.

Not traced further: which cell the walk keeps cutting, and whether the
plane arm's presentation of a cell that holds a hanging vertex is what
never decides. `near_run_bodies::the_controls_are_embedded_whole` pins
the poses that hold.
