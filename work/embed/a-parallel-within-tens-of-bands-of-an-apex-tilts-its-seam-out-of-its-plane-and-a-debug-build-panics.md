---
id: a-parallel-within-tens-of-bands-of-an-apex-tilts-its-seam-out-of-its-plane-and-a-debug-build-panics
kind: issue
title: A cone's parallel within tens of bands of its apex takes its seam from the start point less the centre, so rounding tilts the seam out of the circle's plane and a build with debug assertions panics
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Filed by EMBED's `embed/leg-by-the-cones-parallel` lane, from the review
of PR 10170, which met it on that PR and on its base alike.

**What happens.** `SurfaceCurve::parallel` hands its circle a seam taken
from the start point less the centre (`SurfaceCurve::circle`,
`crates/geom-brep/src/curve_pair/on_surface.rs`). The start is read by
`surface.eval`, so its rounding is that of the model's coordinates. On a
parallel tens of bands in radius, about 1 m from the origin, that rounding
is past what `SurfaceCurve::plane_surface` asserts, "a curve's seam or
direction lies in its own plane", and a build with debug assertions panics.
`[profile.release]` sets `debug-assertions = true`, so a release build
does too.

**Seen** on random strips of a cone's face near its apex: 2 of 40 seeds of
the review's probe (`rv_cone_apex` in
`crates/topo/src/cone_leg_review.rs` on
`embed/leg-by-the-cones-parallel-review-c3b667`, with `RV_AP` down to tens
of bands). No body was seen to reach it, and no wrong side was read.

**Its sibling** is
`work/cpair/a-cone-rulings-direction-is-rounding-near-the-apex.md` (closed by PR 10170): the same
assertion on a ruling, whose direction is formed the same way. Its mend, the
chart's own generator at `uv.x`, does not reach a parallel. The like for a
parallel is the chart's own radial there, a unit with no cancellation.
