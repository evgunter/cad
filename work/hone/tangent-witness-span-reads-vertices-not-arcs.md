---
id: tangent-witness-span-reads-vertices-not-arcs
kind: issue
title: the tangent declaration's witness_span projects a face's boundary VERTICES only, so an arc-bounded face's span along the locus is under-read
status: closed
closed: 2026-12-09
opened: 2026-10-06
priority: P2
cost: E
refs: [an-edges-extent-has-four-dispatchers]
---


Found by reading, during the `shell/planar-gate-misses` lane's sweep for
extents folded from boundary vertices (the shape of
`shell-clearance-footprint-reads-vertices-not-arcs`). Not witnessed by
execution.

`witness_span` (`crates/topo/src/boolean/mod.rs`) projects the two
declared faces' boundary VERTICES (`face_boundary_points`, the
`boolean/mod.rs` copy) onto the locus line and returns their union — the
extent a tangent witness is metered over — and their overlap, where the
witness samples. An arc-bounded face reaches past its vertices along the
line (an extruded disc's cap: two vertices on one diameter, so a line
across that diameter reads a span of zero), so the union under-claims
the metering extent and the overlap can miss where the faces meet.

A fix folds each curved edge's extent in through the one door
`an-edges-extent-has-four-dispatchers` names. Until that lands it is
`splitting::containment::carrier_ball`, which the shell clearance gate
reads (`shell::carrier_box`).

Moved from LEVER to HONE on 2026-11-20, by `git mv`, when LEVER merged into HONE: LEVER held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Closed

Stale on `origin/main` at f1ad5e4675 (vetted 2026-12-09, HONE vetting lane).
`witness_span` (`crates/topo/src/boolean/mod.rs`, `witness_span`) no
longer projects boundary vertices: each face's span is its cover's range
along the locus line (`crate::cover::face_cover`,
`Cover::range_along`), which holds every point of the face, arcs
included, and the union is widened by `witness_pad`. The
`boolean/mod.rs` copy of `face_boundary_points` is gone. The cover read
landed with PR 6596 (cover-levers), on the door
`an-edges-extent-has-four-dispatchers` named (closed, PR 6399).
