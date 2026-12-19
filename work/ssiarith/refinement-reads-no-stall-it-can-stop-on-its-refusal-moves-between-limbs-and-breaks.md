---
id: refinement-reads-no-stall-it-can-stop-on-its-refusal-moves-between-limbs-and-breaks
kind: issue
title: Refinement has no stall it can stop on: the refused residual moves between limbs and breaks round to round, so two rounds' residuals do not show a stall
status: open
opened: 2026-12-15
priority: P2
cost: M
design: true
---


Filed by ONEROUND's `oneround/loop-stops` lane. The unit was to stop the
certificate's refinement loop (`ssi::refine::refine_by_certificate`) on
the stall rule it already computes (`refine::stopped_falling`), instead
of running on to the step budget. The stall stop was built, measured,
and not landed: it refuses walls that certify on main.

## What it refused

With the loop stopped at the first round `stopped_falling` reads, these
certify on main (`9ace174d`) and refused `RefinementExhausted { stop:
Stalled }`:

- At the default ε, three suite rows:
  `m5_pr7_ssi::a_curved_domes_oblique_arc_certifies_across_its_inflections`,
  `m5_pr7_ssi::a_rational_walls_plane_three_eps_off_its_edge_certifies_as_mid_wall`,
  `review_m5_pr7b_ssi::retirement_breadth_a_multicell_wall_is_served_or_refuses_loudly`.
- At ε 1e-12, `ssi::plane_nurbs_ssi` on the plane `z = 0.15` through the
  1 m bump of `plane_nurbs_readings` (5×5 bicubic net over `[0, 1]²`, the
  middle nine controls 0.6 up), the pair translated by 300 m along `x`
  (main: certifies in 57 s), and by 300 m and 520 m along
  `(−0.6, 0.48, 0.64)` (main: 48 s and 113 s).

## Why two rounds show no stall

Traced round by round with the stop switched off (release build):

- diag 300 m: HullValue 1.99e-12 in band, then HullValueChart 4.17e-12 in
  band (read "stalled"), then HullSupChart 1.25e-12 in band, then the
  carrier certifies.
- x 300 m: one round in band, three definite floors falling
  (3.1e-9, 4.4e-10, 5.8e-11), then HullValueChart 7.5e-12 and HullSupChart
  4.7e-12 and 1.9e-12 in band (the last two read "stalled"), then it
  certifies.
- diag 520 m: about 25 rounds, most on HullValue in band at a break whose
  value jumps 1.0e-12 to 9.5e-12 round to round as the refused break
  moves (3 to 4 samples added a round), a definite floor, then ImageMiss
  in band, then it certifies.

The certificate stops at the first limb that refuses, and limb 2 reports
its value at one break, so the residual refinement routes on is not one
quantity across rounds. `RefusedResidual::InBand` also carries no number,
so any two in-band rounds read "stalled". A variant that compared the
in-band magnitude, or only rounds refused on the same limb, would still
stop diag 520 m (same limb, value rising, then certifying).

## What closing it takes

A stall read per located span: the same spans refused in two rounds,
their residual no smaller. The certificate does not report this today,
so it is a new reading, and nothing measured it. Until it exists the
loop runs to its step budget, and the budget's `Stalled` ending names the
stall (`ssi.rs`, `STEP_BUDGET_STALL_RECOURSE`).
