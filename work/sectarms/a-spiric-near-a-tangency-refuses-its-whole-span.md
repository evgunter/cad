---
id: a-spiric-near-a-tangency-refuses-its-whole-span
kind: issue
title: a spiric edge refuses a plane that its oval only touches elsewhere, the whole span's crossings with it
status: open
opened: 2026-12-29
priority: P1
cost: M
---

The spiric × plane door reads the line where the edge's plane and the
face's meet against the edge's whole torus section, and refuses the whole
span where that line grazes either of its two ovals
(`spiric_roots`, `crates/geom-brep/src/curve_face/spiric_plane.rs`).

So two normal cuts refuse for a touch that is not on the edge:

- the line touches **the section's other oval** and crosses the edge's own;
- the line touches the edge's own oval **outside the edge's span**. The oval
  is convex, so such a line meets it nowhere else, and the span is clear.

**Done when** a graze refuses only the span that holds it: read the count on
each oval by itself, and place a graze on the span's parameters before it
refuses.
