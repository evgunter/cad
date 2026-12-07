---
id: a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle
kind: issue
title: A whole spline patch whose collapsed side has no null edge is presented as a plain rectangle, where one with a null edge refuses Collapsed
status: open
opened: 2026-12-07
---


## Finding

Swept by `embedchart/pinned-corner-loft-walls` (§5, the shape "a face's
collapse read from null edges alone"). `present_chart_in`
(`crates/topo/src/injective.rs`) refuses `Unpresented::Collapsed` on a
whole patch (`piece.whole`) only where a local edge is null
(`e.arc.is_none()`). A spline wall whose collapsed side tier 3 placed at
a vertex (`Facts::singular`) holds no null edge there. Its whole-patch
cell is then clipped as a rectangle, and the collapse is read only later,
by the singular-vertex loop (`singular_ends`), which serves a sphere or a
cone. That unit made `Boundary::collapsed` read the placed vertex for the
self-pair. This reader still reads null edges alone.

Not shown to certify anything wrong. Through `embedgate/gate`, every
two-face pair of the pinned-corner lofts was read without a false verdict,
and only the self-pair failed. What is owed is a check: is a whole patch
with a placed collapsed side presented as soundly as one with a null
edge, or should it refuse `Collapsed` the same way (`Boundary::collapsed`
is the one list)?
