---
id: a-section-polygon-states-no-spline-edge
kind: issue
title: plane_section refuses a cut across a spline wall: SectionEdge states only lines and conic arcs
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`topo::splitting::plane_section` runs the split's reduce and join, so
since the split cuts spline walls a cut across one reaches its reader,
which refuses `SectionError::EdgeUnstated`: `SectionEdge` has a line and a
conic arc and no form for a spline (or a spiric) edge
(`crates/topo/src/splitting/section.rs`). A caller that needs the section
splits the body and reads the section faces.

No production caller asks `plane_section` today; only tests do.
