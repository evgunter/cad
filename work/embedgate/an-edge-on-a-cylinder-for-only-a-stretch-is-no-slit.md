---
id: an-edge-on-a-cylinder-for-only-a-stretch-is-no-slit
kind: issue
title: An edge that lies on a cylinder's wall for only a stretch of its length is refused, though its record may say so
status: parked
blocked_on: [11300]
opened: 2026-12-28
priority: P2
cost: M
---

`census::ties::cells_in` (`crates/topo/src/census/ties.rs`) reads a line edge on a cylinder's
wall as a slit of it only where the whole edge lies on the cylinder: both ends and the middle
within ε (`census::line_on_quadric_carrier`). An edge decided off it has no cell, and the gate
refuses its record `SelfContactUnread { EdgeFace }`.

On main today the confirm asks the same, so no record says otherwise. PR 11300 (SPLICE)
confirms a record of an edge that a curved face holds over a stretch, between two cuts of the
edge by the face's boundary or its own end, where the edge leaves the surface past them
(`census/run_on_curved.rs`). A body with such a record is then refused here. It is a refusal
and no wrong pass.

## Fix, once that has landed

- Take the cells from that reading, so that the gate and the confirm agree on the stretch.
- The slit's ruling (`clearance::slit_on_a_cylinder`) is read off the piece's two ends. Its
  argument for the slip off the wall cites the confirm of the whole edge's ends and middle,
  and has to be made again for a stretch, whose way between its ends that PR certifies.
- The edge past the stretch leaves the wall at a slope within the band. Whether the question
  can part the edge's faces from the wall there, beside the slit's end, is not known.
- Must refuse: a stretch recorded where the edge goes into the wall's material past it.
