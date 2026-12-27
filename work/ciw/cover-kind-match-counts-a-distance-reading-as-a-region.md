---
id: cover-kind-match-counts-a-distance-reading-as-a-region
kind: issue
title: cover-kind-match counts a kind match whose arm names a distance reading as a region read
status: closed
opened: 2026-12-18
closed: 2026-12-27
---


`scripts/gates/cover-kind-match.sh:20` counts an `arm` site where a
`Surface`/`Curve3` kind is matched in a pattern whose arm names "a
distance", among other region words. Such an arm can be reading the
signed distance from a surface, which is a reading of the geometry, not
a region an entity occupies. That reading has no cover to move into.

The conic distance walk hit this (`oneround/conic-distance-walk`). In
`crates/geom-brep/src/conic_distance.rs`, `walk` matched its own
`Surface` enum, `conic_distance::Surface`, not `geom::Surface`, and the
arms built the walk's jets from the conic's distance δ to the surface.
`ConicDistance::step_per_metre` matched the torus kind and read
`conic.speed_hi()`. The gate counted 3 sites against a base of 0.
`curve_face/circle_torus.rs`'s `torus_method` arms rose from 1 to 3
because the call they make was named `distance_walk`.

The unit cleared both without raising the base:
- The walk now asks `Surface::steps_the_quartic()`, the torus's radii
  or `None`, and hands the radii to `step_per_metre`.
- The wrapper took back main's name, `torus_walk`.

Each change says what it decides, but a later reader of δ will meet the
same count. The question for the gate: should "a distance" count only
where the arm reads a bound on a region, such as a point's distance
range over an entity? A signed distance at one point would then not
count. The gate is not changed here.

## Closed (2026-12-27): the gate is deleted

Ev, on PR 11690: "yes, and you can probably get rid of that cover-kind-match
check, or if it's tracking things to fix in the future then just file rows
for them instead". So no gate counts a distance reading. Of the 294 sites that
it counted at its end, 239 were false alarms, many of them of this kind.
