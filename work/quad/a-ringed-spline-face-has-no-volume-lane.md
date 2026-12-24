---
id: a-ringed-spline-face-has-no-volume-lane
kind: issue
title: A spline face holding a ring has no volume lane, so a boolean that walls an island off a lofted wall refuses VolumeUncomputable
status: closed
opened: 2026-11-25
priority: P0
cost: M
closed: 2026-12-24
---


Filed by INSIDE's `inside/ray-spline-face-arm`, whose ray test lets the
booleans below reach the result's measurement for the first time.

`topo/src/props.rs` (the per-face arm that reads a face's loops, at
`reads_rings`) refuses `MassPropsError::RingOnCurvedFace` for any face
with more than one loop whose surface is not a cone, cylinder, plane,
sphere or torus: a NURBS or `Approx` face holding a ring has no volume
lane. Measured at ε 1e-9: `sweep`
`a_partner_across_a_lofted_wall_is_joined_on_its_section_value`'s brick
wholly inside the loft prism's flat wall (`prism ∪ brick`, `prism ∖ brick`)
and its two-pronged fork (`prism ∪ fork`) pass the join and the
inside/outside test and refuse `ResultInvalid { findings: NotFinished {
VolumeUncomputable { source: RingOnCurvedFace { face } } } }`, the face the
wall the island was walled off.

The row is whether the spline face's volume lane can read a second
loop (the analytic lanes read every loop's Green form), or whether a
walled-off island on a spline wall needs a lane of its own. Not
measured past the refusal.

## 2026-12-21: a seamless spline tube refuses here too (RESTFRONT)

Measured by RESTFRONT's `restfront/spline-closed-channel` on its
merge base `73c398b400`, ε 1e-9, `f64` and `Interval`: a seamless spline
tube built through the public Euler doors (a net closed in `u` between
a floor rim and a roof rim, each once round it;
`crates/topo/tests/a_seamless_spline_tube_reads_its_sense.rs`) passes
tiers 1 and 2 and refuses tier 3 only at check 7,
`VolumeUncomputable { source: RingOnCurvedFace { face } }` on its wall:
its second rim is a ring. Past that guard the rectangle lane would
refuse it as well (`props::quad_lane::trim_rectangle`: "a NURBS-face
boundary winds a period of its chart"), so a lane for this class reads
loops that wind, not only rings. That row pins the refusal as the only
finding on the honest tube, so it goes red when the lane lands.

## 2026-12-24: raised to P0 (SECTARMS's orchestrator)

A boolean that leaves a ring on a lofted wall is a normal verb on normal
geometry, and every one refused.

## Closed (2026-12-24, `sectarms/a-ring-on-a-spline-face`)

The trimmed lane reads every loop of a spline face: Green's sum runs over
the rings' chords as over the outer loop's. The face's loops are first
shown to bound one region (`topo::spline_trim::loops::one_region`): each
ring placed inside the outer loop in its cover, wound against it, no two
loops within the band of each other along the wall, and no ring inside
another. What is not shown is refused by name. The brick and the fork
above build in every operation. The seamless tube's loops wind the chart
and are `a-spline-face-whose-loops-wind-its-chart-has-no-volume-lane`.
