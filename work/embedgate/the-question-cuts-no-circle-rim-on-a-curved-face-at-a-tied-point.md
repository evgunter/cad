---
id: the-question-cuts-no-circle-rim-on-a-curved-face-at-a-tied-point
kind: issue
title: The question cuts a rim at a tied point only on planar faces, so a decided point meeting on a circle rim of a cylinder face refuses (EdgePointOffPlanes)
status: open
opened: 2026-12-15
priority: P1
cost: H
refs: [the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid, the-gate-has-no-tie-reading-for-two-edges-along-one-curve-inside-a-solid]
---

## Finding

The question cuts an edge's rim at a tied point (PR 8729's cut, `clearance::boundary_of`, `PointTies::cuts`) only on a face that is a plane. Each piece is then read off its carrier and span alone, as a plane reads a rim. A face that is not a plane, holding a cut rim, does not lift: "a face whose rim a tie cuts where the cut does not read".

The crossing unit (`the-gate-has-no-tie-reading-for-two-edges-crossing-inside-a-solid`) keeps that scope. A decided point meeting where either edge bounds a face that is not a plane refuses `EdgePointOffPlanes`.

The two landing-census bodies need more:
- `face_face_touch::a_rod_on_a_plate_records_its_touch_and_a_bridge_lands_it`;
- `face_face_touch::a_cut_reads_the_records_its_tools_solids_hold`.

Their meeting is the line `31v3` and the half circle `42v1`, tangent at (0, 2, 0.6). `42v1` bounds the rod's cylinder wall (`13v5`/`16v5`) as well as the bridge's planar floor. So with HELDRECORDS' carry fix and the crossing unit, they refuse `EdgePointOffPlanes`. Both are valid on main.

## Next

Widen the cut to a circle rim on a cylinder face:
- the pieces are lifted on the circle's carrier and span, as a line's are on a plane;
- the cylinder face's chart reads each arc piece by its parameter range;
- the cut's class name stands for the point on the face's lifted boundary.

Check it against `boundary_of`'s lift of curved rims (its `Lift`/row reading) before specifying. It is the unit after the crossing unit.
