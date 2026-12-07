---
id: a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero
kind: issue
title: A pinned-corner loft's walls beside a collapsed side read as crossing at distance 0 at the at-rest gate
status: dispatched
branch: embedchart/pinned-corner-loft-walls
opened: 2026-12-06
priority: P1
cost: M
---

## Finding

Measured on `embedgate/gate` (main merged 2026-12-06) by the census in `the-at-rest-gate-certifies-embedding`'s `## Measured (lane C, 2026-12-06)`, harness `embedgate/gate-measure`.

A loft with a pinned corner, whose collapsed side meets at a strut
(`sweep::loft`, `Lofted::finish` through `T::leaf`), reads
`Embedding::Crosses` between two of its NURBS walls at distance 0. That
is the two walls beside the collapsed side, meeting where the collapse
puts them together. The gate refuses `BoundaryMeetsItself`, and
`LoftError::SelfIntersecting` names the walls. The bodies are valid:
they mesh, and they pass tier 3.

11 tests: `mesh` `trimmed::collapsed_rows` (7 rows),
`mesh::all` `d9_mesh_goldens` (2),
`editor-core` `names::emit_sweep::tests::a_loft_with_pinned_corners_is_named_whole`,
`sweep::all` `pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`.
The cheapest to trace is `trimmed::collapsed_rows::every_collapsed_side_the_loft_builds_meshes_at_a_fine_chordal`
(0.23 s). Not traced to a cell. The likely reading: the two walls share
the collapsed side's vertex but no edge there, and the question measures
their meeting along the strut as distance. That needs checking.
