---
id: a-planar-piece-in-band-refuses-a-self-touch-its-sectors-read
kind: issue
title: A planar face whose piece at a self-touch is in band refuses it, where the face's sector there reads
status: closed
opened: 2026-12-23
closed: 2026-12-25
priority: P2
cost: M
---

## Finding

`census::self_touch_verdict` reads a link of planar faces by their pieces
(`link::face_piece`): the part of each face visible from the point. A piece
needs more than the touch does. Every other vertex and edge of the face has
to be placed about the point, and one in band refuses the touch
`PieceInBand`. The faces' sectors (`FaceSector::tangent`) need the corner's
two edges alone, and are read only where a face or an edge is curved.

Measured on `sweep/tests/near_tangent_pierce_poses.rs`, f64, ε = 1e-6: the
unions of `w345 nt e1 a4 d1e-7` refuse `PieceInBand` at `(2, 0, 1)`, and the
sectors there read `Rest`. The same at one of the two pinches of
`w345 nt e1 a12 d1e-7`; at the other the sectors read `InBand` too, as they
do at the poses whose tilt is ε exactly.

## Not known

- Whether those bodies should pass. Main's census reads another meeting of
  the `a4` unions in band beside this one, so the refusal may be theirs
  either way.
- What the sectors would pass that the pieces now refuse, over the
  self-touch rows.

## Repair shape

Read the sectors where the piece is in band, as `Link::tangent_of` reads any
face, and never where the piece decided. That turns a refusal in band into a
verdict, so weigh it before building.

## 2026-12-25: built (CENSUSREAD, `censusread/record-sides`)

A touch that the faces' pieces leave in band is read again with each planar
face as its whole sector (`link::Faces::in_turn`), and keeps the pieces'
cause where the sectors do not decide either. The one ladder serves a touch
of one solid and of two. The argument is in `crates/topo/src/link/README.md`,
"A planar face at the point".

It was needed at the gate, which now reads a solid's recorded points: at the
least ε two valid builds had refused `PieceInBand` and build again
(`sweep near_tangent_pierce_poses::the_edge_and_twin_witnesses_build`, and
`self_intersection_proves_injectivity::the_plate_built_far_off_the_origin_is_told_a_finding_at_interval`).
