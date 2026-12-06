# Fix: square-to-both t at a run (unit 2), plus the far-side hull bridge

Row: `work/embedchart/a-run-turning-square-at-its-vertex-is-signed-by-no-separator.md`. Its "## Design revised" section binds; this is unit 2.
Unit 1, the corner-extreme stop, merged as PR 8377. Read the "## Closed" note on `work/embedchart/a-cell-past-a-vertex-only-by-the-faces-own-box-reads-the-curve-continued.md`.
Discipline: `briefs/trace-then-fix-common.md` on `embedchart/briefs` binds.
Branch: `embedchart/square-run-t`. Set the row to `status: dispatched` with that branch, in your first commit.

## Part 1: square-to-both t

`graph_of` at a run takes t square to both faces' leaving directions, falling back to today's t. Add a doc note that t is a choice.
- The probe is `TMP_G3` on `embedchart/corner-extreme-stop-measure` @ 7be033ce9; earlier probes are on `embedchart/design-square-run-A`.
- Expected on main + part 1: fat bar 191/74 (the 6 asks: door order 44, 56 at 3v1/5v3; 96, 108, 148, 160 at 2v1/4v3), tie bar 7/3.
- Pin the fat bar's 6 asks, as rows, not only as counts.

## Part 2 (separable, its own commit): the far-side hull bridge

After PR 8377 placed O against vc, the tie bar's withdrawn stops all have O stored exactly on the column at ±0.277, while the curve's own reading of V (vc) misses it by 1–4 ulps. These are two readings of one vertex, and neither encloses the other.

- **Strip side (225 decisions; O 1 or 3 ulps past vc toward the strip): do NOT bridge.** It needs the joint concession, and the design excludes it.
- **Far side (126 decisions; O 4 ulps beyond vc, away from the strip):** the PR 8377 implementer suggested reading (d) over the hull of vc and O's reading. That may be sound with no tolerance.
  - Argue it first: the strip past the hull's strip-side end holds no face point, with no concession.
  - Then build it, with rows: bridged where O lies beyond vc on the far side; not bridged where O lies past vc on the strip side.
  - If you cannot make the argument without the joint concession, do not build it. Report why.
- Expected if sound: tie bar 10/0 with part 1. Pin the tie bar's 3 asks (1v9/3v1, 7v3/8v3, 3v1/6v3), whichever way it lands.

## Report

Report the fat bar, the tie bar and the tour walk, before and after, per part. The 12 asks left at graph_run go to the sharp-notch row; do not chase them.
Couplings: PR 8188 (embedcorner lens arm in graph_read) is open. If it has merged, re-check the strip_empty `other` skip against its arm.

Open a PR, but do not merge it. Report via send_message to "@parent".
