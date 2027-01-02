---
id: the-line-torus-guard-refuses-buildable-coaxial-cylinder-torus-poses
kind: issue
title: The no-crossings guard beside a torus refuses every coaxial cylinder × torus pose, which builds without it: the rod's seam ruling always crosses the circle
status: open
opened: 2026-12-01
priority: P2
cost: M
refs: [dev1-cylinder-sphere-circle-locus-arm, the-line-torus-door-misses-silently-within-the-band]
---


## What

The glue door glues a coaxial cylinder and torus tangent along their
circle (`geom_brep::coaxial_tangent`), and the no-crossings section pass
answers a glued circle pair, except where a torus face of it has a
straight edge of the other operand within reach of its core
(`boolean/ops.rs`, `fallback_section_pairs`, the guard read for GERM's
`the-line-torus-door-misses-silently-within-the-band`). A rod's wall
has a seam ruling, and on a coaxial tangent rod that ruling always
crosses the circle beside the torus, so the guard holds every such
pose.

Measured on review 1 of PR 7987, and pinned by
`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`
`a_coaxial_cylinder_and_torus_refuse_typed` (every op, both orders, at
rest and turned, at ε default, 1e-6 and 1e-12):

- a torus `R = 2, r = 0.5` round a rod of radius `R − r`, and inside a
  rod of radius `R + r`: with the torus first, `FallbackExtentUnsupported`;
  with the rod first, `CurvedPierceUnsupported` (or escalated, turned at
  1e-12), the ruling's touch on the torus unsettled at the crossing
  layer;
- with the guard off, the differences, the common parts and the nested
  union build at their closed forms. The guard is the sound side while
  the line × torus door can miss within the band, so it stays.

A torus in a bore of radius `R + r` is the same pose from outside the
block (`a_torus_in_a_bore_refuses_typed`).

## The work

When GERM's door stops missing within the band, drop the guard and
re-pin these poses at their closed forms. Before then, a ruling that
meets the glued circle can be read off the circle as step 1 reads a
covered edge, which would leave only edges beside the circle for the
guard to hold.

## 2026-12-01 — the guard moved to the glue door (delta check on PR 7987)

The guard now sits at the glue door (`boolean/glue.rs`, `decided_glue`)
and reads every edge that is not a circle
(`an-elliptic-edge-beside-a-glued-torus-circle-refuses-as-a-classification-invariant`).
So these poses are no longer glued, and they are met as main meets
them. `a_coaxial_cylinder_and_torus_refuse_typed` and
`a_torus_in_a_bore_refuses_typed` now pin the split by operand order
(`refuses_by_its_order`):
- with the torus first, `CurvedPierceEscalated`;
- with the rod or block first, `CurvedPierceUnsupported`;
- turned at ε 1e-12, the rod of radius `R + r` and the block first
  escalate instead.

The work is unchanged. Gluing these needs the line × torus door to stop
missing within the band. Then the guard can admit a ruling that crosses
the circle.

## A cone beside a torus is the same pose (2026-12-24)

`geom_brep::coaxial_tangent` reads a cone and a torus too, and a cone's
seam ruling crosses the circle as a rod's does, so the guard unglues
every such pair. Pinned by `a_coaxial_cone_and_torus_refuse_typed`
(`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`): a ring on a
frustum's wall and inside it. The third pose there, a ring under a dish
whose cone's other nappe passes through the tube, is not one the guard
holds: its carriers cross off the circle, so `coaxial_tangent` gives none.

## Merged from `a-rim-locus-tangency-through-two-faces-interiors-mints-no-face-face-row`

The torus in a bore of radius `R + r` (`a_torus_in_a_bore_refuses_typed`) is this row's too. When the guard admits a ruling that crosses the circle, that pose must also mint the face–face row for the circle running through both faces' interiors, as the ball in a bore and the torus on a plate do (C7, `crates/topo/README.md`), and `census`'s `tangent_pair_at_rest` must read the same circle.

## 2027-01-02: what PR 12486 changes here

The line × torus door has no silent answer within the band any more: a line
within 9 ε of the tube is refused on either side of it. So the guard in `glue.rs`
can admit lines, and the poses here can be built and pinned at their closed
forms. That PR leaves the guard as it is.
