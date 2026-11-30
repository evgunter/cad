---
id: a-rod-reaching-past-a-capsules-joint-has-no-circle-cover
kind: issue
title: A coaxial rod reaching past a capsule's joint circle refuses at the crossing layer: no glue covers the half ball against the rod wall
status: open
opened: 2026-11-30
priority: P2
cost: M
---


## What

The one-profile capsule (tube `z ∈ [0, 2]`, radius 0.5, half ball on
it, the joint authored as the side's tangent continuation) unioned
with a coaxial rod of its radius, whose wall continues the capsule's,
refuses at the crossing layer whenever the rod reaches past the joint
circle. Pinned by
`crates/sweep/tests/tangent_cover_on_cylinder_pairs.rs`
`the_capsules_joint_refuses_at_the_crossing_layer`.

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
