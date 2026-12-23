---
id: the-booleans-tangent-vertex-section-refuses-without-naming-the-tangency
kind: issue
title: The Boolean refuses a plane tangent to a curved face at a vertex as CurvedBooleanUnsupported, whose words never say tangent
status: open
opened: 2026-12-15
priority: P3
cost: E
---

Found by `oneround/sine-pose` (PR 9005), and left there by the
orchestrator's call: changing a public enum to name a tangency is a
change of its own.

`vertex_section` now finds three things and names them apart. One is
`VertexRefusal::Tangent { face, kind }`: the section's sine at the
vertex is decided Zero at the face's reach, so the plane is tangent to
the face there. The split says so
(`SplitReduceError::TangencyUnsupported`, "the split plane is tangent
to a curved face at a vertex…"). The Boolean does not.

- **The mapping.** `crates/topo/src/boolean/reduce.rs:809`
  (`vertex_refusal`) maps `Tangent` to `BooleanError::CurvedBooleanUnsupported { operand, face, kind }`.
- **The variant.** `crates/topo/src/boolean/mod.rs:3608` renders "the
  Boolean cannot yet work out where one solid's torus face meets the face
  of the other solid it runs into…", which names the pairing and not the
  cause.
- **The cause lost.** A torus slab tangent at its saddle vertex
  (`a_vertex_on_a_grazing_plane::a_slab_tangent_at_a_torus_saddle_refuses_on_the_tangency`)
  reads to the user as an unsupported pairing, where the cause, and the
  recourse (move the plane off the tangency), is the tangency.
- **Why not `BooleanError::TangencyUnsupported`.** It speaks of a glued
  tangency at the classification envelope, so it would misname this.

A variant, or a cause carried by this one, that names the tangency
touches every roster of the public enum (`BooleanErrorKind`, the
façade's tags, the offer rows).

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
