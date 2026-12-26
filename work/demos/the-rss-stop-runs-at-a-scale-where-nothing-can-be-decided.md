---
id: the-rss-stop-runs-at-a-scale-where-nothing-can-be-decided
kind: issue
title: The plate's RSS stop scales its tolerances to ε/64, where no bound between the certified worst case and the RSS can be decided
status: closed
opened: 2026-12-26
priority: P2
cost: M
closed: 2026-12-26
branch: demos/rss-scale
---


`demos/tour/src/tolerance.rs`, `certified_study`, sets the certified worst
case beside the RSS's 3σ figure and places a bound between them. Its
tolerances are scaled to ε/64. The scale was chosen when a box of about ε was
the widest that certified. The plate now certifies 0.625 of the shop's own
tolerances in one leaf (`tolerance::ceiling`), so the scale is only a habit.

What it costs: at ε/64 the window between the two answers is 6.8e-12 m,
against an escalation threshold of 1e-8 m, so the bound HOLDS at the assertion
node though the certified worst case reaches under it. At σ = 0.01 mm the
window is 0.022 mm, by the stop's own closed form. There the bound could be
decided: the certified half would find the corner where it fails, and the RSS
would still say that it holds. That is the disagreement that the stop exists
to show.

## What a rescale moves

- The box's corner is under the bound by construction, so it no longer
  certifies in one leaf: the drive splits, the requirement reads `Mixed`, and
  the stop needs a leaf budget like stop 1's (`starved`). The budget and its
  cost have to be measured.
- `print_divergence`, `definite_arm` and the stop's assertions (`Holds`, a
  margin under ε, a window under Kε) all say the present scale's answer.
- `the_plate_verdicts_hold_their_bits` (`demos/tour/tests/tolerance.rs`) pins
  the `certifiable:` line of `PINNED` at each of the three ε rows: the nominal
  verdict's bits, the Monte Carlo tally and web, and the leaves' masses. At a
  scale that is not a multiple of ε, one line may serve all three.
- The kernel keeps its own copy of this stop at the old scale
  (`m10_6_r1_probes_interval`, `m10_6_ci_rows_interval`), and those need not move.

## Closed

The stop is `tolerance::rss_against_worst_case`, over `tolerance::jig_study`:
σ = 0.01 mm on each radius, ±0.005 mm on each hole's centre, and a floor of
0.550 mm. By hand the web's worst case is 0.530 mm and the RSS's 3σ figure
0.554 mm, so the floor stands between them. The drive finds the corner under
it in 48 leaves.

The first study's own tolerances cannot carry the point, which this row did
not see. Its spacing is a uniform ±0.05 mm on each centre and leads, and a
uniform's 3σ is wider than its box, so its RSS reaches 0.422 mm and its worst
case 0.440 mm: the RSS is the more careful of the two there. So the stop could
not share that study's drive, and keeps the shop's σ with a jig's centres.

At ε = 1e-6 the escalation band is 0.01 mm, and the corner's leaf is 0.0025 mm
under the floor, so the stop says there that the corner is unresolved.
