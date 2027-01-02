---
id: a-limit-of-the-kernel-at-a-line-and-a-cone-is-told-as-a-touch
kind: issue
title: A cut that refuses for a cone's apex past the rounding reach says an edge touches a face
status: open
opened: 2027-01-02
cost: E
priority: P2
---

## What happens

A straight edge, or a ray, is read against a cone only where the cone's
apex stands within the band's rounding reach of it
(`implicit::apex_within_reach`: 2,533 km at 1e-9, 3.5 km at 1.37e-12).
Past that, both readers refuse as a limit of the kernel
(`PoseRefusal::KernelLimit`). A user never reads so:

- **An edge**: `crates/topo/src/boolean/reduce.rs:8307` maps the limit to
  `WhyReading::Limit`, which leaves the span unsettled, and the cut ends as
  `CurvedPierceUnsupported { trim: None }`: "an edge touches or crosses a
  face. Recourse: move the geometry".
- **A ray**: `crates/topo/src/solid_contain.rs:4701` (`cone_door`) maps every
  refusal of the pose to `RayFault::Graze`, so a point's query can only end
  as rays that all grazed. By inspection: no body was found that ends there.

## Shown by

At ε 1e-9, a boss of 1 m whose side moves 2e-7 a metre, less a block buried
0.7 m inside it. Nothing of the block touches the boss, and moving it does
not help. The recourses that do are a coarser ε, a shorter reach to the apex
(more draft), or a cylinder in the cone's place.

## What is missing

No refusal of a Boolean says "the kernel's limit" for a straight edge.
`SplineCrossingUnsettled` carries `Unsettled::KernelLimit`, and speaks of
spline edges and faces only.

## Done when

The cut above refuses naming the cone, its apex's distance and the reach,
with a recourse that works, and a ray past the reach ends as that and not as
a graze. A row holds each.
