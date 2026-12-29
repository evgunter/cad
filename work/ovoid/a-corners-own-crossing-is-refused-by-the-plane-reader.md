---
id: a-corners-own-crossing-is-refused-by-the-plane-reader
kind: issue
title: A corner's own crossing is refused where its lobe is past ε/√2, beside a touch, or between two ellipse arcs
status: open
opened: 2026-12-27
priority: P2
cost: M
---

A corner may stand up to ε off its arc, and a leg turned by `φ` then crosses the arc
`off/φ` away. Until there the two part by at most `off`, and that is the corner's own
(DESIGN `[topology.census]`). Profile's pass of an ellipse arc's pairs
(`crates/profile/src/meeting.rs`, `read`) excuses such a crossing where the reader names it
in `Meetings::took_in`, since that says that one curve is within the zero of the other all
the way to it (`run_joins`, `crates/geom-brep/src/curve_pair.rs`).

**Was**: each was a `Crossing`. Lines leaving an ellipse arc's end on its outer side, so
that nothing crosses, 400,000 drawn a tolerance over arcs of 5 cm to 1 km:

| ε | read as a crossing, or as a meeting with no kind, before | after |
|---|---|---|
| 1e-9 | 385 | 0 |
| 1.37e-12 | 40,445 | 0 |

**The lobe is measured against the arc as it is run**, which is the stored ellipse moved to
pass through the arc's start vertex (`placed_ellipse`, `crates/geom-brep/src/mapped.rs`),
and is the arc that is built. So of a loop whose corner stands up to ε off, one way round
the corner is the arc's end and stands as far off the arc as it is stored; the other way
it is the start and stands on it. Such a loop can then validate one way round and refuse
the other: of 1,411 drawn with a lobe of 1.0 to 1.8 ε against the stored ellipse, 195
validate from the start and none from the end, the deepest 1.66 ε against the stored arc
and 0.705 ε against the one that is run (PR 11832's review).

**What still refuses**, by the arc as it is run:

- **A lobe between `ε/√2` and ε.** `run_on_curve`
  (`crates/geom-brep/src/curve_face/carrier_distance.rs`) reads two distances, from a plane
  and in it, each on a band narrowed by `√2`. For two curves given in one plane the first
  is zero, and the second could have the whole band. Of corners drawn evenly to 0.95 ε off,
  with a line back over the arc, 2 to 7 in a hundred.
- **Two ellipse arcs**: `run_on_curve` reads a run along a line or a circle alone.
- **A touch in the corner's run**, which is `TangentialContact`: two that part by less than ε
  and come together again without crossing are nearer than two that cross. Read from another
  vertex of the loop the same place can be named a crossing. `seg` refuses it
  of lines and circles too, so the two readers would have to change together.

**Closes when** a corner whose legs part by no more than ε before a crossing or a touch
validates, for every pair of kinds, and one just past does not, by the arc as it is run.
