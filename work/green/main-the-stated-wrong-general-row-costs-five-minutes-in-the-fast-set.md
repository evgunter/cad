---
id: main-the-stated-wrong-general-row-costs-five-minutes-in-the-fast-set
kind: issue
title: Main: the stated-wrong-general row costs about five minutes at f64, and it sits in the fast set whose bar is 0.25 s
status: open
opened: 2026-12-13
priority: P1
cost: E
---


## Measured

`topo::all a_bending_carrier_on_a_spline_wall_takes_the_general_lane::a_stated_wrong_general_row_keeps_its_term_at_f64`
is a fast-set row (`.config/nextest.toml` times it at 0.26 / 0.35 s;
its own doc says it "runs on every pull request"). Timed on hosted CI
with `probe.yml` (`-p topo`, slow set on):

- main `c7c9e8b553` (run 49066816475): **293.0 s** at `f64`, 294.2 s at
  `Interval`;
- `boxfinish/bare-fields` `beaefdc8ff` (run 49066818302): 370.4 s and
  366.9 s; and that branch's PR 9108 slow set (run 49064266786) 300.7 s
  and 300.5 s.

So it is main's, not that branch's: the two land within one runner's
spread of each other. A local stack sample spent the time in the
fitted lane's check 4 (`ssi::certify::chart_domain_limb`, reached from
`topo::pcurves::mint::fitted_door` ← `derive_face` ←
`mint_pcurves_of`, the row's last step).

The gate that fails a fast-set row over 1 s did not fire on PR 9108's
`test (kernel)`, which ran no `topo::all` row of this file: whether the
fast set reaches it at all on a PR, and what it costs on the nightly,
were not read.

## Asks

Find the turn (bisect on the row's time), and move the row to the slow
set or make it cheap again; say which.
