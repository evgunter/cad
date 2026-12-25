---
id: a-fate-cut-refuses-a-ring-whose-every-vertex-lies-on-the-new-pieces-boundary
kind: issue
title: A cut of a dropped coincident face refuses a lone vertex that lies on the edge of the piece it divides off, so a Boolean builds or refuses by how its operand was written down
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
---

**Found** driving 694 random documents through main's Booleans and through the head of PR 11156, 11,771 operations on both. `fate::rehome` refuses `ClassificationInvariant`, "a ring of a face a fate cut
divides is placed at none of its vertices" (`crates/topo/src/boolean/fate.rs`, `Limit::RingUnplaced`).

**A user meets it by writing the same solid another way.** Each document is a lump of wedges, united in turn, and the slab `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5]. A wedge is the triangle from the line
`y = 2, z = 1` to the point at angle `a` and distance `q1`, and to the one at angle `b` and distance `q2`, over its range of `x`. `f64`, default ε. (Lengths are rounded to three places here, and the documents were not
rebuilt from them.)

| document | a | b | q1 | q2 | x |
|---|---|---|---|---|---|
| 384 | 135° | 225° | 0.587 | 0.298 | 1.75 to 2.625 |
| | 90° | 180° | 0.518 | 0.267 | 0.5 to 1.875 |
| | 270° | 315° | 0.395 | 0.703 | 0.625 to 0.75 |
| | 0° | 45° | 0.397 | 0.815 | 1.375 to 2.875 |
| 118 | 180° | 225° | 0.489 | 0.814 | 0.625 to 1.125 |
| | 270° | 0° | 0.819 | 0.440 | 0.75 to 1.375 |
| | 0° | 90° | 0.393 | 0.532 | 0.25 to 0.875 |
| 164 | 90° | 180° | 0.821 | 0.431 | 1 to 1.875 |
| | 0° | 45° | 0.348 | 0.390 | 0.75 to 1.5 |
| | 45° | 90° | 0.398 | 0.378 | 0.25 to 0.875 |
| | 270° | 0° | 0.507 | 0.383 | 1.125 to 2 |

- **384, lump less slab**: refuses where each profile starts at its second corner, and builds where it starts at its first, or is started at its third with the wedges united last to first.
- **118, lump ∩ slab**: refuses where the wedges are united last to first, and builds first to last.
- **164, lump less slab, last to first, each profile started at its third corner**: builds on main and refuses with PR 11156, which moves the unions' order and does not touch `fate.rs`. With the lump's three unions joined
  in drawn orders, main itself refuses 400 of 731 of them and builds one body from the other 331.

**Which ring.** In all 400 it is one lone vertex, at `(1, 2, 1)`: a corner of the first wedge's face on the slab's top, minted there for the chords that the cut has still to draw. The piece divided off is the
second wedge's face, which has an edge along `y = 2` from `x = 0.875` to `1.125`. So the vertex lies inside an edge of the new piece. `rehome` asks the ring's own vertices alone which side it is on, and one on the boundary says nothing.
Where the first wedge's chords are drawn first, the vertex is no longer a ring when the second's piece is made. The order of the cuts is that of the lump's edge keys.

**The cut holds the answer.** The vertex is there for kept edges that end at it, and each is still to be drawn as a chord from it. No chord crosses the division, so a point inside such an edge is on the side that the ring is on. Here the
edge to `(1, 1.569, 1)` is strictly outside the piece.

**Built.** `rehome` reads a ring's vertices as before, and where every one lies on the new piece's boundary it asks the middle of each edge at them: the ring's own, and the chords still to draw. They are to agree. `cut` settles every
chord's ends before it draws the first, so that the list can be handed over.

**Done when** the lumps that refuse build the body that the others build, and the three documents build however they are written.
