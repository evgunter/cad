---
id: a-torus-corner-whose-shared-edge-is-a-section-row-is-read-by-no-corner
kind: issue
title: A torus face's corner whose shared edge is a section row is read by no corner, narrow or reflex, where the next edge is a row or a parallel
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [a-drums-cylinder-seam-and-its-edges-with-a-moved-donut-refuse-departure-untraced, a-torus-corner-of-a-section-row-and-a-spiric-wall-at-a-reflex-angle-is-read-by-no-corner, a-torus-face-is-stuck-at-a-vertex-of-its-section-with-a-plane]
---


## Finding

From the torus-line lane (2026-12-24), on
`ellipse_torus::a_torus_crossing_the_rim_builds_every_op`, on main at
`99f141d992` or later with PRs 10151 and 10383 in, f64, ε 1e-9, depth 40,
65,536 pairs. Seven of its eight bodies refuse, each on cylinder/torus or
plane/torus pairs across a section spline. No torus/torus pair refuses there
any more. The bodies are a drum cut aslant, against a torus that crosses the
cut's rim. At each vertex the wall, the cut and the torus meet.

Angles computed from the surfaces, at the vertices:

| body | op | the torus face's corners | its reading there |
|---|---|---|---|
| corner, 1 mm deep | `A ∪ B` | 352, 352 degrees | `Structural` |
| | `B ∖ A` | 352, 352 | `Structural` |
| | `A ∩ B` | **8.1, 7.7** | `Local` to the floor |
| | `A ∖ B` | **8.1, 7.7** | `Local` to the floor |
| ring about the axis | `A ∪ B`, `B ∖ A` | 338.5, 201.5 | `Structural` at some, a run at others |
| | `A ∖ B` | 158.5, 21.5 | the row alone; the plane is `Structural` |
| | `A ∩ B` | 158.5, 21.5 | `Embedded` whole |

- **On the corner body both of the torus's edges are section splines.** So the
  corner of two rows is read neither reflex nor convex.
- **On the ring the next edge is a parallel** (the wall is coaxial with it).
- **The wall is `Local` at the same vertices** on the corner body, at every
  depth. Its corner there is a section row and the rim's ellipse, at 174 or
  175 degrees outside the torus and 5 or 6 inside. The drum's own body does not
  show this: there the wall reads its row alone.
- **The cut is `Structural`** at both vertices of `A ∩ B` on the corner body.
  Not traced.

On `B ∖ A` of the ring, cells at two more vertices, 14v1 and 22v1, read both
faces, each by a run on past the vertex, and still split to the floor. That is
two runs past one shared edge, not this.

## With PR 10438 (2026-12-24)

That PR parts a pair with only one of its faces read, so where the torus's
corner is reflex the partner's convex corner is enough. On it (`8bcd6333d9`)
with PRs 10151 and 10383, four of the eight bodies are `Embedded` whole, as are
the drum's two unions of
`a-drums-cylinder-seam-and-its-edges-with-a-moved-donut-refuse-departure-untraced`.
**No reading of a reflex corner is wanted for any of them.**

The other four stop at two gaps in its reading along the next edge
(`along_the_next_edge`). Each was shown by a scratch change on
`embedgate/reflex-exits`, with no row:

1. **A corner under a straight angle is typed `Structural` in a coarse cell.**
   Where the reading along the next edge declines a cell, the chart axes'
   refusal stands (`present_corner`), though a smaller cell may be read. Two
   faces so typed are refused with no split. This is the ring's `A ∪ B`, at
   13v1. Typed `Local` where the corner is decided under a straight angle, the
   body is `Embedded` in 2,311 splits.
2. **The shared curve is asked past the far column at its far end alone**
   (`in_columns`). A curve that crosses the columns and turns back before its
   end, as one side of a lens does, is then read at no depth. This is the
   corner body's `A ∪ B`, `A ∖ B` and `B ∖ A`, on `18v1` and `15v1`. Asked at
   the first of the span's halvings that is past it, all three are `Embedded`,
   in 4,634, 448 and 3,702 splits.

With both, all eight bodies are `Embedded` whole.
