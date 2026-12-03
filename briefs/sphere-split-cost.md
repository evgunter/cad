# EMBEDCHART — unit: sphere-split-cost (main red, P0)

You are the **implementer** for this unit. Read
`briefs/trace-then-fix-common.md` (same branch) in full first; it
binds. That covers mechanics, local-run limits (dev profile at
opt-level 1; release builds run out of memory) and PR conventions.

- **Row**: `work/embedchart/an-off-axis-sphere-body-costs-247-splits-against-its-ceiling-of-129-since-chart-image.md`
  (on `origin/main`).
- **Branch**: `embedchart/sphere-split-cost`, from `origin/main`.

## The finding

`self_intersection_proves_injectivity::off_axis_sphere_bodies_hold_within_a_small_walk`
(sweep's `all` test crate, slow set) is red on main: 247 splits
against its measured ceiling of 129. The body still holds. The
orchestrator bisected it to PR 8050 (`embedchart/chart-image`):
- green at `e284fe3ab9`;
- red at `3869c00125`.

To reproduce, run
`cargo nextest run -p sweep --test all -E 'test(off_axis_sphere_bodies_hold_within_a_small_walk)'`,
taking about 1.7 s once built.

## What to do

1. **Trace first.** Run the row at both commits. Find which face pairs,
   and which reading in `present_curved`/`ChartCurve`, now split where
   they certified before. Report the trace table (pair, depth, reading,
   enclosure width before and after) in the PR body.
2. **Fix by tightening the reading.** Likely candidates:
   - a looser `chart_box` or `rate_box` enclosure on a sphere's off-axis
     circle than the old closed form gave;
   - the join straddle hull;
   - `Frame2` mapping.

   The trace decides which. The fix must keep every enclosure sound:
   argue each step, and show a mutant red.
3. **Do not raise the pin** unless the trace shows that the old 129
   rested on an unsound read. If so, say exactly which read, and that
   becomes a question for the orchestrator.
4. **Show nothing else moved.** Run the census door on the sphere and
   torus witnesses and the tour walk, before and after.

## Coupling

PR 8049 (`embedchart/sphere-corner`) is in its fix pass. It reads
sphere corners and may replace `OnSphere` with the lifted row now that
8050 has landed. Its CI shows the same red. Read its branch and say in
the PR body whether your fix and its change compose. Do not edit its
branch.

## Done when

- A PR to main exists with the trace table and the fix, and CI has run.
- The row is set to `review`, with `branch:` and `pr:` filled in.
- `python3 scripts/work.py lint` passes.
- Your final message is your report. It does not name your model.
  Commits carry no Co-Authored-By trailer.

Do not merge.
