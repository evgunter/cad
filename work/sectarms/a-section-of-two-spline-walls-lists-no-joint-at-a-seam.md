---
id: a-section-of-two-spline-walls-lists-no-joint-at-a-seam
kind: issue
title: A section of two spline walls lists no joint where it crosses a closed wall's seam
status: open
opened: 2026-12-29
priority: P2
---

## What

Where the section of a spline wall and an implicit partner crosses a closed
wall's seam, the listing joins the two arc ends that are one point there
(`SectionJoint`, `crates/geom-brep/src/pair_section/spline_implicit.rs`). The
section of two spline walls lists none (`joints: Vec::new()`,
`crates/geom-brep/src/pair_section/spline_pair.rs`), so its arcs end at the
seam, and the Boolean mints no vertex there.

By reading. No solid is known to reach it: the one pose tried, two closed
walls that cross, refuses sooner (`GermFrameUnsupported`).

## Done when

Two spline walls whose section crosses a seam of either inside both faces
meet in a body.
