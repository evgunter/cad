---
id: a-curved-corner-read-as-one-run-is-parted-by-no-separator-from-a-plane-through-its-edge
kind: issue
title: A box whose curved fitted cap is moved in refuses Departure at every side: its corners read as one run, whose zero leaves the side's plane
status: closed
opened: 2026-12-28
priority: P1
cost: M
closed: 2026-12-28
branch: embedgate/corner-folded-where-its-run-is-unsigned
pr: 12059
---


## Finding

The unit box with its cap swapped for a biquadratic bump (middle control point
0.1 above `z = 1`), the cap moved by `replace_face_offset`: the body of
`encl_curved_loft_shell`'s `a_moved_curved_fitted_cap_builds_where_its_fit_certifies`.
Moved out by 0.05 it is embedded once a fitted curve holds only the spans of its
branch (PR 11224). Moved in by 0.05 it is refused, `Uncertified`, arm
`Departure`, depth 40, at the cap against each of its four plane sides
(measured on main `ac81a5ccb30`, at ε 1e-9; the whole body also at 1e-6).

**The trace.** The cap's face at each corner is bounded by two spline edges,
both sections of the fit. A spline has no form past its vertex, so the first
edge cannot be read on beyond it.

- Moved out, the next edge advances along no column of one strict sign, so the
  two are not one run, and PR 11539's fold-back stops the rectangle at the
  vertex's column.
- Moved in, the next edge does advance over one of the two chart axes, so
  `graph_read` reads both as one run (`curve_onward`). The run is right, and its
  zero goes on past the vertex along the next edge. The side's plane holds the
  shared edge and not that one, so no separator signs the pair on the run, in a
  cell of any size. The fold-back was offered only where no run was read.

**What the fix needed besides offering it.**

- `leaves_curve_as` read how far the next edge reaches over a whole piece of it,
  1/64 of the edge, however small the cell. The bowed edge goes past the
  vertex's column beyond ε there, outside the cell. Now the piece is cut back to
  what can be in the cell (`short_of_leaving`).
- At ε 1e-9, on the sides 4v1 and 6v1, the shared edge is a steep graph over
  the first axis, over which the next edge still advances. The other axis is
  taken there if it reads the corner folded.

**Not freed.** At ε under 4.382e-11 the cap's own fit refuses first
(`work/shell/a-curved-fitted-cap-rows-sample-cap-grid-pin-is-red-at-1e-12-on-main`).
