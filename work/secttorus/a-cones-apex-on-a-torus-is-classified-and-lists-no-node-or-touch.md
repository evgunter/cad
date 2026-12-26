---
id: a-cones-apex-on-a-torus-is-classified-and-lists-no-node-or-touch
kind: issue
title: A cone's apex on a torus is decided a node or a touch at the pose, and the section lists neither
status: open
opened: 2026-12-26
priority: P3
cost: H
---

Filed by SPLITDOOR (`splitdoor/apex-one-home`), whose pierce reads a cone's
apex on a curved face off the pair's section.

## What

`geom_brep::ConeTorusPose` decides a cone's apex on a torus and its form
there, a node or a touch (`KtStance::Apex`), and then answers
`Unmarched::Apex`: no sweep counts the arcs through a node, and the march
does not account an isolated point. So the pair has no section, and the
Boolean refuses:

- where the torus's tangent plane cuts the cone, or the solids cross
  anywhere else, `GermSectionUnbuilt { why: Refused(RoutesToGeneralRung) }`;
- where the tip only rests on the torus,
  `FallbackExtentUnsupported`: the pierce mints no germ, and the
  certificate has no component to read.

Measured at half-angles 30° and 45° on a torus of radii 0.6 and 0.25, the
apex on its outer side, its inner side and a meridian edge, at ε 1e-6 and
1e-9, in both orders.

## Done when

The section lists the apex as the cone pairs do (`pair_section/cones.rs`,
`ConeStance`): a touch as a point beside the other components, which the
certificate then clears at the vertex (`section_cert`
`Component::apex_touch`), and a node with an arc end per ruling.
