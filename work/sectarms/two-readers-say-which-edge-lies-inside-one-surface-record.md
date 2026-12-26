---
id: two-readers-say-which-edge-lies-inside-one-surface-record
kind: issue
title: Two readers say which edge lies inside one surface record, on different conditions
status: open
opened: 2026-12-26
priority: P2
cost: C
---

- `inside_one_record` (`crates/topo/src/boolean/ops.rs`) asks it for the edge's
  description: one key. For a spline also one line of the chart with a
  bound on the normal's turn across it, and one sense.
- `one_surface_seam` (`crates/topo/src/edge_wedge.rs`) asks it for the wedge at
  rest: one key and one sense, and never a spline, which its fold reads.

So the two answer apart for a spline line inside one wall, and for an analytic
surface with two senses. For the second the description is right as it is: it
says where the edge lies, and a face turned the wrong way is refused by the
check of the body's sides. The only such edges in sweep's fast set are 88 on
spheres whose faces two tests turn over on purpose
(`sphere_face_flips_are_refused`, `seam_siblings_flipped_together`).

Done when one function states the geometric part (one key, and for a spline one
smooth line) and each reader adds what it asks beyond that. The wedge's reader
would then answer a spline's inner line by identity too, which changes tier 3
and so wants rows of its own.
