---
id: a-corner-whose-other-edge-is-on-neither-chart-axis-has-no-second-reading
kind: issue
title: A face that turns off a shared section at an obtuse corner onto an edge that is no coordinate line has one reading, a run on past the vertex, and no second one
status: closed
opened: 2026-12-23
priority: P3
cost: M
refs: [two-faces-each-read-by-a-run-past-one-shared-edge-at-its-vertex-are-parted-by-no-separator, a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart]
closed: 2026-12-24
pr: 10438
branch: embedgate/edge-on-its-surfaces
---

## Finding

Left by `embedgate/obtuse-corner-over-its-lines-axis`. Where a face turns
off a shared section onto its next edge at an obtuse corner, the curve
reading takes the two as one run, so its zero is past the vertex along the
next edge. A partner that runs straight on along the section has its zero
past the vertex too, and no separator holds both.

`across_the_line` (`crates/topo/src/injective.rs`) gives such a corner a
second reading, over the chart axis the next edge is held on: there the edge
has no width, and the zero stops at the vertex. That needs the next edge to
be a coordinate line. **An edge held on neither axis**, a second section or a
spiric, has no such axis, so the pair keeps its first readings and refuses
`Departure` at the depth floor.

**On main no body is known to stop there**: every corner traced for that unit
turned onto a seam or a parallel. Two bodies stop there once
`a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart`
is read too (its scratch build): the tilted rod through a rim (∪, cylinders
`8v3` and `11v1` at 10v1) and the rim crossing (sphere `3v5` and cylinder
`4v1` at 10v1). There both onward edges are section splines.

## What a fix needs

A reading whose zero stops at the vertex where neither axis holds the next
edge. A chart sheared so that the edge has no width is one way; whether the
graph's signs survive the shear is not looked at.

## Closed

A corner under a straight angle is read in columns along its next edge itself,
straight or curved in the chart and on either axis or neither
(`along_the_next_edge`), so its zero stops at the vertex. That replaces the
reading over the line's axis (`across_the_line`), which is its case for a
coordinate line. The frame is affine, so the graph's signs are read in it as in
the chart. Both bodies named above are embedded, in every op; the tilted rod
needs tier 3's fact for it
(`a-corner-of-two-section-splines-at-a-decided-angle-is-read-by-no-run-on-a-periodic-chart`).
