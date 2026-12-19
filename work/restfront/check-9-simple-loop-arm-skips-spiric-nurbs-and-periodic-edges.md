---
id: check-9-simple-loop-arm-skips-spiric-nurbs-and-periodic-edges
kind: issue
title: check 9's simple-loop arm skips a planar loop's Spiric, NURBS and periodic edges, so a loop meeting itself along one is not seen
status: open
opened: 2026-12-19
priority: P3
cost: M
refs: [tier3-never-checks-a-planar-loop-is-simple, validate-tier3-curved-boundary-containment]
---


The residue `tier3-never-checks-a-planar-loop-is-simple` left, filed
as it was disclosed.

Check 9's simple-loop arm (`topo::loop_simple::loop_self_contact`,
called from check 9's face loop in `crates/topo/src/validate.rs`) reads
every two edges of one loop of a planar face through
`geom_brep::curve_pair::meet`, but only where both carriers are a
`Line`, `Circle` or `Ellipse`: an edge whose `CurveKind` is `Spiric`,
`Nurbs` or `Periodic` is skipped. For those kinds the reader's table
(`geom_brep::curve_pair::method`) answers `Method::Walk`, the certified
walk, whose cost no closed form bounds, and the arm runs on every planar
face of every validated body. So a planar loop that crosses or touches
itself along a spline profile edge or a torus section's spiric edge
validates.

What would close it: read those pairs through the same `meet` (it
already walks them), behind a cost bound the arm can afford, e.g. only
on pairs whose boxes meet away from a shared end, or with a cap on the
walk's pieces that escalates past it. A row: a planar sheet whose loop
carries a NURBS edge through one of its own vertices.

A face on a non-planar surface is not read by the arm at all; that half
is `validate-tier3-curved-boundary-containment`.
