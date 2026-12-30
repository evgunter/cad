---
id: a-run-of-two-edges-is-answered-from-its-middle-where-another-cell-may-hold-it
kind: issue
title: A run of two straight edges is answered from its middle, where another cell of a face may hold that one point, so the run's record is not made
status: open
opened: 2026-12-26
priority: P2
cost: M
---

## Finding

`census::Declared::confine_run` asks whether a confirmed pair of faces answers for a
run of two straight edges, and asks it at the run's middle. That takes the two
faces' cones to be the same all along the run. They are not where another cell of
a face holds a point of it: a corner of the face on its own edge.

The scene, from the review of PR 11369, at ε 1e-9. The slab over z 0 to 1 is
(-3, -3), (4, -3), (4, 4), (-1, 4), (-1, 3), (-0.5, 3), (0, 0), (0.5, 3), (3, 3),
(3, 0), (-3, 0): a spike comes down on its wall y = 0 at the origin. The block
-1 ≤ x ≤ 1, 0 ≤ y ≤ 1 stands over z 1 to 2, so its edge runs along the slab's, and
the spike's tip is at the middle of the run. The block's foot and the slab's top
share area at the tip, and nowhere else along the run. The seat answers for the
whole run, and its `Edge`–`Edge` record is not made. Move the block along by 0.01
and it is.

Main does the same. No operation was seen to build or refuse otherwise for it.

## Every place where one point answers for a stretch

Read in `crates/topo/src/census.rs`, for what a second cell at that point does.

| where | the point | a second cell of a face there |
|---|---|---|
| `Declared::confine_run`, two straight edges | the run's middle | gives its cone for the whole run: this row |
| `Declared::confine_run`, two curved edges | the meeting found | the same, for the run's record; its doc says that the point answers for the record alone |
| `TouchSite::along_a_line` and `links`, two edges | the span's middle | is not read, and need not be along a line: a solid at rest has disjoint wedges there, each a site of its own (`a-solids-material-about-an-edge-is-read-without-its-other-wall-there`). Across an edge, `census::cells_at` reads every cell |
| `along_a_line`, `edge_in_face_finding`, `cell_held`, an edge in a planar face | the middle of a cell | is an end of the cell: the edge is cut wherever the face's boundary meets it |
| `runs_in_curved_face` | a run's middle | the same |
| `curved_overlap_sides` | the meeting and the run's ends | is not read. The page already says what is open between the points (`no-gate-row-tells-a-curved-runs-meeting-from-its-ends`) |
| `arc_interiors_meet` | the middle of a piece | is read. A yes there is a place where the interiors meet, so it holds; and the face holds both ways along the piece's own edge whatever else is there, so a no does too |

All but the first row are by reading.

## Repair shape

Cut the run where another cell of either face holds a point of it, and ask each
part, as an edge in a face is asked by its cells. Or ask the cone of the run's own
two edges for the open run, and leave the point to the vertex pass.
