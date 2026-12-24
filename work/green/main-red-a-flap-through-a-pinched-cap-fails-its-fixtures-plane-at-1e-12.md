---
id: main-red-a-flap-through-a-pinched-cap-fails-its-fixtures-plane-at-1e-12
kind: issue
title: main red at ε 1e-12: a_flap_through_a_pinched_cap_at_its_vertex_never_holds fails building its fixture (newell_plane_residual escalates at vertex 0)
status: open
opened: 2026-12-15
priority: P2
cost: E
refs: [a-planes-four-walls-at-one-vertex-are-read-by-no-presentation]
---


## Finding (embed/wedge-clears, merged with main at `origin/main` 2026-12-15)

`sweep self_intersection_proves_injectivity::a_flap_through_a_pinched_cap_at_its_vertex_never_holds`
(main's, `6f51564886`) panics at `CAD_TOLERANCE_EPS=1e-12`, at both
scalars' first build, in the fixture's plane:
`test_support_fixtures::plane`'s `newell_plane(..).unwrap()`
(`crates/topo/src/test_support_fixtures.rs`, `plane`) returns
`Escalated { vertex: 0, … predicate: "newell_plane_residual" }`, the
residual enclosure `[-3.2e-12, 3.2e-12]` against the band `zero 1e-12`.
Nothing of the embedding question is reached. It passes at 1e-6 and
1e-9. The row's fixture names no skip at a fine ε; a skip by the
failure's name, as the tongue rows do, or a fixture whose corners sit
on their plane at 1e-12, would settle it.
