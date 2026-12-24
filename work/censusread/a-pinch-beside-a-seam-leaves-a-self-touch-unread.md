---
id: a-pinch-beside-a-seam-leaves-a-self-touch-unread
kind: issue
title: A face pinched at a self-touch by an edge that is also a seam leaves the touch unread
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`census::tangent_sectors` reads a face held inside two edges tangent at the
point as two horns. Where one of the two edges is a seam, with a face of the
same carrier and sense across it, the horns are strips of one larger sheet.
`second_order::joined` joins sectors, and a horn is none, so the strip stays
apart and the touch refuses `Curved(Unreadable)`. The same body without the
seam reads. No verdict is turned over: a rest or a crossing becomes unread.

Two bodies, both in `a_face_pinched_at_a_seam_never_reads_against_its_whole_sheet`
(`crates/topo/src/census/self_touch_curved.rs`):

- **Two thorns tip to tip, their curved face cut along a third circle.** Every
  face is horns. The seam's bend lies on the line between its neighbours'
  bends, so the thorn's section, a triangle, gains a corner of half a turn.
- **A block whose bored rim is tangent to a seam across its top.** The strip's
  horns stand between the top's half plane and the bore's wall.

No body an operation builds has been seen to do this.

## Repair shape

Join a horn to what is across its seam as a sector is joined: two horns along
one seam are the horn between their outer edges, and a horn beside a half plane
is that half plane, bounded by the horn's other edge. `Horn` would carry its
face's surface key, as `Tangent` does.
