---
id: a-cut-through-a-filleted-corners-edge-escalates-its-sector-side
kind: issue
title: A cut whose plane passes exactly through a corner edge of a plate filleted round that corner refuses: Escalated SectorSide
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by `export/spiric-fourth-order`, which changes nothing here.

**Measured at ε = 1e-9.** A plate 1 high whose outline is a chord and an
arc of radius 1 has its top rim filleted at 0.1 round both corners. A block
is then subtracted whose side is square to the plate and passes exactly
through the vertical edge at one corner. `topo::subtract` refuses:

```text
Escalated { decision: Coincidence(SectorSide, Moot), .. predicate: "geom_brep::EntersRead::Enters" }
```

with margins between 6.5e-11 and 8.1e-9 in size. It did so in all 9 poses
tried: arcs of 240°, 180° and 120°, each with the block's side turned −20°,
20° and 50° about the corner. (A fillet of 0.05 on the 240° plate refuses
too, at 0°, 10°, 20°, 40° and 60°.) With the side moved 0.02 either way off
the corner, all 18 cuts build.

By reading, and not checked: the fillet's seam leaves the corner's edge
along that edge's own direction, so it is tangent to the cutting plane
there and its side is a second-order reading.

PR 11084's review names a body of this description as one whose cut builds
(`work/export/spiric-step-spline-bound-is-second-order.md`). Its pose is
not recorded, so whether it is one of these is not known.
