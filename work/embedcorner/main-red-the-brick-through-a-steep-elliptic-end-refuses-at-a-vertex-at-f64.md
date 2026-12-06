---
id: main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64
kind: issue
title: Main red at e375bda8e: a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose refuses its union on the grid as built at f64, Uncertified at a vertex alone
status: dispatched
branch: embedcorner/brick-steep-end
opened: 2026-12-05
priority: P0
cost: M
---

## Finding

Found by EMBEDCHART's `embedchart/clip-end-k` (PR 8328) and confirmed by
its review B (`origin/embedchart/clip-end-k-review-B`) on main
`e375bda8e` alone, at the dev profile with opt-level 1.

`sweep::all band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`
(`crates/sweep/tests/band_planar_oblique_fillet.rs`, its assertion near
:684) fails:

```text
the brick's Union on the grid, at f64, as built:
Refused(Uncertified { a: FaceKey(10v1), b: FaceKey(12v1), shared: Vertex(VertexKey(18v1)), arm: Departure })
CellReceipt { candidates: 47, discharged: 700, refused: 1, splits: 654, outside: 91, certified: 133, by_kind: 13, .. }
```

It passed on `embedchart/clip-end-k` merged with main `4b70ad079`, and
fails on that branch merged with `ba98c9e1d` and on main `e375bda8e`,
so a merge between those two turned it. Not traced. The test is in the
`ci` slow set (`.config/nextest.toml`), so the PR gate runs it only for
a diff that names it or edits its file; the nightly holds it. Filed here
because EMBEDCORNER's rows cite this witness
(`two-shared-walls-converging-are-presented-on-one-and-never-parted`,
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`,
`a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns`).

## Bisect (embedcorner/brick-steep-end, 2026-12-05)

The one test, dev profile at opt-level 1, private target directory, at
main's first-parent merges between `4b70ad079` and `ba98c9e1d` that
touch `crates/`:

| commit | what | result |
|---|---|---|
| `56e1786ff` | main after `4b70ad079` | pass (42.7 s) |
| `2417cd6b9` | PR 7634, `oneround/ev-sector-bound` | pass (41.2 s) |
| `9cbe854b1` | PR 8302, `embedchart/torus-wedge` | pass (43.4 s) |
| `2fa6bcd4e` | PR 8309, `embedchart/grid-on-line` | **fail** (8.8 s), the refusal above |
| `187e77850` | main today | **fail** (8.2 s), the same refusal |

On main `187e77850` with `clearance`'s `split_by` taking the midpoint
in place of `cut_at` (the whole-turn window kept), the test passes
(41.4 s). The turn is PR 8309's corner cut, not its whole-turn window.

## Trace

Face `10v1` is the fillet's cylinder (`u` the angle, `v` along the
axis), face `12v1` the brick's plane `y = 0.05`; they share the vertex
`18v1` alone, at `(0.15, 0.05, 0.9866)`. On the cylinder `18v1` is
the corner of the line `24v1` (iso `v = −0.85`, the brick's `x = 0.15`
circle, running `+u` to `17v1`) and the curve `10v3` (no coordinate
line, leaving `18v1` up and back, tangent `(−0.42, 0.093)` in `(u, v)`).
The face is the convex sector between them, above the line.

`corner_cut` finds the reflex chart corner `17v1` (the line `24v1`
and the ruling `21v3`), and the walk cuts face `10v1`'s first cell at
its line, `v = −0.85`. That line is the edge `24v1` along its whole
length, so its other end `18v1` lands on a cell side too. Halving never
put a side there: `−0.85` is not a dyadic point of `[−1, 1.3]`.

The cells below the line hold `18v1` on their top side, and the face
only on that side (the edge `24v1`, `u ≥ π/6`). The convex corner is
read by `present_quadrant`, whose `quadrant` maps the cell into the
corner's quadrant `Q`: `A = (1, 0)` along the line,
`B = (−0.42, 0.093)` leaning off the curve's tangent. The depth-40 cell
`u (0.52155, 0.52462) × v (−0.85029, −0.85)` maps to
`x ∈ [−3.4e-3, 1.0e-3]`, `y ∈ [−3.1e-3, 0]`, so `y`'s top is `0`
exactly and `quadrant` refuses `Local` at its "no width in `Q`" check
(`!(x.1 > 0.0 && y.1 > 0.0)`), at both leans. No other reading answers
(`present_chart_in`'s `beside_line` fallback is `None`). Every child of
such a cell below the line is the same shape, so the pair splits
(`refine: First`) to depth 40. The plane's side presents (`Zero::Point`
at `18v1`, two pieces). The cells above the line are presented by the
same reading (`corner: true`) and certify.

So the cut is not wrong in what it reads; it makes a cell side lie
along a face's coordinate-line edge, and a convex line–curve corner at
that edge's far end then meets a cell that holds the face only on its
side, which the quadrant reading never read.
