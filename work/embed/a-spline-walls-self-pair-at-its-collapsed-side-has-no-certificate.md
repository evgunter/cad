---
id: a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate
kind: issue
title: A spline wall against itself at its collapsed side has no certificate, so every pinned-corner and lune loft refuses CollapsedChart at the at-rest gate
status: open
opened: 2026-12-07
---


## Finding

Found by `embedchart/pinned-corner-loft-walls`, tracing
`work/embedchart/a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero.md`.

A loft wall beside a pinned corner, a hinge's end or a lune is a spline
face whose chart holds a whole side at one point. Tier 3's check 6 places
that point at a vertex (`Facts::singular`), and the face's loop holds no
null edge there. That unit makes the placed vertex one the face shares
with itself (`Boundary::self_vertices`, `Boundary::collapsed` in
`crates/topo/src/injective.rs`). So two cells of the wall that both reach
the side are a touching pair, and `certify_self` refuses
`EngineRefusal::CollapsedChart` at once. Before that unit the pair went to
the distance test, and the exhibit verifier read the two chart points of
the one vertex as a crossing at distance 0.

No arm certifies either kind of pair at the side:
- **Cells apart in the chart, both reaching the side.** `certify_self`
  reads a seam edge's departure only.
- **Cells that meet.** `injective::monotone` reads the hull's Jacobian,
  which is singular along a collapsed side.

So once `embedgate/gate` lands, every body with such a wall refuses
`EmbeddingUncertified { CollapsedChart }` at the finish. The 11 tests the
EMBEDCHART row lists, measured through the gate with that unit's fix: the
7 `mesh` `trimmed::collapsed_rows` rows, `mesh::all` `d9_mesh_goldens`
(2), `editor-core`
`names::emit_sweep::tests::a_loft_with_pinned_corners_is_named_whole`,
and `sweep::all`
`pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`.
The bodies are valid: they mesh, and they pass tier 3.

A candidate certificate (not built): the blow-up at the side. With the
side `u = 0` and its vertex `V`, `S(u, v) − V = u·D(u, v)`, and `D(u, v)`
lies in the enclosure of `S_u` over `[0, u_hi] × [v_lo, v_hi]`.
- **Cells apart.** A plane through `V` whose normal signs `D·n` apart on
  the two cells parts them everywhere but at `V`.
- **Cells that meet.** These want a monotone reading of the blown-up map.

Whose arm this is (EMBED's `certify_self` and monotone arm, or
EMBEDCHART's collapsed-side reading) is the open question in that unit's
report.
