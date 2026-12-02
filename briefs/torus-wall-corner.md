# EMBEDCHART — torus-wall-corner (implementer brief)

Unit row: `work/embedchart/a-torus-wall-meeting-another-wall-or-a-parallel-reads-no-corner.md` (P0; read it whole, from `origin/main` once the state-sync merges, else from `origin/embedchart/orchestrator`). Branch `embedchart/torus-wall-corner`. Review tier: **dual** (two reviewers, concurrent on a frozen head): a corner reading on a doubly periodic chart.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds. The row was cut by a trace, so the tracing is largely done: read the trace's results file the row cites, and its probes on that branch, before you trace further. Confirm the trace on main before building on it.

## What to build

The torus corner kinds the row lists: a wall arc meeting a parallel at a reflex angle (as `present_curved` runs on along a straight edge, `present_wall` does not), two wall arcs of different spirics (one graph over `v` where both advance the same way), and one oval continued through a vertex (`continues` for a spiric). **The witnesses turn only with the plane's side presented**, which waits on a design question (`curved-presentation-reads-plane-and-cylinder-images-only`): measure with the presentation trace's probe (`TMP_CVP`, `TMP_CVS` on `origin/embedchart/trace-curved-presentation`) ported into your `-measure` branch, never your unit's, and report what turns under it; your unit's own rows pin the torus readings directly, and body rows that cannot turn yet are pinned refusing at the plane's exit, named.

**Siblings live on `injective.rs` now**: `embedchart/clip-end-cover` (`present_chart_in`'s cover check at a clip's end), `embedchart/unparted-vertex` (two presented faces at a vertex alone), `embedchart/node-corner`, `embedchart/sphere-corner` and `embedchart/torus-wall-corner` (this round), and EMBEDCORNER's `embedcorner/curve-corner` (PR 8028: a plane corner of two curves as one run; in review). If your reading extends or competes with one of theirs — `leaving`, `curve_onward`, `corner_of`, `reading`, `graph_of`, `present_wall` — say so in the PR body and your report.
