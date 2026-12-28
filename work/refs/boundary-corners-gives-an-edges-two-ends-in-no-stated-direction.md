---
id: boundary-corners-gives-an-edges-two-ends-in-no-stated-direction
kind: issue
title: boundary_corners lists a face's edges in order but does not say which way each edge's two ends run
status: open
opened: 2026-12-26
priority: P4
cost: E
---


`pncad::select::boundary_corners`
(`crates/editor-core/src/names/interrogate.rs`) answers "the two ends of
each edge round a face in its loops' order". It does not say whether an
edge's two ends run the way the loop does. A caller who wants a face's
corners in order cannot take each edge's first end, and has to match
neighbouring edges by the name that they share:
`demos/tour/src/mcchain.rs`, `bar_outline`, does.

Either order the ends the way the loop runs and say so, or say that they
are unordered. The first is what a caller drawing an outline wants.
