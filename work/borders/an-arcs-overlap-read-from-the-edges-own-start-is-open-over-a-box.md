---
id: an-arcs-overlap-read-from-the-edges-own-start-is-open-over-a-box
kind: issue
title: Whether an arc overlaps a lost region is read as an offset from the edge's own start, so a stretch that ends there is open over any box
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found driving the document of `a-tangent-contact-verified-at-both-ends-of-its-run-parts-every-leaf`
(work/boxfinish, the pose is there) on main at 38a3dff87d4 (2026-12-26).

**What happens.** The union's node refuses its leaf with one reading open,
`editor_core::NameRead::BesideLost`, at a margin of `[−12.3, 12.8]` in one order of the members and
`[−6.5, 6.0]` in the other. The box is ±7.3e-6. At ±1e-6 and ±1e-8 the leaf is refused too, at the same
node; what was open there was not printed. So a smaller box is no help, and the document certifies at
no width tried.

**Cause, by reading.** `Track::runs_beside_as` (`crates/editor-core/src/names/emit_topo.rs`) places a
stretch by its offsets from the edge's own start, each reduced into one period by `Track::forward`,
`x − per · ⌊x / per⌋`. A stretch that ends where the edge starts has the offset zero, held to a
rounding either way. Over a box that is nothing or a whole period, and every sum made from it spans
several radians. At `f64` it is one of the two.

The probe is `probe_n5` on `boxfinish/probe-n5`, never to be merged.

**Closes when** that document's leaf leaves the reading decided, with a row over a box in which a
stretch ends at the edge's start.
