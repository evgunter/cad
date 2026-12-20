---
id: a-fillet-side-arc-records-its-radials-once-a-tangent-arc-pair-validates-over-a-box
kind: issue
title: A fillet's side arc records its radials, once a tangent arc×arc pair validates over a box
status: parked
opened: 2026-12-20
priority: P2
cost: M
blocked_on: [a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box]
refs: [fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction]
---


Split from `fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction` (2026-12-20, BOXFINISH orchestrator), whose unit
(PR 9646) stopped before recording anything here.

**What is wrong.** An `arc_fillet` side arc and the `Center` arcs
record no radial, so validation mints `(v − c)/‖v − c‖` as a quotient
of two points (`crates/profile/src/path.rs` `side_arc`,
`center_arc`). For a side arc the vertex is built as `c + R·unit`,
so the unit is the construction's own value and is what should be
recorded (the 2026-11 ruling in `work/boxfinish/log.md`: "a projected
end is `c + r·u`, so `u`, root and all, is what proved it").

**Why it waits.** No fixture validates a side arc over a macroscopic
box. A side arc and its fillet arc are an adjacent tangent arc×arc
pair, and validation reads their shared vertex through
`carrier_circles_external` then `arc_span`, whose margin widens as
the box squared: refused from a box of `1e-5` on the circle's point,
`1e-4` on its centre or the fillet radius, ±4.6e-4 at `1e-2`
(PR 9646's table, on `a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box`). Neither margin reads a radial, so a
recording cannot be measured until that pair validates. `a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box`'s
"shared vertex from the loop's structure" would close that stop.

**Open before recording:** whether `Facts::Registered` may hold a
unit taken through a root (`spoke/‖spoke‖`) where the vertex is built
from it, the question
`one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none`
raises for its minted half.

`Center` arcs and off-axis hops hold no direction their construction
keeps, so nothing is recorded for them; their width is the geometry's.
