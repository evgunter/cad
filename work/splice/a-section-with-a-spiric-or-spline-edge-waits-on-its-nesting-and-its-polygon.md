---
id: a-section-with-a-spiric-or-spline-edge-waits-on-its-nesting-and-its-polygon
kind: issue
title: A split or a section query whose section has a spiric or spline edge refuses: the nesting decides no pair with one, and a section polygon states none
status: open
opened: 2026-12-24
priority: P1
cost: M
---


Filed with PR 10664, 2026-12-24. The refusal itself is older: PR 6437
(`section-area-skips-a-spiric-or-nurbs-section-edge`) made it in place of
an area that skipped such an edge.

**What refuses.** A legal body whose cut leaves a spiric or spline (NURBS)
edge on a section's loop refuses with `JoinError::RunEdgeCarrierUnsupported`
(`crates/topo/src/splitting/join.rs`, `bounds_a_region`), at the split and at
`plane_section`.

**What it no longer waits for.** The way such a loop turns is read by the one
reader (`crates/topo/src/loop_winding.rs`), and the join asks nothing of a
section's area.

**What it waits for**, both in `crates/topo/src/splitting/`:

1. `section_loops::outlines_disjoint` decides no pair of loops where one has
   a spiric, spline or periodic edge, so a hole beside such an outline is
   placed nowhere.
2. `section::SectionEdge` has a segment and a conic arc, and no arm for
   another curve, so a section query cannot state the polygon.

**Owed.** Both, and then the arm of `bounds_a_region` goes, with a row that
splits a body on such a section and one that measures the section. A section
of one loop has no pair to decide, so the split may be able to admit it before
the first is built (not checked).
