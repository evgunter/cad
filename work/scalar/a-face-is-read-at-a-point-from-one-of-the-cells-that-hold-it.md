---
id: a-face-is-read-at-a-point-from-one-of-the-cells-that-hold-it
kind: issue
title: A face's cone at a point is read from one of its cells there, so a corner on another of the face's own edges can read as no shared area
status: open
opened: 2026-12-26
priority: P1
cost: M
---

`census::face_cone` (`crates/topo/src/census.rs`) says what a face holds about
a point of its closure, and takes the one cell of the face that `contain` placed
the point on: its inside, one edge, or one vertex. A face may hold a point in
more cells than one, and the bounds that the others give are then not read. All
of what follows is at ε 1e-9.

## What reads wrong today

**A corner of the face on another of its own edges.** A cap over `y` from 0 to 3
has a notch cut in from `y = 3`, whose tip lies inside the edge along `y = 0`.
Two wedges with a corner at the tip share nothing with the cap: one in the
notch, and one below `y = 0`. With the tip read at its vertex, the wedge below
reads `Some(true)`. With it read on the edge, the wedge in the notch does.

**A wrong `Ok(false)`.** `planar_interiors_meet` calls its `false` a certificate
that two faces' interiors do not meet. It answers `Ok(false)` of a triangle of
3 m² that lies wholly in the face, where each of the triangle's three corners is
at such a tip, for each of the 23 outline vertices that the loop can start at.
Outline of the face: (-5, 6), (-5, -4), (2.5, -4), (2.5, -2), (0.5, -2),
**(0, 0)**, (-0.5, -2), (-3, -2), (-3, 1), **(-2, 1.5)**, (-3, 2), (-3, 3),
(-2, 3), (-2, 0), (2, 0), (2, 3), (3, 3), (3, 2), **(2, 1.5)**, (3, 1), (3, -1),
(5, -1), (5, 6). The tips are in bold, and the triangle is on them.

**Two edges that touch inside both** (the review of PR 11305). Two discs of
radius 0.5 and height 1 about (-0.5, 0) and (0.5, 0), joined by a plate, are one
solid of 6 faces with no vertex where they touch, and
`validate_pseudomanifold` passes it. A wedge of 40 degrees set on top with its
corner there, as an assembly, rests on it. `VertexOnEdge` findings, of which
there should be none:

| the plate is joined | wedge over the left disc | over the right |
|---|---|---|
| second | none | 2 |
| last | 2 | none |

The answer turns on which arc `contain` meets first.

**Two vertices of one face at one place, each with its own `PointKey`.**
`face_cone` finds a vertex's other passes by the key (`Geo::same_point`), so a
pass at the second vertex is not read. A slab's outline over 0 to 90 degrees at
the origin, with a notch cut to it from 40 to 50, passes it twice. With the two
points left apart, a wedge of 7 degrees from 45 (its last 2 on the face) reads
`Some(false)` at the one vertex, and one from 10 (wholly on it) `Some(false)` at
the other. With the points made one, both read right.

## What it costs today

**No body that is wrong was seen to pass.** The slab of the 3 m² triangle was
built by ops (volume 77, its three touches on the record, clean at rest), and a
block of that triangle was set in it four ways: flush on top, flush at both
ends, through it and clear of both flats. Side by side, `finish_assembled`
reports each overlap: `SameSideInterference` where they are flush,
`TouchInterference` elsewhere, and unrecorded contacts. Each of the ops on them
that builds gives the right volume. Main at `188a3a73f57` answers the same,
line for line. `joined_rest` still answers `Rests` of the triangle standing on
the slab: `rest_witness` finds the area before the wrong `false` is asked for.

So nothing downstream relied on the wrong answer in what was tried. That is
**one shape at one tolerance**, with and without holes. Which reading finds each
`SameSideInterference` was not traced. The touch of two keys at one place is itself reported
(`UnrecordedContact`, `VertexVertex`) unless it is on the record.

## First, before the mend

- **Trace what names the flush pairs, and look for a position that nothing
  names.** By reading, `shared_interior` asks the region door first, in both
  orders, and the faces' own reading (the one with the wrong `false`) only where
  that door refuses: at a touching boundary, or where holes leave its area no
  sign that its gate can use. A wrong `false` that only its neighbours cover is
  P0 the day one position uncovers it. What decides that is a position where the
  region door refuses, no vertex of either solid is strictly inside the other,
  and the overlap is flush.

  Read through public doors at `188a3a73f57`, ε 1e-9, with the slab and the
  triangle of above. A hole is a square prism cut right through, given by its
  centre and half its side. In the slab: none; (0, 4.5), 0.3, clear of the
  triangle; (0, 1), 0.1; (0, 1), 0.2; (0, 1), 0.05. In the block: none or
  (0, 1), 0.1. Eight pairings of the two. What `finish_assembled` names beside
  the unrecorded contacts (each position has at least 24):

  | block, `z` (the slab is 0 to 1) | named |
  |---|---|
  | 0 to 1, flush at both ends | `SameSideInterference` in all eight |
  | 0.4 to 1, flush on top | the same in five; `InstanceInterference` in three: the block with the hole, the slab's none, clear of it, or the smaller |
  | -0.5 to 1 and 0 to 1.5, flush at one end and out at the other | `SameSideInterference` in six; `InstanceInterference` in two: the slab's 0.1 with a whole block, and its 0.2 |
  | -0.5 to 1.5, through both | nothing in three (the block with the hole, the slab's none, clear of it, or the smaller), 32 unrecorded contacts; no two flats are flush there |

  `InstanceInterference` is the vertex probe: a vertex of one strictly inside the
  other. So in seven of the 32 flush positions the flush pair is not named and
  the probe names the overlap; whether the pair was read as sharing nothing, or
  the one finding stands in for the other, was not traced. Every union of the last two rows builds one solid
  that `validate_pseudomanifold` passes, in both orders. Two solids that cross like
  a plus sign have no vertex inside each other: ask what names that one with a
  hole in both.
- The triangle standing on the slab leaves nine contacts off the record beside
  its seat. Say whether the body passes once those nine are on it too.

## The mend

One function gives a face's bounds at a place, from **every** cell of the face
that holds it: each vertex there gives the ends that its passes leave and arrive
by, and each edge that holds the place inside it gives one of each, its two ways
along the carrier. They go into the two lists of `Cone::Sectors`, the same end of
the same edge is taken out of both, and `Cone::some_sector` asks as it does now.

To weigh:

- A cell a hair off the place: within the zero band it holds the place, past the
  band it does not, and between the two the cone is unread.
- The cost, one pass over the face's cells for each point asked. Count it before
  and after on `rv9_random` (the tree of PR 11174's second review).
- `census::tangent_sectors` reads the same thing for the touch analysis, and
  does read a point held inside two edges. It either reads the one function, or
  says why it cannot.

`planar_interiors_meet` and `face_cone` each say *Not yet* with a link here.
Both sentences go with the mend.
