# EMBEDCHART — sphere-corner (implementer brief)

Unit row: `work/embedchart/a-spheres-seam-circle-meeting-an-off-axis-circle-has-no-chart-that-reads-both.md` (P0; read it whole, from `origin/main` once the state-sync merges, else from `origin/embedchart/orchestrator`). Branch `embedchart/sphere-corner`. Review tier: **dual** (two reviewers, concurrent on a frozen head): a new chart reading of a corner where two curves meet transversally.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds. The row was cut by a trace, so the tracing is largely done: read the trace's results file the row cites, and its probes on that branch, before you trace further. Confirm the trace on main before building on it.

## What to build

A sphere corner where the seam circle meets an off-axis circle. Decide by the semantics which is right: a pose of the sphere in which both edges are conics (`present_posed`, PR 7113, reads an off-axis circle alone in a pose; `poses_of` tries none where a shared edge is no coordinate line), or an image kind for a non-coaxial circle on the line reading. Prefer the one that reads every sphere corner of two circles, not this lune's alone.

Witness: the off-equator lune hollow (the row names it), in the program's five poses at both scalars; then the sphere witnesses of `measure/remeasure-main-b.md` row 1.

**Siblings live on `injective.rs` now**: `embedchart/clip-end-cover` (`present_chart_in`'s cover check at a clip's end), `embedchart/unparted-vertex` (two presented faces at a vertex alone), `embedchart/node-corner`, `embedchart/sphere-corner` and `embedchart/torus-wall-corner` (this round), and EMBEDCORNER's `embedcorner/curve-corner` (PR 8028: a plane corner of two curves as one run; in review). If your reading extends or competes with one of theirs — `leaving`, `curve_onward`, `corner_of`, `reading`, `graph_of`, `present_wall` — say so in the PR body and your report.
