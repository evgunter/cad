# EMBEDCORNER — past-corner (implementer brief)

Branch `embedcorner/past-corner`. Common terms:
`briefs/wave2-common.md` (binding). Review tier: **single FULL** (a
reading of a cell no shared curve bounds, extending drum-rounding's
nearest-run reading; soundness-relevant, not a new presentation).

Unit: `work/embedcorner/a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns.md`
(P1, M). The witness: `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op`,
4 of its 6 refusals, the plane `7v5` against the cylinder `10v1` across
the ellipse arc `15v1`, both faces `Local` at depth 40, `graph_read`
finding no run of the arc whose column coordinate meets the cell's
columns on either axis. Drum-rounding (PR 8032, on main) reads the run
nearest the cell on the other axis where none meets the cell; here the
curve passes beyond a corner of the cell and misses its columns on both
axes. The row's sketch: read such a cell as one the curve does not bound
(the face's part of it all on one side, or none of it), by an amount the
band decides. Decide on the semantics where that reading lives
(`graph_read`, `present_curved`, or earlier in the presentation's arm
choice) and why it is sound; the trace harness is on
`origin/embedcorner/shared-walls-measure`.

The cylinder's side is EMBEDCHART's ground (a curved face's chart); the
reading is `present_curved`'s and shared. Say in the PR body what the
change does on a cylinder's chart, and note the coupling on
EMBEDCHART's log if it changes their reading's choice of arm.

Sibling lane live on `injective.rs`: `embedcorner/short-other-edge`
(PR 8062). Which-end (PR 8056, in review) gives one `End` home; if you
touch a corner's end, read it.
