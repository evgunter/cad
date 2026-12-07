---
id: a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero
kind: issue
title: A spline wall against itself at a collapsed side tier 3 placed with no null edge read as crossing at distance 0, its two chart points of the one vertex left to the distance test
status: closed
closed: 2026-12-07
pr: 8720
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

## Traced (2026-12-07, `embedchart/pinned-corner-loft-walls`)

The row's guess is refuted: the pair is one wall against **itself**, not
two walls. The wall's loop has three edges and no null edge on its
collapsed side. Tier 3 placed the side's vertex (`Facts::singular`), but
`Shared::of(same)` (`Boundary::self_vertices`) did not read it, so two
cells reaching the side from apart in `v` went to the distance test. Its
exhibit verifier then read the vertex's two chart points as a crossing at
distance 0: a false `Crosses`. Fixed: the placed vertex is one the face
shares with itself, and the pair refuses `CollapsedChart`. Through the
gate, the 11 tests now refuse `EmbeddingUncertified { CollapsedChart }`.
The certificate that would build these bodies is
`work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`.

## Closed (2026-12-07, PR 8720)

`Boundary::collapsed` names tier 3's placed singular vertices, and `self_vertices` names `collapsed`. A spline wall's self-pair at its collapsed side now refuses `CollapsedChart` instead of reading a false `Crosses` at distance 0.
- No new concession. Census +0, and the tour is identical.
- Dual Opus review, both APPROVE-WITH-FIXES, with all fixes applied.
- The 11 gate tests now refuse by name, and wait on EMBED's `a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate` (P1/H).
- The re-pin coupling is on EMBEDGATE's log.
- Review found a possible pre-existing false certificate: `a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle` (P1/M). It must be traced before EMBED's certificate lands.
