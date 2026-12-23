---
id: no-page-says-what-the-split-reads-of-a-curved-face-at-a-vertex
kind: issue
title: No page says over which extent the split reads a curved face at a vertex, or what the wall's tangency there claims
status: open
opened: 2026-12-23
priority: P1
cost: M
design: true
---


## The question

The split cuts a body by a plane. At a vertex on the plane its rule (a)
(`topo::splitting::rules::apply_rule_a`) asks how each face there stands to
the plane. For a plane face, PR 9598 made the answer a claim over the face:
`AllZero` or `SomeNonzero`. For a curved face it still compares the plane
with the wall's tangent plane at that vertex, so what it decides is about
the tangent plane and not the wall. Nothing says over which extent that
reading is used, nor what a wall that is tangent there claims.

To settle: what the split needs to know of a curved face at a vertex on the
plane, over which extent, and which claim each of its readers acts on (rule
(a)'s tangent contact and its bend reading, rule (b)'s side, the cone's
apex, the join's pairing). The code's side of it is in
`parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex`,
which waits on this.
