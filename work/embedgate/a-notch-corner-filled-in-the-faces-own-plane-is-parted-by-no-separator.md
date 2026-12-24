---
id: a-notch-corner-filled-in-the-faces-own-plane-is-parted-by-no-separator
kind: issue
title: Two faces in one plane, one filling the other's corner along two recorded edges, refuse Departure at the corner
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10663
priority: P1
cost: C
---


## Finding

Three bodies of topo's
`boolean::holdings_rows::every_brick_booleans_face_holds_only_member_faces_on_its_plane`
are refused at the at-rest gate, `Uncertified { Departure }` at a vertex. The
test passes, as it skips an operation that refuses. All three are valid: a
plate less a slot, joined to a brick laid against the plate's side past the
slot's corner.

**Shape.** The plate's side and the brick's lie in one plane. The brick's
fills the slot's corner in the plate's, so the two meet along both the
corner's lines. The Boolean records it: one edge tied whole, the other along
part of a line, and the corner's two vertices tied. The ties are read.

**Where it stopped.** In a cell pair at the corner
(`crates/topo/src/injective.rs`):
- `planes_through` offers a pair near two shared lines the plane of the two,
  which here holds both faces and signs neither;
- the plane through one line parts the piece on that line, but the partner's
  other piece rests on the other line and touches the first at the corner
  alone, so presented against both edges at once it is not signed.

No one line parts the two, as one face turns more than half way round.

## Answer

`injective::parted_edge_by_edge`: each piece of one face against the whole
partner presented on that piece's own edge alone.
