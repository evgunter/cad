---
id: an-edge-partly-in-a-face-and-partly-along-its-rim-names-three-ends-and-refuses
kind: issue
title: An edge that lies in a face for one stretch and runs along its rim for another names three ends, and the gate refuses it SelfContactUnread (EdgeFace)
status: open
opened: 2026-12-23
priority: P2
---

## Finding

`slit_ends` (`crates/topo/src/census/ties.rs`) names the ends of the part of a line edge that lies in a planar face, and refuses `UnreadTie::EdgeFace` where more than two are named. The spec it follows (`the-gate-has-no-tie-reading-for-an-edge-on-a-face-inside-a-solid`) calls that case contradictory records. A valid body reaches it with records that agree.

Found by the plane-vertex lane, with its prototype for the question's refusal that comes first on this test (branch `embedgate/plane-vertex-many-edges`, `probes/plane-vertex-many-edges/prototype-and-trace.patch` onto eb80d42a8, `PROTO=SVT`):

- topo `three_solids_on_one_line::the_recourse_of_a_prism_crossing_a_face_beside_a_resting_corner_builds`, "the prism topped at 1.6, ∪ 1", 18 faces, `f64`, ε 1e-9.
- Edge 40v7 runs up x = 1.5, y = 1 from z = 1.0 (19v1) to z = 1.7 (26v5) and lies on plane face 15v1.
- Named: its own two ends, and 14v1 (z = 1.6), a vertex of 15v1's rim inside the edge.

**A reading that would explain it, not checked:** the edge lies in the face's interior on one side of 14v1 and along its rim, or off it, on the other. Three points are then on the face and only two of them end the overlap. To check first: which stretch is which, and how many overlap cells the census reads.

## What a fix has to keep

The ends are named by records and keys, never by where a point lies. The census already computes the overlap's cells at the confirm (`ef_overlap_cells`), so one cell's own two ends could pick the pair among the named ones. More than one cell still refuses where cells are counted (`one_overlap`).

On the current gate the question refuses this body before it gets here, so nothing waits on this until that refusal is fixed.
