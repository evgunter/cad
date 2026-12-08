---
id: a-glued-circle-with-an-edge-a-strip-beyond-it-escalates-mapped-source-at-1e-12
kind: issue
title: At ε 1e-12, a glued coaxial circle with a notch edge just past the second-order strip faults: an edge's carrier drifts 6–9e-12 from its mapped source (DescriptionUncertified, MappedSource)
status: open
opened: 2026-12-02
priority: P2
cost: M
---


Found by the second delta check on PR 7987 (`tang/circle-locus-arm` at
`38fe05d55`). It is the condition for widening the glue door's reach from
one parting radius back toward the second-order strip.

## The pose

The unit ball in its equal bore through a block, the block notched
`[−3, −0.95] × [−0.3, 0.3]` from `s = √(2k·zero)` above the ball's
equator up. At ε 1e-12, for `k ∈ {81, 90, 100, 120, 150, 200, 300, 500}`
(past the strip `2√(2ρm) + m`, `m = 2·escalate`, so the circle was
glued), at rest and turned:
- A ∪ B, B ∪ A and B ∖ A end in `Euler(DescriptionUncertified { edge 21,
  Escalated { MappedSource, "carrier_matches_mapped_source", margin ≈
  6–9e-12 in (1e-12, 1e-11) } })`, a kernel-fault class;
- A ∖ B builds, and both ∩ are empty.

The n-ary subtracts `[block, notch, ball]` and `[block, notch, cube,
ball]` fault the same way at the step that joins the ball, at `k = 120`
and `300`. Main refuses all of these typed (the circle is not glued
there). At the default ε and at 1e-6 the same band is clean.

PR 7987 narrows the reach to one parting radius (`ρ`, here 1), so these
poses are no longer glued and answer as main does.

## Trace so far (30-minute box, partial)

- The check is `geom_brep::certify`'s mapped-source meter
  (`crates/geom-brep/src/certify.rs`, `mapped_source` and the
  `Resolved::Scaffold` arm). It reads `|C(t) − source(s)|` for an edge
  carrying a declared mapped source (an extruded point or a placed
  segment) at each certificate sample, in the band.
- The error is raised where a restated edge is described again
  (`topo::splitting::finish::rechart_section` maps
  `EulerOpError::DescriptionUncertified`), so an edge split or restated
  after the sweep keeps its declaration while its carrier moved by
  ~10·ε.
- Not yet identified: which edge `21` is (the notch's floor-to-wall
  ruling, or the bore's ruling cut at the notch floor), and why the glue
  (the tangent cover on the bore's faces) changes where it is split. A
  rounding of ~1e-11 at coordinates of order 1 is ordinary at ε 1e-12, so
  the likely cause is a vertex the glued path places on the ruling from
  the circle's side rather than from the edge's own carrier.

## Owed

Identify the edge and the stage that restates it, and make the restated
carrier keep its mapped source (or drop the declaration where the
carrier is restated). Then the reach can come back toward the strip, with
the notch rows sampled densely across `k ∈ [30, 1000]` at all three ε.
