---
id: the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point
kind: issue
title: The question cuts a rim at a tied point only where it is a line between planar faces, so a decided point meeting on a circle rim, on a plane or a cylinder face, refuses (EdgePointOffPlanes)
status: open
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

## Next

Two widenings, in this order:

1. **A circle rim on planar faces.** The cut is taken at the meeting's own parameter (the reading's, never a foot), so it needs no line: let `PointTies::cuts` take a circle carrier for a meeting's cut, and let tier 3′'s scope admit a line or a circle between planar faces. Check that the plane reading of an arc piece off its carrier and span holds (the cover is `arc_cover`'s). The vertex-on-an-edge cut keeps its line foot until it reads one on a circle.
2. **A circle rim on a cylinder face**, which the two bodies need:
- the pieces are lifted on the circle's carrier and span, as a line's are on a plane;
- the cylinder face's chart reads each arc piece by its parameter range;
- the cut's class name stands for the point on the face's lifted boundary.

Check it against `boundary_of`'s lift of curved rims (its `Lift`/row reading) before specifying. It is the unit after the crossing unit.
