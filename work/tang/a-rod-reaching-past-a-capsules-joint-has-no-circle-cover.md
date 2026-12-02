---
id: a-rod-reaching-past-a-capsules-joint-has-no-circle-cover
kind: issue
title: A coaxial rod starting from a capsule's joint circle refuses at the crossing layer, its bottom rim on the joint edge
status: open
opened: 2026-11-30
priority: P2
cost: M
---


## What

The one-profile capsule (tube `z ∈ [0, 2]`, radius 0.5, half ball on
it, the joint authored as the side's tangent continuation) unioned
with a coaxial rod of its radius, whose wall continues the capsule's,
refused at the crossing layer whenever the rod reached past the joint
circle. Pinned by
`crates/sweep/tests/tangent_cover_on_cylinder_pairs.rs`
`a_rod_continuing_the_capsules_wall_past_its_joint_builds_but_from_it`.

| Rod | capsule, rod | rod, capsule |
|---|---|---|
| `z ∈ [−1, 2.25]`, into the half ball | `CurvedPierceEscalated { ArcCylinderRoots }` | `CurvedPierceUnsupported` |
| `z ∈ [1, 3]`, over the half ball | `CurvedPierceEscalated { ArcCylinderRoots }` | `CurvedPierceUnsupported` |
| `z ∈ [2, 3]`, from the joint | `CurvedPierceEscalated { ArcCylinderRoots }` | `CurvedPierceUnsupported` |
| `z ∈ [−1, 2]`, ending on the joint | builds | builds |

The half ball is tangent to the rod's wall along the joint circle and
lies inside the solid rod, which is a global side
(`boolean::tangency_certifies_side` admits sphere × cylinder). But the
glue door glues no `Tangent` or junction for that pair, so the cover
(`GluedPairs::cover`) has no entry for it, and the half ball's edges
ending on the rod's carrier keep the frontier door.

## Measured (2026-11-30, `tang/strut-cover-cylinders`)

A probe that certified the pair from the capsule's own
`TangentIntersection` edge (the retired strut source widened to
sphere × cylinder) moves all six refusals to the join's door,
`CurvedBooleanUnsupported` (`sect/cylinder-sphere-germ-pair-has-no-join-lane`):
the sphere face when the capsule is A, the rod's wall when the rod is
A. Nothing builds. So two doors stand: the cover needs a circle source,
from the glue door gluing this rim tangency by value; then the join
needs its cylinder × sphere lane.

## The work

Find why the glue door's rim routing glues no tangency between the
half ball and the rod's wall (and what it glues for the rod ending on
the joint, which builds), and glue it there. The witness is this pin moving to
`CurvedBooleanUnsupported`. The build waits on the join lane.

## 2026-12-01 — two of the three poses build (`tang/circle-locus-arm`)

The glue door now glues a coaxial pair tangent along the circle its
pose reading certifies (`geom_brep::coaxial_tangent`), so the half ball
and the rod's wall glue `Tangent` along the joint circle and the cover
has its entry. Into the half ball and over it, the union builds in both
member orders at its closed form, tier 3 and 3′ valid, with no record.

What remains is the rod **from the joint** (`z ∈ [2, 3]`): its bottom
rim lies on the capsule's joint edge, and both orders still refuse at
the crossing layer (`CurvedPierceEscalated { ArcCylinderRoots }`, margin
about −2e-9 at the default ε, capsule first). The rim rides the
capsule's own `TangentIntersection` edge, the circle the glue reads, so
the arc × cylinder lane meets a circle lying on the partner's carrier
and reads its roots in band rather than as the ride. The work is that
reading: an edge on the glued circle is ON the partner, not a root.

## 2026-12-02 — the rod into the half ball refuses again (PR 7987's second delta check)

The glue door's reach is now one parting radius (`glue::decided_glue`).
The rod **into the half ball** has its top rim `R/2` from the joint
circle, within `R`, so the circle is not glued and the pose refuses as
it did before PR 7987 (`CurvedPierceEscalated { ArcCylinderRoots }`). The
rod ending on the joint and the rod over the whole ball still build.
Building the rod into the half ball again waits on
`a-glued-circle-with-an-edge-a-strip-beyond-it-escalates-mapped-source-at-1e-12`,
the condition for widening the reach.
