# Trace, then fix or design: a corner of two shared arcs on a periodic chart that one_conic cannot confirm (P1, cost H)

Row: `work/embedchart/a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run.md`. Read it whole, with the rows it refs. Also read the parked row `a-planes-four-walls-at-one-vertex-are-read-by-no-presentation.md`, whose reading waits on this one.
Discipline: `briefs/trace-then-fix-common.md`. Report Step 1 before anything else.

## Step 1: trace on main as it stands

Main now carries PRs 8716, 8720, 8731 and 8736.

1. **Re-run the witnesses at f64 and Interval** and report what still refuses, and at which exit:
   - the pencil's seam (`a_pencils_cut_holds_above_and_refuses_below_at_its_walls_seam`);
   - the wall and cap on one ellipse (`a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold`);
   - the fat corner bar (`germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`);
   - the cone witnesses named in the row.
   Then measure the four-walls parked branch, `embedchart/plane-four-walls` @ fee65f4046, merged over main, on the wall-and-cap witness. That is the baseline the two rows are re-measured against together.
2. **Trace one refused ask per witness family to the cell**: the pencil, the Interval ellipse, the torus wall images, and the cone. Confirm, from geometry, the both-shared corner left unread at a straight angle on a periodic chart, or refute it.
3. **Weigh the row's two routes:**
   - (a) the periodic gate on `curve_onward` lifted, with the next edge's lift chosen by the whole turn that puts it on V and that turn carried into the reach. Prior probe: `TMP_PROBE_PERIODIC` on `origin/embedchart/trace-curved-corner`, `bb19a1bbd`/`5535a5aad`. The torus `walls_run` argument is on `embedchart/torus-wedge`.
   - (b) `one_conic` read up to the statement problem. That is EMBEDCONE's parked row, so route (b) belongs to another program: if it is the only sound route, stop and report.
   Name every reader of a both-shared `Reading::Curve` that assumes a non-periodic chart.
4. **Decide whether this is a design fork.**
   - If lifting the periodic gate is a new contract that other programs' arms read (EMBED's departure, EMBEDCORNER's quadrant and beside-wall code, EMBEDSMOOTH's separators), stop after Step 1 and report the options; I will run designers.
   - If it is a local reading inside EMBEDCHART's ground with a contained soundness argument, say so and propose Step 2.

Standing rulings: no new concessions without Ev, and the touch is one-way. The cone part may end as a note on EMBEDCONE's row rather than a fix here.

Branch `embedchart/periodic-both-shared`. Report Step 1 via send_message to "@parent" and wait for a go before Step 2. Do not merge.
