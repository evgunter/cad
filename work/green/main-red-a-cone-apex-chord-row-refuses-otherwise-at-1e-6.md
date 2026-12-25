---
id: main-red-a-cone-apex-chord-row-refuses-otherwise-at-1e-6
kind: issue
title: Main red at 1e-6: the ball beside a cone's apex refuses on EndRunRead::Off, not the pinned VertexNearConeAxis
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-25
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

## 2026-12-25 (GREEN, lane B, PR 11093)

Bisected locally over main's first-parent merges between the 12-23 nightly
(`d35fffba5b`, green) and the 12-24 one (`b5f71c32d3`, red), mesh's lib at
opt-level 1, ε 1e-6. Not nearpoint's PR 9570: the row passes at its merge
`d9347ca7ce` and at its parent. It turns at PR 9793 (SPLICE, an end the band
reads in its gap owns no meeting, the C5 end rule Ev ruled in PR 9733): passes
at `6f6249ae32`, fails at `c63afe6467`, where the near pose's union refuses
`CurvedPierceEscalated` on `EndRunRead::Off` (decision `SphereRoots`, margin
`9.9999999998e-6`, in the band's gap). On main the decision reads
`EdgeEnd(EndAtFace …)` with the same predicate and margin. The refusal is
the rule PR 9793 lands, so the pin is re-blessed to it, by the refusal's type
and predicate and not by a substring of its debug form. This row closes.
