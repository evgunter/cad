---
id: a-body-met-with-itself-refuses-coincident-shell-where-two-of-its-faces-only-touch
kind: issue
title: A body met with itself refuses CoincidentShell where two of its faces lie on one plane and only touch
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P0
cost: M
pr: 11935
---


**The documents**, both prisms over `z` 0 to 1, pinned by
`crates/topo/tests/on_verdict.rs` `a_shell_beside_faces_that_only_touch_it_lies_on_its_twin`:

- *A frame met with itself.* The union of the outlines `(-1,0) (1,0) (1,1) (0,1) (0,3) (-1,3)` and
  `(0,2) (1,2) (1,1) (2,1) (2,3) (0,3)`: one shell of 12 faces that touches itself along the line at `(1, 1)`.
- *A block and a clasp.* The unit block, and the block united with a clasp
  `(-1,-2) (3,-2) (3,2) (1,2) (1,1) (2,1) (2,-1) (0,-1) (0,0) (-1,0)`, which touches it along two of its upright edges
  and nowhere else. The union is two solids, one of them the block.

Every operation refuses in both, either way round, on main as well.

**Which tools refuse.** The clasped block refuses with a unit block drawn afresh, a tool that is not built from the body:
that is why the row is P0. The tool still has the whole surface of one of the body's solids. These, tried on main with
plain blocks and the same outlines, answer: a block that only touches the clasp; the clasp drawn again against the
clasped block; a block that lies in the clasp; a block in the frame's hole, and one in its notch; two blocks at an edge,
and three, met with one of them drawn again.

**Why.** The two shells are one surface, so there is no side to read, and that is right. The `On` question then reads the
pairs the reduction settled one carrier (`boolean::shell_witness`, `on_verdict`). Two faces on one plane that meet along
a line, or at a corner, are such a pair, though no part of one lies on the other. In the frame, one of the walls at the
line pairs with its own twin, aligned, and with the wall across the line, opposed, so the shell reads `Mixed`. The block's
six faces pair with their twins and with six faces of the clasp, so two shells cover it and neither is taken.

**How often.** 24 of 84,420 operations of drawn lumps and plates with their own operands, in 4 of 3,000 documents. Three
were taken apart and are this (`corners` 1009, `holes` 205 and 1289); the fourth (`corners` 682) has the look of the first,
and was not.

**What a cure may be.** A pair covers a face where the face runs along its partner beside one of its edges, which
`join::out_of_boundary` already reads there and drops: it says that a direction runs along a sheet, and not along which
face. A shell is `On` the one shell, at the one orientation, that every such line of it names.

**Done when** the two documents answer, and the four drawn ones.

## Closed: a pair covers by the area it shares

Each settled pair of the shell is asked how its two faces meet (`shell_witness::covers`), by the reader that asks it
wherever a verdict put two faces on one carrier (`boolean::overlap`, `region_meeting`), and a pair that only touches is
dropped. One in band leaves the question open, and the refusal names the two faces. Both documents answer, and the 24
operations of the four drawn ones. A pair of spline faces is not read yet
(`a-pair-of-spline-faces-that-only-touch-is-taken-for-one-that-covers`).
