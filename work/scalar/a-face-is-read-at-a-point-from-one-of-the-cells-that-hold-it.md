---
id: a-face-is-read-at-a-point-from-one-of-the-cells-that-hold-it
kind: issue
title: A face's cone at a point is read from one of its cells there, so a corner on another of the face's own edges can read as no shared area
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
pr: 11369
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
one shape at one tolerance.

The touch of two keys at one place is itself reported
(`UnrecordedContact`, `VertexVertex`) unless it is on the record.

## First, before the mend

- **What names the flush pairs: the region door, and never the reading that is
  wrong.** `shared_interior` was traced through public doors at `42a4d5245da`,
  ε 1e-9.
  - *Polygons on one carrier.* 536 assemblies, both orders: the slab and the
    triangle of above, and two bars that cross like a plus sign, so that no
    vertex of either is inside the other, each with none or one of up to six
    square holes, flush at one end or both. The door's first order certified the
    shared area every time it was asked, and `planar_interiors_meet` was not
    asked once. By reading, the door's last step there is the interior witness,
    whose search covers every cell of the two outlines, so what the door leaves
    has no area wider than the band. `SameSideInterference` or
    `InstanceInterference` (a vertex of one strictly inside the other, which
    stands in for the flush finding) names each.
  - *Carriers a hair apart*, 0.5 to 50 times ε, 1,584 assemblies: in the band
    the door escalates, which does not hand the question on, and the pair is
    `CensusUndecidable`.
  - *A face with an arc.* The door refuses `NonPlanarTrim` and the faces' own
    reading decides alone. With a round hole in either solid or both, 190
    assemblies: it read `true` all 380 times it was asked. By reading its `false` holds,
    since `arc_interiors_meet` asks the middle of every piece of every edge, and
    not the corners alone.

  So P1 stands. An assembly is never refused for what its census finds, and two
  bars crossing with no flat flush are named by `EdgeFacePierce` contacts alone,
  whatever their outlines.
- **The nine contacts are the slab's own.** The triangle standing on the slab
  left nine contacts off the record. The slab alone reports the same nine, its
  tips on its own walls: a graft of bare bodies carries no records. None is
  between the two solids. With the mend the seat answers for the six touches at
  the tips as well, so the assembly holds 1 record where it held 7.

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

## Two sides that cross were taken for a shared quadrant (2026-12-26)

`planar_interiors_meet` answered `Ok(true)` wherever a side of one face crosses
a side of the other. A face cut away up to the crossing holds only slivers beside
its side there. Two such faces, each (-3, 0), (3, 0), (3, 1), (0, 0), (-3, 1) and
the second turned by a quarter, cross at the origin and share nothing, and the
answer was `true`. The cones answer there now, as in the witness search.

**The wrong `true` reached a finding.** Two prisms with those outlines, side by
side over z 0 to 1, are disjoint, and main's `finish_assembled` says
`SameSideInterference` of their tops (seen on main at `7686611d88e`). With the mend
it says `TouchInterference` of the two upright edges at the origin instead, which
is wrong too and another reading's:
`work/censusread/a-solids-material-about-an-edge-is-read-without-its-other-wall-there.md`.

## Later operations do read the records that are no longer made (2026-12-26)

Found by the review of PR 11369, and seen again on both trees.

- **A cut that main refuses builds.** A slab with a spike's tip on its own wall,
  its touch on record, and a triangle standing on the tip: as the tool of a cut,
  main refuses `ToolSeatUnread`, for the triangle's own record of the tip. It
  builds, at the volume worked out by hand
  (`a_cut_by_what_stands_on_a_slabs_own_touch_builds`). The review tried seven such
  cuts of the slab above, and all seven build.
- **An intersection that main builds is refused.** The slab above grafted bare, so
  that its own nine touches are findings and on no record, with the triangle on it,
  met with a box over z 0.5 to 1.5. Main builds it, since the triangle's records at
  the tips stood in for the slab's own. It now refuses `ResultInvalid`, for three
  `VertexOnEdge` of the slab at its own tips that no record holds. The refusal is
  true of that operand. The review met no such refusal where the slab's touches
  are on record.
