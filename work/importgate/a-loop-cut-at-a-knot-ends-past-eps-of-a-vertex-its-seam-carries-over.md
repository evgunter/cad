---
id: a-loop-cut-at-a-knot-ends-past-eps-of-a-vertex-its-seam-carries-over
kind: issue
title: An imported loop cut at a knot refuses where its vertex is built nearly ε off its printed point
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Found by the review of PR 11743 (n14, its seventh report), by run.

Where a file's edge is a whole loop, the import cuts the loop it built at the
knot beside the printed curve's start, where that is within a sixteenth of the
run's ε. It keeps the cut at the start where the knot's would end past ε from
the vertex (`opened`, `crates/step-import/src/build.rs`). It reads the vertex
as **printed** there, since the built one is not known yet.

A cylinder's hole has a mouth at each end, and a seam between their vertices.
Where one mouth's vertex stands 0.96 to 0.999 ε from its curve's start, the
import builds the other mouth's vertex along the seam from it, about 0.93 ε off
its own printed point. That printed point is at its curve's start, so the knot
is taken, and the built edge then refuses: "the start-endpoint residual at
sample 0 escalated: margin 1.0018556671567577e-6", at ε 1e-6.

It takes three things at once: a vertex within a sixteenth of the limit, a knot
on the other side of the loop's start, and a seam that carries the vertex over.
The review made 224 files for the first two, and 8 refuse so. One is
`review/PR-11743/holes/round-7/still-refused.step` on the review branch
`importgate/review-holes-in-spline-walls` (10e278903f5). Each of the 8 imports
with the cut at a knot off.

**What would close it**, neither tried:
- open the loop after its vertex is built, and read the built one; or
- try the cut at the loop's start where the built edge's end is refused.

**Done when** the 8 files import at ε 1e-6, with the short-span bodies still
coming back.
