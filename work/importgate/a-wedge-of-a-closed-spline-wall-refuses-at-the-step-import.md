---
id: a-wedge-of-a-closed-spline-wall-refuses-at-the-step-import
kind: issue
title: A wedge of a closed spline wall refuses at the STEP import, whichever side of the wall its seam is on
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the seam lane of SECTARMS (2026-12-24), on PR 10397's branch with
main merged in. Each refusal is typed, and none has been traced.

Six STEP files, each a wedge of a barrel of height 1 round the origin: two
planes through the axis, two level caps, and the wall as one
`B_SPLINE_SURFACE_WITH_KNOTS` that closes on itself, bulging by 1.3 at half
height. All refuse:

| wall | the wedge | rims | refusal |
| --- | --- | --- | --- |
| a ring of 16 parabolas, degree 2 | 90 degrees, the seam in its middle | split at the seam | `Topology`, "a built spline carrier whose end does not project onto it", on the rim that ends on the seam |
| the same | the same | whole across the seam | the same refusal |
| a square, degree 1 | the corner (1, 1), the seam on it, from (0, 1) to (1, 0) | split at the corner | `C0KnotUnsplit { knot: 0.5 }`, "the face's loop passes from one side of the knot's iso line to the other away from it" |
| the same | the same, from (0.5, 1) to (1, 0.5) | the same | the same refusal |
| a square, degree 1, its seam on the far corner | the first square's solid | the same | `Topology`, as the first |

The sixth is the fourth solid with its seam on the far corner, and refuses
like the fifth. So for the square the seam is not what stops it.

Readings, not checked by a run:

- The end's parameter is found by one Newton run from a given seed
  (`spline_end_param`, `crates/step-import/src/build.rs`), and a rim's carrier
  on a closed wall is the whole closed section. A run on a closed curve stops
  at the curve's own end and never crosses it, as `NurbsSurface::project` did
  before PR 10397.
- An end on the closed carrier's seam matches the domain's low end first,
  whichever end of the edge it is.
  So a rim that crosses no seam refuses too (read 2026-12-25, not run): a
  whole closed wall whose cap rim is split at the seam and at one other
  vertex. The edge that ends on the seam is carried on the whole closed row
  (`level_iso`, or `cap_row` for a rational one), both its ends read, its
  end at the row's start, and `params` refuses it as running back.
- `knot_split` reads a loop that crosses a closed wall's seam as changing
  side away from the line. Its own list of refusals
  (`the-c0-knot-split-residue-after-placement`) has that reason for a loop
  against its sense, which this one is not.

`a-marched-section-edge-across-its-loops-start-refuses-at-import` is the
next refusal such a rim would meet.

## Done when

The wedges import with their volumes against a second path, or each has the
row that says why not.
