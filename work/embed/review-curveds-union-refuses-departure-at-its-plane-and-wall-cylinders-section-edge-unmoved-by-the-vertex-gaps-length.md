---
id: review-curveds-union-refuses-departure-at-its-plane-and-wall-cylinders-section-edge-unmoved-by-the-vertex-gaps-length
kind: issue
title: review_curved's A ∪ B refuses Uncertified(Departure) at its plane and wall cylinder's section edge, and the vertex gap's length does not move it
status: open
opened: 2026-12-20
priority: P2
cost: M
refs: [a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge, main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses]
---


`sweep::all review_arm_vs_reach_probes::review_curved_unions_refuse_departure_at_the_shared_edge_past_the_depth_floor`
(`crates/sweep/tests/review_arm_vs_reach_probes.rs:329`, slow set) asks
the gate over each solid of `review_curved`'s unions at `lb` 0.04. On
`embed/strut-departure` (`04994aa23f` plus the vertex gap's length,
gate profile: dev, opt-level 1, default ε) it reads:

```
[verdict-read] lb=0.04: A ∪ B: Refused(Uncertified { a: FaceKey(1v1), b: FaceKey(6v1), shared: Edge(EdgeKey(1v1)), arm: Departure })
[verdict-read] lb=0.04: B ∪ A: Embedded
```

So the pin fails, because `B ∪ A` is `Embedded`, as GREEN's
`main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses`
says. `A ∪ B` still refuses at the plane `1v1` against the wall
cylinder `6v1`, at their section edge `Edge(1v1)` (the boss's bottom,
`z = −0.3`).

The strut's twin refusal (cylinder `2v1` against plane `5v3` at its
section edge `7v1`) was the vertex concession summing the two axes' gaps
at the seam vertex (`injective.rs` `on_vertex`; the trace is in
`a-curved-cell-parted-at-the-depth-floor-leaves-its-union-refusing-departure-at-the-shared-section-edge`).
Measuring that gap by its length, with the chart's partials over the
rectangle, makes all six strut poses `Embedded`. It leaves this verdict
exactly as it was, both before and after the change and under a scratch
switch with the root of the levered squares. So this refusal has another
cause. Not traced: which cell pair the arm refuses and which
presentation stays `Local`. The same scratch logs the strut was traced
with (presentations at `first_order`, every `Local(None)` site,
`graph_read`'s exits) would name it.
