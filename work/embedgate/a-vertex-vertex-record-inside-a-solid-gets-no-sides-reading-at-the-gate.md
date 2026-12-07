---
id: a-vertex-vertex-record-inside-a-solid-gets-no-sides-reading-at-the-gate
kind: issue
title: A vertex–vertex record inside one solid is read as a shared vertex at the gate, and no sides are read at it
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate]
---



## Finding

Found by the record-ties lane (PR 8650), not run against a wrong-sided body.

The gate reads a confirmed vertex–vertex record between two cells of one
solid as a tie (`census::self_ties`, `crates/topo/src/census/ties.rs`).
The injectivity question then reads the two vertices as one shared vertex
(`clearance::PointTies::of_tied`). Tier 3′ confirms the record by the
coincidence of the two points alone (`confirm_vertex_vertex`,
`crates/topo/src/census.rs`). Its side reading (`Reading::Sides`) runs only
for an edge–edge overlap. So nothing at the gate reads how the material
about the point lies: whether the two cones' sectors are disjoint, as
`sweep_self_touch_points` reads them in the discovery direction.

`[topology.tiers]` (Ev, PR 8574) has tier 3′ read the sides at every tie.
This is the record's half of
`a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate`
(on main), which owes the same reading for a point-key tie. One reading at
a tied vertex serves both. `crates/topo/README.md`'s finished-body paragraph
names the gap.

Whether the question's own departure arms at a shared vertex already
refuse a wrong-sided pinch is not traced. Until it is, the gap is a
missing reading, not a known false pass.
