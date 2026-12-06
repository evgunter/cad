# Trace and fix: a plane tangent to a hole refuses on main (P1, main-red)

Row: `work/embedchart/a-plane-tangent-to-a-hole-refuses-departure-at-its-plate-and-cutter-vertex-on-main.md`. It is filed on PR 8424's branch (`embedchart/cylinder-window-strip`), not yet on main: `git show origin/embedchart/cylinder-window-strip:<path>`. Do not re-file it; when your PR lands after 8424, edit that row. If you need to land first, carry the row in your own PR, byte-identical.
Discipline: `briefs/trace-then-fix-common.md` on `embedchart/briefs` binds.
Branch: `embedchart/plane-tangent-main-red`.

## The failure

`sweep::all wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op` fails on main at c7fa0a7c5, in `band_open_mixed_chain::embedded_in_every_pose`:
`plate ∪ cutter, as built: Refused(Uncertified { a: 1v1, b: 2v3, shared: Vertex 11v1, arm: Departure })`, at depth 0 (splits 0), at f64.
The test is in the slow set, so PR gates don't run it; the nightly does.
The rows that last held it are both closed, under `work/embedcorner/`:
- `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`
- `a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving`

## Step 1: find which merge turned it red

Bisect over first-parent main merges. Look first at today's (2026-12-05/06) embedchart merges: 8306, 8295, 8302, 8309, 8336, 8348, 8328. The embedcorner orchestrator also merges into the same file.

Report the culprit PR and the mechanism before fixing.
- If the culprit is an embedchart PR, fix it here.
- If it is another program's (embedcorner, embed, embedsmooth, …), stop after the trace and report: I will route it.

## Step 2: fix

Trace the pair's presentation at vertex 11v1, then fix at the root, soundly. No new ε.
- A refusal that newly appears where an earlier certificate held may mean the earlier certificate was unsound. Check that before restoring the old behaviour.
- Pin the test, plus a unit row for the mechanism.

Open a PR, but do not merge it. Report via send_message to "@parent" (at the end of Step 1 if it is not ours).
