---
id: a-lofted-arc-changes-its-parameter-where-it-is-written-in-one-more-piece
kind: issue
title: An arc's parameter jumps at the angle where it is written in one more piece, and the lofted body with it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 10996.

## Finding

A loft's wall joins the points that its sections have at one parameter
(`crates/sweep/README.md`, "What a loft's wall is"). An arc's parameter is that
of its rational quadratic pieces, and an arc wider than `MAX_SUB_ARC`
(`crates/geom-brep/src/edge_nurbs.rs`, 95.625°) is written in one piece more.
Two halves run at another parameter than one whole does. So where one section
has an arc and the next something else, the points that are joined change there,
and the body with them.

**Seen at two sections and v-degree 1**, so it is not the spacing along the loft
(`work/lathe/a-lofts-spacing-reads-its-sections-control-points.md`): a square of
half-side 1, and over it, at height 1, the same square with an arc in the place
of its right side. The volume is 4.299474 at 95.625° − 1e-7° and 4.301740 at
95.625° + 1e-7°. The same step is at every further piece.

At `bd8aaf0daa`, before the exact wall, the same two bodies are 4.299474 and
4.301740: the step is older than the exact wall.

## What it would take

One parameter for every angle, so that how many pieces the kernel writes an arc
in moves no point. Three ways, none of them measured:

- **The pieces follow one map.** The rational quadratic of the whole arc has
  positive weights up to a half turn, and pieces that are its restrictions run
  at its parameter. It has none at a half turn and past it, so the step would
  move to a wider angle and not go.
- **A fixed count of pieces for every arc**, enough for a full turn. No step is
  left, every arc gets more knots, and every loft that has an arc beside
  something else moves.
- **One form of a higher degree** whose weights are positive at every angle up
  to a full turn. It has no joints either, and it costs degree, which the walls
  are short of (`skin::EXACT_WALL_DEGREE`).

Whichever is taken moves bodies that build today.
