---
id: main-red-a-tangency-to-a-rods-wall-is-refused-at-the-insert
kind: issue
title: Main red: a_tangency_to_a_rods_wall_is_unproven fails, since the host's boss names a face by a node that is the part's
status: open
opened: 2026-12-30
priority: P2
cost: E
---

`editor-core::all a_document_sweeps_along_a_screw::a_tangency_to_a_rods_wall_is_unproven`
is red on main `720795aa4b8`, run alone and in a run of every editor-core row
(2026-12-30). It is on the slow list, so no PR's CI shows it. It has no other
row.

It panics where the test inserts a node (`tests/fixture/mod.rs`, `step`), with
`DeclareNamesMissingNode`: the name is a face, a `Lateral`, and its `minter` is a
node that the document does not hold.

**Read, and not traced**: the test asks twice, once in the rod's own document
and once in a host that holds the rod as a part. `traced_on_a_rod` gives both the
same `wall` name, which is minted by the part's own node. That is the host's
missing node. If so, the test has to name the wall as the host sees it, through
the instance, and what it asks, that the row is unproven, stands.
