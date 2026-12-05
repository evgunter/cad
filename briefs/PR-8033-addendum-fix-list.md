# PR 8033 — addendum fix list, part 1 (orchestrator, 2026-12-05)

For the implementer of `tesslane/projected-spline-trims` (head `06c254b763`).
Both addendum reviews approve with fixes and raise no MAJOR. This part is
adjudicated from the first reviewer's final report and postscript; **a part 2
may follow** from the second reviewer's final (`briefs/PR-8033-addendum-fix-list-part2.md`).
Start now. **One push, at the end, after part 2 or my word that there is
none**; merge `origin/main` before it. If you finish first, report and stop
(no polling).

Standing: `docs/prompts/implementer-discipline.md`. Your own target dir
outside the checkout; nothing in the shared scratchpad.

## Two errors of mine that you built on

- **"Every push" was false.** The per-PR gate runs slow-set rows at the
  default ε only (the ε 1e-6/1e-12 step runs `--profile ci`, the fast set).
  Slow rows at 1e-12 run only in the nightly. Wherever the PR body, the
  `.config/nextest.toml` comment or
  `work/tesslane/four-section-trim-rows-are-not-run-at-eps-1e-12.md` (its
  "Why" paragraph) says the cost falls on every push, say the nightly.
- **"The piece-break cut is dead code" was false** (item 1).

## Items

1. **The piece-break cut is load-bearing; give it its row.** A reviewer's
   probe: one-span rational arcs (10°–90°) of a thin ring torus's inner and
   outer equator, R = 2, r = 0.01 and 0.001, minted by `chart_pcurve` on
   `Surface::Torus { RingTorus::fixture(2, r) }`, asked over (0, 1). On the
   head all answer. With the cut off (`.filter(|&k| k > lo && k < hi && false)`
   at the cut in `net_stretches`), r = 0.01 inner 90° and r = 0.001 inner at
   every angle and outer 30°–90° refuse `ThroughSingularSet`; on a torus face
   the mesh then ends `UnsupportedCurve`.
   - Add it as a static row (a witness you can write down: no search), and
     confirm that mutant goes red on it.
   - Delete `work/tesslane/a-projected-nets-parts-are-cut-at-piece-breaks-no-row-reads.md`
     (it exists only on this branch, and its premise is false).
   - True the three places that describe the cut: its paragraph in
     `speed.rs` (what the cut is needed for, as the code now stands), the
     mutant table, and the PR body's "For the reviewers" bullet.
2. **`PART_RESTRICTIONS`' doc says what does not happen.** "Any other reads a
   sound, looser bound" is false for an arc in the core circle's plane on a
   thin ring, taken as an unminted one-piece net: R = 2, r = 1e-3 at every
   angle and r = 1e-2 at most, it spends the budget and refuses
   `ThroughSingularSet`, though the curve stands r off the core. Say in the
   doc what happens. Then measure where a MINTED arc (through `chart_pcurve`,
   so cut at its breaks) starts to refuse — smaller r, wider arcs up to 179°
   — and file one row with the range: P3 if a minted arc refuses (an imported
   thin ring with rational-arc equators would not mesh), P4 if only the
   unminted net does. The refusal's name is false of the curve either way;
   say so in the row.
3. **"Four cells move" is short by three.** Against the earlier lever (this
   head rebuilt at depth 0 with the restricted box and no hull lever), cone ×
   ball at δ 2e-4 also moves on three op cells (46956→46954 twice,
   44074→44072). Re-take the comparison and state its scope and every cell.
4. **One keying of the chart.** `net_stretches` re-derives `core` from the
   chart for halving while `projected_speeds` picks the `Lever` per chart for
   reading, and the halving test runs against an axis on a plane chart, which
   reads no lever. Make the halving follow the one keying, so a chart that
   reads no lever halves nothing. This is a non-test change: if any bound,
   count or digest moves, re-baseline and report exactly what moved and why;
   if nothing can move, say why. If it turns out not to be one small change,
   stop and tell me what stands in the way rather than building a seam.
5. **"519, counted" is prose** (`speed_net_rows.rs`, the answering budget
   row's doc): no row reads a count, and the clock row is the budget's only
   holder. Keep the clock row; no counting seam is to be added for it. Cut
   the number, or state it as a measurement with its date-free scope, and
   say at the clock row that it is the one holder and by what margin
   (5 ms against 2 s against 18.7 s unbudgeted).
6. **The 2.0 allowance's reason is an analogy.** Where `part_stretches` /
   `tube_far` give the halving factor as the reason for 2.0, say what is
   true: a margin over the measured spread (yours; a reviewer's independent
   maximum over 101 turns is 1.262), not a derivation, scheduled by
   `the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved`.
7. **PR body, "What still refuses"**: the first bullet says the rod cell
   waits on PR 7573, which has merged and is in this head. Re-read that cell
   on the merged tree and say what it does now.
8. **The 1e-12 rows (ruling, on the nightly's cost alone).** The four
   stood-down rows are about 75 minutes of row time at 1e-12; by a
   reviewer's phased run about 74% of a row there is its own checks (the
   enclosed volume above all) and about 2% is `tessellate`. The two
   near-pole rows (rod by the pole, rod round the pole) are the bound's hard
   case and are among the four.
   - **Run all seven at 1e-12. In the four costly rows, stand down the
     enclosed-volume check alone at 1e-12** (same door, `kernel_limit::at_row`
     + `vacuity::stood_down`, its text naming the volume check); keep the
     winding and the sampled distance.
   - **Measure first** (not measured by anyone yet): each of the four rows
     at 1e-12 with the volume check stood down, time and peak memory. A row
     at or under the costliest kept row (548 s) stays in. If one is over,
     that row stands down whole as now — but the two near-pole rows are kept
     ahead of the ball centred outside the wall and the cone against a ball:
     if something has to give, those two give first.
   - `stood_down` is a print that gating jobs discard (its own doc); that is
     the tree's standing door and no new mechanism is wanted here. The
     durable record is the P3 row: re-title and re-write
     `four-section-trim-rows-are-not-run-at-eps-1e-12` to what is finally
     stood down (the volume check on N rows, or whole rows), with the
     measured times. `work.py lint` must pass.
   Do this item last; part 2 may amend it.

## Report

≤150 lines: per item what changed (or why not), what moved, the measured
1e-12 times, rows filed or deleted, the mutants re-run, and the PR-body
passages that change (as a message; I splice them). Then the head, once
pushed.
