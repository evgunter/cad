---
id: a-cones-solids-part-from-another-gap-when-they-are-turned
kind: issue
title: Two solids with a cone between them part from another gap when they are turned
status: open
priority: P3
cost: M
refs: [11734, 11746]
opened: 2026-12-26
---

The census's check between two solids (`crates/topo/src/census.rs`,
`backstop_face_proximity`) reads a face pair in two ways: the faces' boxes along
the world's axes, then the pair's own directions and depths. Where both faces
are on a plane, a cylinder, a sphere or a torus, each reading takes off the
faces' own error, 2ε a face, and the pair parts from `Kε + 4ε` however it is
turned.

A pair with a face of any other kind (a cone, a spindle, a spheroid, a net, a
fit) is read as before:

- along the world's axes with **nothing taken off**, so it parts from `Kε`. The
  reading names no error, and `docs/DESIGN.md` `[verdicts.apart]` asks that it
  does;
- by the other reading with the sweep's pad, 12ε a face, so it parts from
  `Kε + 24ε`.

So two solids 20ε apart, one of them a cone, pass where they are square to the
world's axes and not where they are turned, which `[placement.frame]` says no
answer may do. Neither reading passes two faces that touch.
`crates/sweep/tests/cross_solid_apart.rs`,
`a_cone_parts_from_another_gap_when_it_is_turned`, holds both gaps.

**Done** when both readings take off one derived error for each kind, which
`the-solids-separation-keeps-the-sweeps-pad-on-a-cone-and-three-other-kinds`
derives, and that test holds one gap for both poses.
