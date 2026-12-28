---
id: main-red-a-cone-apex-chord-row-refuses-otherwise-at-1e-6
kind: issue
title: Main red at 1e-6: the ball beside a cone's apex refuses on EndRunRead::Off, not the pinned VertexNearConeAxis
status: open
opened: 2026-12-24
priority: P1
cost: E
---

## Finding

`near_a_cones_apex_the_count_does_not_grow_as_the_distance_shrinks`
(`crates/mesh/src/chords.rs`, slow set) pins the union of the cone and the
ball at `d = 1e-5` to refuse `VertexNearConeAxis` at ε 1e-6. On main
`0e1abbc94e` alone it refuses there with `CurvedPierceEscalated`, decision
`SphereRoots`, predicate `geom_brep::EndRunRead::Off`, margin
9.999999999836529e-6 in the band (1e-6, 1e-5). The union still does not
build, so what is stale is the pin and the doc that names the refusal.
Which change moved it was not bisected.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p mesh --profile ci
--ignore-default-filter -E 'test(/near_a_cones_apex_the_count/)'`.

The pose's other refusals are in
`work/ssiarith/a-ball-beside-a-cone-apex-misses-a-march-component.md`.

## Done when

The row pins the refusal by its decision, not by a substring of its
debug form, or reads the comparison once the union builds.
