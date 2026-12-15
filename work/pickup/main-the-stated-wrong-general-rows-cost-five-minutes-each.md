---
id: main-the-stated-wrong-general-rows-cost-five-minutes-each
kind: issue
title: Main: the stated-wrong-general rows cost about five minutes each, while their doc and the timing note still read them as a fast-set row
status: open
opened: 2026-12-13
priority: P1
cost: E
---


## Measured

`topo::all a_bending_carrier_on_a_spline_wall_takes_the_general_lane::a_stated_wrong_general_row_keeps_its_term_at_f64`
is in the slow set on main: `.config/nextest.toml`'s `ci`
`default-filter` names it, which is why main's gate is green with it.
Its doc in the test file still says it "runs on every pull request", and
the timing note in `.config/nextest.toml` still reads 0.26 / 0.35 s.
Timed on hosted CI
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

What it costs on the nightly, and when it turned (0.35 s to about
300 s), were not read.

## Asks

Find the turn (bisect on the row's time) and make the rows cheap again,
or say why five minutes is their cost; set the stale doc line and the
timing note right either way.
