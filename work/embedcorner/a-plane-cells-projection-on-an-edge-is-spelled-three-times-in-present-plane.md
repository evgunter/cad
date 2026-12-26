---
id: a-plane-cells-projection-on-an-edge-is-spelled-three-times-in-present-plane
kind: issue
title: injective.rs spells a planar frame's solve and a cell's projection on an edge several times, with no shared frame type
status: open
opened: 2026-12-07
priority: P3
cost: C
---


## Finding

Found by the two reviews of PR 8644 (review A's style note, review B's
S1/S4). Ground: `present_plane` in `crates/topo/src/injective.rs`.

"The cell's projection on an edge, over its length squared" is spelled
three times:
- `along` (one line edge as `y = 0`): `x`, `y` over `len2`, in the frame
  `(e, toward_face(e))`, with `Zero::Side(YLo, Along::over(…))`;
- `pieces`' quadrant on the corner's one shared edge: the same frame, the
  same projections over `len2`, and the same zero build. It differs only in
  its origin (the vertex), its `x.lo` (0) and its vacuity;
- `cone`'s `onto` at a decided-acute corner: the projection over
  `length(w)·length(w)`, which is wider than `w·w`.

Two readings of "an edge as `y = 0`" will drift. One helper for the
projection, and one for the edge's frame with its zero, would serve all
three. PR 8644 did not refactor them: its fix pass changed no non-test
code beyond docs. A related spelling, "short of the far end", appears four
times (`short_of_the_far_end`, `cone`'s `(1 − x)·l`, `corner`'s
`(1 − x)·la`, `along`'s `inside`), each with its own `Along::over` flag
(review B's S2).

## Merged from `a-planar-frames-cramer-solve-is-spelled-four-times-in-injective` (2026-12-24)

From PR 8910's review. A chart point is solved into an affine frame `o + x·a + y·b` by
Cramer's rule in four places in `injective.rs`: `present_plane`'s `coords` closure; its
strip-end `corner` closure, with the solve inlined; `quadrant`'s `lin`; and `clip_to_cell`'s
own-frame clip. Beside them `present_plane`'s `lean` and `clip_to_cell`'s `dot(·, e)` read
one projection two ways. One small frame type (origin, two axes, `coords`, `lean`) would
serve these and the projections above. It is a refactor: no reading changes.
