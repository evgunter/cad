---
id: the-escalation-tolerating-rows-can-assert-their-answers-now
kind: issue
title: Two suite rows tolerate, and one steers around, a convergence escalation that nothing can raise any more
status: open
opened: 2026-10-12
priority: P3
cost: E
---


## What

`props_quad_converged` was retired on 2026-10-23 (`docs/K-REPORT.md`), so
no measurement refuses on it. Three rows of `crates/sweep/tests/` still
make room for it, and each asserts less than it could:

- `reach_split_gate_azimuth.rs`
  (`every_cut_clear_of_a_partial_turn_sphere_face_splits`): an arm that
  skips a half whose error text contains `Converged`, and the
  `props_refused` count behind it;
- `review_cleave_wrongarc.rs`: a filter that drops refusals naming
  `props_quad_converged` before it asserts that there are none;
- `band_annulus_host_boundary.rs` (`Cut::HostFromAbove`'s docs): cut at
  `y = 2`, because at `y = 3` the cut face once refused to measure at
  1e-12.

## The shape of a fix

Delete the two dead arms, try the `y = 3` cut, and run the three rows at
every ε. Where a half still refuses, pin it by type at the ε where it was
measured.
