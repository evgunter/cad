---
id: a-spline-carriers-reversal-between-stations-certifies-into-a-finished-body
kind: issue
title: A spline carrier that doubles back along its section certifies, and a finished body holds it
status: closed
opened: 2026-12-23
closed: 2026-12-23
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

No wrong answer downstream is shown: a plane cut across the edge refuses
`CurvedEdgeUnsupported`, and refuses the same edge with no reversal.

## Closed (2026-12-23)

**Who could reach it**, driven on main:

- **An edge described on a pair** (`OnPair`) with a spline wall: the
  certificate proves incidence and no tube, so it accepted reversals of
  2 ε to 20 cm, and with its images minted anew `topo::finish` finished
  the body at 2 ε, 1 mm and 5 cm.
- **A strut of `mev`**, on the same carrier as the described edge.
- **A second turn round a closed section** certified, at two turns and at
  one and a half. In a body on a cylinder `finish` refused it
  (`AzimuthPeriodExceeded`). **Where neither face has a period, the body
  finished with a wrong volume:** on main at 76b0517c7, at 1e-9, a lens
  between a plane or a flat spline patch and a spline bowl, one of its
  rim's three edges going round once more, read 0.7854 with a pad of
  2.4e-4, twice the true π/8.
- **The kernel's own march**: it laid a carrier that doubled back by
  5.2 ε at ε 1e-6
  (`a-branch-beside-a-close-crossing-refuses-its-uniqueness-tube-at-1e-6-since-pr-9418`).
- **An import did not**, in what was driven: an edited file's edge came
  back described as its wall's row, or retraced from the section.

**What holds it now.** Limb 3's tubes read how far the carrier falls back
along the section (`crates/geom-brep/src/ssi/onward.rs`), against every
direction that the section takes beside each part of it, enclosed over the
whole carrier, and whether it runs past its own start again. More than ε
refuses, typed; up to ε is not backing up. A carrier may also run back
while it crosses the room it has beside the section, on a C¹ cubic with no
hairpin: a reading of each span along its own tangent let 53 ε and 397 ε
of that into a finished cube, and this one refuses it.

**What is left** is every description with no tube, the `OnPair` prism
above among them:
`work/sectarms/an-edge-on-a-chart-image-or-row-may-run-back-along-itself.md`.
