---
id: a-crease-closing-folded-at-an-end-vertex-has-no-vertex-reading
kind: issue
title: A crease that closes folded at an end vertex has no vertex reading, so it refuses at rest as unread
status: open
opened: 2026-12-19
priority: P3
cost: M
---

Filed by the contact-reader lane (PR 9514), as C7 states it
(`crates/geom-brep/README.md`, the open-cell paragraph): a crease
whose sine closes at an end of its edge is read one order down there,
and the faces close flat or folded by the sign of the dihedral's cosine
at that end. A flat closing is the edge's alone. A folded one, the
faces' outward normals opposed at the vertex, is the faces' tangency at
that vertex, the vertex's tie ([topology.tiers]), which the vertex
reads and the edge does not.

No vertex reading of that tie exists. So the contact reader's folded
closing (`crate::contact::Contact::Closes`, its cosine decided under
`contact_end_cosine`) is refused by `WedgeWalk::contact_class`
(`crates/geom-brep/src/edge_wedge.rs`, the `Closes` arm) as unread at
`WedgeRung::Span` under `contact_end_folded`: a kernel limit at rest,
never a mixed edge.

No body the constructors build today is known to reach it: the horn
lunes are spindle meridians, whose sine is one along the whole edge.

## The work

Read the tie at the vertex, one order down, as [topology.tiers] keeps a
tied vertex: legal only where that reading is jet-determinate. Then the
edge's folded closing hands its end to that reading instead of refusing.

