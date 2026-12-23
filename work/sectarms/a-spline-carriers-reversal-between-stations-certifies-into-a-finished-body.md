---
id: a-spline-carriers-reversal-between-stations-certifies-into-a-finished-body
kind: issue
title: A spline carrier that doubles back along its section certifies, and a finished body holds it
status: open
opened: 2026-12-23
priority: P0
cost: M
---

An edge between two surfaces, described as their section on a spline
carrier, may run past a point, back up, and run on, and still certify.
Nothing reads the carrier's sense against the section's between samples.

**Driven on main at 2f980f64a4**, at 1e-6, 1e-9 and 1e-12: a unit cube,
one straight edge described again as the section of its two planes
(`Construct::set_edge_curve`) on a C¹ quadratic whose turns are hairpins
0.8 ε wide.

| the reversal | the door | `topo::finish` |
|---|---|---|
| 0.2, 1e-2, 1e-3 and 1e-5 m, 100, 10 and 2 ε, between two stations | accepts | finishes |
| the same, over the edge's middle station | accepts | refuses, `MixedDihedral` |

Read back off the stored carrier, the 0.2 m reversal backs up 0.2000 m
and stays 0.8 ε off the edge's line.

**What does not stop it:**

- **The carrier's length bound** (`nurbs_span_meter`, `SpanMeterCollapsed`
  in `crates/geom-brep/src/certify.rs`) holds the speed off zero. A
  reversal along the line itself has zero speed at its turn, and a hairpin
  within ε of the line has not.
- **The incidence limbs** hold the carrier within ε of both surfaces, and
  it is.
- **Limb 3** holds the section to one arc in the tube, and it is. How the
  carrier runs along that arc is not asked.
- **Tier 3's dihedral** (`MixedDihedral`, `crates/topo/src/validate.rs`)
  reads the carrier's tangent at seven stations, so it sees a reversal
  only where a station falls on one.

**What is owed:** the carrier's velocity keeps one strict sign against the
section's direction, the cross product of the two surfaces' normals, along
the whole edge: enclosed over each span, not sampled, and cut at a node's
box, where that direction vanishes, as limb 3's enclosure is.

**Not driven:** `mev`, an import and a boolean. No wrong answer downstream
is shown either: a plane cut across the edge refuses
`CurvedEdgeUnsupported`, and refuses the same edge with no reversal.
