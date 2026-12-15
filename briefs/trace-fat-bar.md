# EMBEDCHART re-measure + trace: the fat corner bar's torus corner of two shared wall images (P1)

Row: `work/embedchart/a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run.md`. Read it whole. The cylinder half landed in PR 8747. Left open: the torus (the fat corner bar), where `reading_in`'s both-shared arm `wall_image(s, e).is_none()` guard leaves two shared spiric wall images unread. On 12-07 a probe lifted that guard (`walls_run`) and the torus side then presented, but `graphs_of` offered no separator (`sep=[]`) and 8 asks split to the depth floor.

Read `docs/prompts/implementer.md` (it binds you), `CLAUDE.md`, `work/embedchart/program.md` and `briefs/trace-then-fix-common.md`.

## Why now
PR 9422 (merged c4d182b58a) added `Form::Cap`: a closed-form ψ for a spiric's cap on its cutting plane, read against a torus carrier and a linear separator. The fat bar is plane × torus across spiric runs, so the carrier arm may now sign what had no separator. Re-measure before anyone designs a graph separator.

## Step 1: re-measure on current main
- Witness: `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` (68 refused on 12-07), through the census door. Use the harness on `origin/embedchart/remeasure-main-a`, or stamp it yourself.
- Then lift the torus guard (`walls_run`) as a probe and measure again: does Form::Cap's carrier arm now part the two spiric runs? What does `graphs_of` offer?
- Re-measure `a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold` at Interval too (it is parked against this row).

## Step 2: decide
- If the guard lift plus the existing arms now certify, and it is local and ours: fix it on `embedchart/fat-bar` from main. Include rows pinning the reading, a crossing negative (a bar whose spiric runs truly meet), mutants each red, and the census door and the tour before and after. Open a PR, wait for `gate ok`, and report to @parent.
- If it still needs a graph separator over two spiric runs (EMBEDSMOOTH's ground), or it is a design fork: report to @parent with the trace, the measured verdicts and the options, and stop. Push the probe branch.

`embedchart/straight-rounding` (PR 9408, `first_order` / `parted_at_its_vertex`) is in flight in injective.rs: merge main often, and say if you overlap it. Update the row and work/embedchart/log.md only. Don't merge.
