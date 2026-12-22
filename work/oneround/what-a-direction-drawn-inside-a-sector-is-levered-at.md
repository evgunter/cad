---
id: what-a-direction-drawn-inside-a-sector-is-levered-at
kind: ruling
title: what a direction drawn inside a sector is levered at, and whether its side of a face's plane is capped at the face
status: closed
opened: 2026-12-05
pr: 8972
closed: 2026-12-16
---



Raised by the dual review of PR 8333 (`the-links-cone-takes-the-departure-record`),
which found a class of valid bodies that the unit's base decides and
its head refuses.

**The body.** A box edge 0.3 long lies just off the wall of a post of
height `h`. The base decides it from a lift of 1.7e-8 whatever `h` is;
the head only from `3e-9 / h`, so at `h = 1e-4` an edge 17 µm off the
wall is refused. The refusing decision is a turn between the box edge
and a direction drawn in the wall's sector (where another face's plane
cuts it), read at the post's short edge `h` because the head gave a
drawn direction the lesser of the extents of the two edges it was drawn
between. The wall runs 1.6 along that direction, and the base read it
there.

**How the head came to read it so.** The orchestrator's ruling of
2026-12-05 11:52Z ("a drawn direction takes the arm of what it was
drawn between"), logged as changing no approved sentence. It rebuilt
the clause "takes that lever", which PR 7634's first text had
(`82762ba6bc`) and which was struck after Ev's question
(`7a2fc7f949`). The standing sentence still admits that reading
through the words "that same part".

**The questions.**

1. What `crates/geom-core/README.md`'s consumed-extent bullet says a
   direction drawn between two others is levered at.
2. Whether a verdict on such a direction's side of a face's plane,
   where the direction lies over that face, is levered no further than
   the face runs along it (the cap). The base read a plane at any
   distance; the cap newly refuses an edge lying over a face within
   the band along the face's whole run and decidedly off its plane only
   past the face's end.

**What the designers recommend** (two, agreed after four rounds; the
PR's body carries each one's section): the sentence reads the face the
direction lies in, as far as that face runs along it (in a wedge of two
edges, to the segment joining their far points), and says outright that
it is not the lesser of the two; the cap is a separate sentence, both
leaning to it, Ev's because it refuses bodies the base decided.

**Built before the answer** (PR 8333's fix pass; the log's entries of
2026-12-05 19:55Z and 2026-12-11): the extent above, minted by the
wedge; planes read as the base read them. It leaves two bodies of one
reviewer's battery refused where the base decided them, the base having
read a half plane 9% past its face's farthest point.

## Closed

Ev answered on PR 8972. Decision 1 (a drawn direction reads the extent it is used over, as far as that runs along it: the chord joining the two extents' far points, not their lesser) was approved on 2026-12-12, reordered principle-first, and merged with PR 8972 on 2026-12-16 (`c99d86a8c4`). Decision 2 (the cap at the face) was approved on 2026-12-16 and is built as its own unit, `a-directions-side-of-a-faces-plane-is-levered-no-further-than-the-face-runs`.
