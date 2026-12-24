---
id: the-patch-composite-takes-a-patchs-channels-and-its-weight-apart
kind: issue
title: canonical_patch_composite takes a patch's channels and its weight as separate arguments, so another patch's weight on the same cells answers silently wrong
status: open
opened: 2026-12-23
priority: P4
cost: C
---

Found by SECT's `sect/projected-certificate-cost` lane (2026-12-23), as
the sweep for the shape of a door that takes one curve's data in several
arguments related only by its doc.

`compose::patch::canonical_patch_composite(points, weight, form)` and
`PatchSpans::rational_cell_controls(num, den, su, sv)`
(`crates/geom-core/src/spline/compose/patch.rs`) take a patch's three
homogeneous channels and its weight channel apart. Both come from one call
of `SurfaceCertData::bernstein_channels`, which answers them as a pair. A
weight of another cell structure is refused. A weight of another patch on
the same cells is not: it is read as this one's, and the bound is
certified about neither. By inspection: the one production caller,
`crates/geom-brep/src/patch_carrier.rs`, passes one call's pair to both.

What closing it takes: `bernstein_channels` answers one type that holds
the four channels, with the composite and the cell controls its methods,
as `compose::ComposedCurve` does for a curve.
`work/nurbs/the-curve-and-patch-canonical-composites-are-two-hand-kept-copies.md`
touches the same function.
