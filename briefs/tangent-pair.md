# EMBEDCORNER — tangent-pair (implementer brief)

Branch `embedcorner/tangent-pair`. Common terms:
`briefs/trace-then-fix-common.md` (binding). Review tier: single FULL
review, re-assessed when the trace names the fix (a new presentation or
separator would make it dual).

Unit: `work/embedcorner/a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving.md`
(P0, M), as re-measured on 2026-12-02: at a tangent line-and-arc joint
of a plane face, against the fillet's cylinder, both faces are presented
and no separator parts them — one test at `f64`
(`every_edge_of_a_rounded_pocket…`, `editor-core`) and eight (nine on
stuck-typing's tree) only at `Interval`, in three shapes (the plane read
as the one run at the vertex; as two corner pieces at the vertex; both
`Of(Side)` along the line edge). The compound corner of two arcs is not
yours (`embedcorner/curve-corner`).

Rider: `work/embedcorner/a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local.md`
(P0, M), now one witness: `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`,
a plane and a cylinder at a vertex they share alone, both `Zero::Point`,
unparted at depth 40. Trace it with the rest; fix it in this unit if it
is the same cause or a small step from it, otherwise report its trace
and leave the rider open with your trace written into its row.

The other trace-then-fix lane is `embedcorner/drum-rounding`.
