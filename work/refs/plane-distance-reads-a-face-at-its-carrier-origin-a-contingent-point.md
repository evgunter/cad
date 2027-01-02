---
id: plane-distance-reads-a-face-at-its-carrier-origin-a-contingent-point
kind: issue
title: The PlaneDistance selector reads a face at its carrier origin, a point the construction is free to choose, so its answers follow a convention and not the face
status: closed
closed: 2026-12-26
opened: 2026-11-15
priority: P0
cost: M
refs: [6972]
pr: 11359
branch: reads/offset-selector
---

Filed by the BOXFINISH orchestrator from PR 6972's two reviews
(2026-11-15). Line numbers are at that PR's reviewed head `032ac185`.

**What is there.** `GeomPred::PlaneDistance` measures how far a face
lies from a plane by reading ONE point of the face: its carrier's
origin (`crates/editor-core/src/names/geompred.rs:145-155`,
`crates/editor-core/src/names/interrogate.rs:374-381`, `entity_point`).
Its doc says the point "need not lie on the entity".

**Why that is a defect.** A carrier's origin is whatever the
construction chose. For a planar face any point of the plane is a
correct origin, so the selector's answer for a face not parallel to
the query plane depends on a convention, not on the face
(`docs/DESIGN.md` `[intrinsic.contingent]`).

**Measured.** PR 6972 moved a swept line wall's origin from the middle
of the wall (a fitted centroid) to its segment's start vertex. On a 1 m
cube "faces 0.5 above the floor" stopped finding the four walls, and
"faces more than 0.9 behind the top" went from the floor to the floor
plus the walls; the answer also came to depend on which end a segment
starts at. BOXFINISH ruled the wall's origin back to the middle of the
wall so that no shipped answer moves, which keeps the convention the
selector was leaning on and does not cure it. A cap's origin did move
(to the sketch frame's origin, ratified on PR 6936); a parallel-plane
query does not see that, a tilted one would.

**The question.** What should "this face is at distance d from that
plane" mean for a face that is not a point: the face's extent along the
plane's normal (an interval, then which end, or both), a point the face
intrinsically has (which one), or a refusal where the answer is not
single-valued? And is the mate and pose side sound as it is (reviewers
read `eval/wire/pose.rs:666-674` as using the normal and the plane's
offset only)?

**Not checked:** which other selectors or measures read `entity_point`.

**Decided** (Ev, PR 11359, 2026-12-26). A selection by position reads
the offsets of every point of the entity, in PR 11282's words: `offset`,
`min offset` and `max offset`. An entity whose offsets are not one value
does not match a bare `offset`. `docs/SELECT-DESIGN.md` has the rule.
**Review tier: single, full**, since a selection that matches wrongly
says nothing.

## Run on an everyday part, and it is wider than faces (TOPO, 2026-12-26)

At `122462aba6b`, eps 1e-9, through `pncad-py`:

- **Faces.** A 2 x 1 x 1 box, and "faces more than 0.5 m from the end wall x = 0". One box answers 3 faces. The union of its left and right halves answers 1, and with the halves listed the other way round, 3.
- **Straight edges**, read at one end of their line. In the plain box, 2 of its 4 identical long edges are "more than 0.5 m from the end wall" and 2 are not.
- **Round walls.** Two stacked rods, and "walls within 0.5 m of the bottom": 4 or 0, by member order.

Raised to P0: a selection on an everyday part silently holds other faces by the order in which a union was written, and whatever is built on it follows. It answers "which other selectors read `entity_point`": edges and round walls do.

## A split's cut face answers from the world's origin (ONEROUND, 2026-12-26)

From the review of PR 11736, at ε 1e-9. A 10 m block, (5..15, 5..15, 0..10), is cut by the plane `x = 10`, and the cut face is asked where it stands against the block's `y = 5` wall:

| Where the split stores the plane | The cut face's origin | Its answer |
|---|---|---|
| main: the plane's point nearest the origin | (10, 0, 0) | outside |
| the first vertex's foot, the square drawn from its first corner | (10, 5, 0) | on |
| the same, the square drawn from its third corner | (10, 15, 0) | inside |

The face runs from `y = 5` to `y = 15`, so no row is right, and main's is of a point that is not on the face. The last two were a version of PR 11736 that did not land. Main's answer hangs on where the part stands from the world's origin: the same part, moved, answers otherwise.

## Closed

**The atom.** `GeomPred::Offset { from, is }` replaces
`GeomPred::PlaneDistance`. `is` is `OffsetIs::At` (every point), `Min` or
`Max` (an end, compared). A comparison of the bare offset has no spelling.
In Python they are `GeomPred.offset`, `min_offset` and `max_offset`. The
old name is gone, with no alias.

**The read** is `topo::query::offsets`: the least and the greatest offset
of a face, an edge, a vertex or a whole body from a plane, each bounded
from both sides. It decides nothing, so a measure can take it as it stands.

**The question left open above**: the mate and the pose side read a plane
for its normal and its offset, which any of the plane's points gives alike.
`entity_point` had no reader but this atom, and is gone, as is
`pose_distance_sign`.

**The two runs above** are tests
(`crates/editor-core/tests/a_selection_by_offset_reads_every_point.rs`): the
2 m box as one block and as its halves in either order, its faces and its
edges; two rods stacked either way; and a 10 m block cut in half at three
places in the world, both halves' cut faces against the wall beside them.
Each answers alike. "More than 0.5 m from the end wall" has to say which end
it means: all of it is the far wall alone, and some of it is every face but
the end wall.

**Left**: two bounds that part on a spline and on a torus's plane section
(`an-offset-of-a-spline-or-a-torus-section-is-bounded-loosely.md`), and a
conjunction that answers by the order its atoms are written
(`a-conjunction-with-one-undecided-atom-answers-by-the-order-its-atoms-are-written.md`),
which the lean has too.
