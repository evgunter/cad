# EMBEDCHART — node-corner (implementer brief)

Unit row: `work/embedchart/a-cylinder-node-reads-no-corner-of-its-two-ellipses.md` (P0; read it whole, from `origin/main` once the state-sync merges, else from `origin/embedchart/orchestrator`). Branch `embedchart/node-corner`. Review tier: **dual** (two reviewers, concurrent on a frozen head): a separator for two faces coincident to first order at a point is the most delicate reading this module would hold.

Read `briefs/trace-then-fix-common.md` (same branch) first; it binds. The row was cut by a trace, so the tracing is largely done: read the trace's results file the row cites, and its probes on that branch, before you trace further. Confirm the trace on main before building on it.

## What to build

Read the node's three corner kinds, as the row's finding describes them: both ellipses shared (the tangent lens: a separator with a strict sign on each wedge, the trace proposes the carriers' difference `f₁ − f₂`; argue why it is sound in a cell holding the vertex, and what it must check so it cannot certify two wedges that genuinely cross), one shared (the shared ellipse's plane, the other curved edge decided onto its face's side), and the vertex alone (a plane through the vertex across the headings). Each is general where it can be (two quadrics tangent at a point, not two equal cylinders only): say what the reading admits and refuses. If the second-order reading at a vertex needs a clause in `docs/DESIGN.md` or the module doc changed (the module doc's "second order … is not built"), finish the first-order kinds and report the question.

Witnesses: the row's twelve. Instrument: the trace's census door and corner note on `origin/embedchart/trace-curved-corner`.

**Siblings live on `injective.rs` now**: `embedchart/clip-end-cover` (`present_chart_in`'s cover check at a clip's end), `embedchart/unparted-vertex` (two presented faces at a vertex alone), `embedchart/node-corner`, `embedchart/sphere-corner` and `embedchart/torus-wall-corner` (this round), and EMBEDCORNER's `embedcorner/curve-corner` (PR 8028: a plane corner of two curves as one run; in review). If your reading extends or competes with one of theirs — `leaving`, `curve_onward`, `corner_of`, `reading`, `graph_of`, `present_wall` — say so in the PR body and your report.
