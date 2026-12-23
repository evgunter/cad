---
id: the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point
kind: issue
title: The question cuts a rim at a tied point only where it is a line between planar faces, so a decided point meeting on a circle rim, on a plane or a cylinder face, refuses (EdgePointOffPlanes)
status: review
opened: 2026-12-15
priority: P1
cost: H
refs: [the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid]
---

## Finding

The question cuts an edge's rim at a tied point (PR 8729's cut, `clearance::boundary_of`, `PointTies::cuts`) only where the edge is a line and each of its faces is a plane. Two restrictions hold:
- **The rim is a line.** `PointTies::cuts` takes the carrier as a line (`carrier.as_line()?`, `crates/topo/src/clearance.rs`), and tier 3′ ties a meeting only between lines between planar faces (`ties::line_between_planes`, `crates/topo/src/census/ties.rs`). So a circle rim refuses even on a planar face.
- **Each face is a plane.** Each piece is read off its carrier and span alone, as a plane reads a rim. A face that is not a plane, holding a cut rim, does not lift: "a face whose rim a tie cuts where the cut does not read".

The crossing unit (`the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid`) keeps that scope. A decided point meeting where either edge is no line between planar faces refuses `EdgePointOffPlanes`. Circles on planar faces were in that unit's ruling and are deferred to this row.

The two landing-census bodies need more:
- `face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`;
- `face_face_touch::a_cut_reads_the_records_its_tools_solids_hold`.

Their meeting is the line `31v3` and the half circle `42v1`, tangent at (0, 2, 0.6). `42v1` bounds the rod's cylinder wall (`13v5`/`16v5`) as well as the bridge's planar floor. So with HELDRECORDS' carry fix and the crossing unit, they refuse `EdgePointOffPlanes`. Both are valid on main.

## Spec

Branch `embedgate/circle-cut`, off the gate after the crossing unit (PR 9545). It is one unit and one PR, for both widenings.

**The rule.** The question cuts an edge's rim at a tied point wherever it can read each piece on each of the edge's faces. Today that means:
- the edge is a line or a circle;
- each face of the edge is a plane or a cylinder;
- on a cylinder, the rim is one of its coordinate lines (a ruling, or a circle about its axis), so each piece is a coordinate line too.

One predicate states it (`census::ties::cuttable`, replacing `line_between_planes` for the cut). Tier 3′ and the question both read it, as `planar` is read by both today.

**Tier 3′.** A vertex tied inside an edge (`VertexEdge`) and a decided point meeting of two edges (`EdgeEdge`) are ties where each edge is cuttable. `VertexEdgeOffPlanes` and `EdgePointOffPlanes` then refuse only outside the rule. A meeting where either edge is curved must also be shown to cross at first order (`census::ties::crosses_at_first_order`, `pm_census_ee_meeting_transversal`); a tangent meeting refuses `EdgeMeetingTangent`, since the question's shared-vertex departure reads only first order and would name a crossing that is not there. Spans and slits stay lines between planar faces: they pair pieces along one line, which this unit does not widen.

**The cut** (`clearance::PointTies::cuts`).
- A meeting's cut is at the edge's own parameter, the reading's, already. It needs no line: the cut sits at the carrier's point there (`Curve3::eval`).
- A vertex resting inside the edge is cut at its foot on the carrier: the line's projection, or the circle's angle. It is certified strictly inside the span, as now.

**The pieces on a cylinder** (`boundary_of`).
- A plane reads a piece off its carrier and span alone, as today; a circle's piece is an arc over its sub-span (`arc_cover`).
- A cylinder face reads each piece by the whole edge's row restricted to the piece's span:
  - the row is on the edge's own parameter (`Lift::read`), so a piece is the same row over `[t_a, t_b]` (`row_at_interval`);
  - its two chart ends are the row evaluated at the cut parameters, or the whole edge's joint reading at an end of the edge;
  - its coordinate line is the whole edge's (`iso_of`), never full;
  - its sense is the half-edge's, as for the whole rim.

**What builds.** With the crossing unit, two kinds of tie now build:
- a decided meeting, crossing at first order, whose edges bound cylinders, such as a line crossing a drum's rim circle at a point (it then refuses at the question's shared-vertex departure: `work/embedgate/the-shared-vertex-departure-has-no-plane-through-a-line-and-an-arc.md`);
- a vertex resting on a circle rim.

The `face_face_touch` bodies' line–arc touch is tangent, so it refuses `EdgeMeetingTangent` (`work/embedgate/a-line-tangent-to-a-rim-circle-at-a-tied-point-reads-crosses-on-a-valid-body.md`).

**Pins.**
- A drum and a wedge whose edge is tangent to the drum's top rim circle at a point inside both, one solid: tier 3′ refuses the decided meeting `EdgeMeetingTangent` (a pin `embedgate/tangent-tie` replaced by `record_ties::a_tangent_on_a_drums_rim_is_tied_by_its_parting_each_way`, where it ties); the square crossing on the same rim ties.
- A wedge whose edge crosses the rim square to it, asked of the question with the meeting kept: tied, refused `Departure` at the shared vertex (the known refusal); untied `Crosses` (`record_ties::a_line_crossing_a_drums_rim_is_cut_there_and_refused_typed_at_the_shared_vertex`). With a block through the wall beside either tie: `Crosses` on the wall at the block (`record_ties::a_block_through_a_drums_wall_crosses_there_beside_a_tied_rim`).
- A part's corner resting inside the drum's rim circle: tied `Embedded` at nine angles about the axis, untied `Crosses`. `kind_rows`' drum row, which refused `VertexEdgeOffPlanes`, now ties, its sides refusing the vertex off the circle.
- A cut piece's chart ends on the cylinder equal the row's values at the cut parameters.
- A circle bounding a sphere or a cone is not cuttable (`kind_rows`).

**Mutants** (and the pins that kill them):
- the cylinder pieces read with the whole edge's ends: `a_cut_circles_pieces_on_a_cylinder_end_at_the_rows_value_at_the_cut`;
- the iso marked full: the same;
- any face cut: `kind_rows`;
- the VE foot at the span's middle: four line `record_ties` pins;
- the VE foot taken on the chord: `a_vertex_resting_on_a_drums_rim_is_shared_and_only_there` (its eight angles) and the block row;
- the tangent check dropped: `a_tangent_on_a_drums_rim_is_tied_by_its_parting_each_way`;
- `cuttable` admitting any curve: survives, an equivalent mutant on a solid. An edge whose faces each pass `cut_on_its_face` is a line or a circle already: two planes meet in a line, and a circular cylinder's coordinate lines are rulings and circles. The shared `cut_carrier` keeps the curve check explicit.

**Census.** The ci profile, the named groups with the slow set, `face_face_touch` and the sweep reds, the kinds that move (expected: `VertexEdgeOffPlanes` and `EdgePointOffPlanes` falling), and no test moving from built to refused.

## Next

Two widenings, in this order:

1. **A circle rim on planar faces.** The cut is taken at the meeting's own parameter (the reading's, never a foot), so it needs no line: let `PointTies::cuts` take a circle carrier for a meeting's cut, and let tier 3′'s scope admit a line or a circle between planar faces. Check that the plane reading of an arc piece off its carrier and span holds (the cover is `arc_cover`'s). The vertex-on-an-edge cut keeps its line foot until it reads one on a circle.
2. **A circle rim on a cylinder face**, which the two bodies need:
- the pieces are lifted on the circle's carrier and span, as a line's are on a plane;
- the cylinder face's chart reads each arc piece by its parameter range;
- the cut's class name stands for the point on the face's lifted boundary.

Check it against `boundary_of`'s lift of curved rims (its `Lift`/row reading) before specifying. It is the unit after the crossing unit.
