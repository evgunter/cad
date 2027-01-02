---
id: a-cut-that-leaves-a-round-wall-tangent-to-a-seat-is-refused-by-its-own-gate
kind: issue
title: A cut whose round wall ends tangent to a seat between two parts fails its result gate with FaceThroughEdgeWedgeUndecided
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Found by a review of PR 12236, which does not touch the operations: main at
`ee52aedee6c` and that branch give the same answer.

**The scene.** Three prisms, each from `z = 0` to `z = 1`, no part with an arc but
the tool. `A` is `(0, 0) (0, -2) (1, -2) (1, -1.25) (1.25, -1) (2, -1) (2, 0)`.
`B` is `(1.5, 0) (1.5, 2) (0.5, 2) (0.5, 1.25) (0.25, 1) (-0.5, 1) (-0.5, 0)`, so
the two rest on each other on `y = 0`, over `x` from 0 to 1.5, with that seat on
record. The tool is `(1.5, 1) (0.5, 1) (0.5, 0.5) (1, 0) (1.5, 0)`, with a quarter
circle of radius 0.5 about `(1, 0.5)` from `(0.5, 0.5)` to `(1, 0)`. It lies in
`B`, its flat side on the seat's plane, and its round wall comes to that plane
tangent, at `x = 1`.

**What comes back.** The two parts, as one body, less the tool: `ResultInvalid`,
with one finding, `FaceThroughEdgeWedgeUndecided` at `(1, 0, 0.5)`, its reason
`Curved(Unreadable)`. It is the same with the two sloped corners of `A` and `B`
rounded.

**Why.** What is left of `B` comes to a thin edge at `x = 1`, between the round
wall that the tool leaves and the seat's plane, and the two are tangent there. So
the edge has a wedge of no angle at first order, and it lies in `A`'s face
`y = 0`. `census.rs:6890` `floor_and_wedge` passes on the wedge's refusal, and
the finding is made of it (`edge_in_face_finding`, `:6846`). By reading, and not
traced past that. The angle is decided one order down: the round wall leaves the
plane on `B`'s side of it, so the edge rests on `A` and crosses nothing.

**Beside it.** `work/honeone/the-census-reads-a-wall-tangent-to-a-curved-face-as-undecided-where-the-parting-reads-its-bend.md`
has the reading at second order of a wall tangent to a face, for a wedge that has
an angle. Here the wedge itself has none. The same scene's union is
`a-round-wall-that-ends-level-with-a-seat-unions-to-seam-orientation`.
