---
id: a-section-circles-reach-skips-a-faces-isolated-vertices
kind: issue
title: Whether a section circle reaches a plane face's boundary is asked of its edges and never of an isolated vertex
status: open
opened: 2026-12-24
priority: P3
---

Found by a review of PR 10503. `face_boundary_meets`
(`crates/topo/src/boolean/ops.rs`) asks which members of a plane face's
boundary a section circle may reach, and skips every member that is not an
edge. Its marker says so: `loop-discard: unaudited`.

A lone vertex on the circle is then not reported as reached. What the caller
does next with such a circle was not traced, so it is not known whether a body
comes out wrong or is refused later.

**Done** when the lone vertex is read, or the comment names the reading that
answers for it.
