---
id: the-structural-doors-are-the-certified-doors-less-the-quadratures-reach
kind: issue
title: At a certifying scalar the _structural doors are now the certified doors less the quadrature's reach: whether they earn their place
status: open
opened: 2026-12-11
priority: P3
cost: E
---


Filed by `oneround/certified-role`. That unit made a role's sign certify
through the scalar's own lane at every door (`topo::props::Round::certify`
reads `T::quad_lane()`). So at `f64`, `Interval`, `Probe` and `Sym` the
`_structural` doors (`validate_geometric_structural`,
`validate_pseudomanifold_structural`, `contact_marks_structural`,
`classify_shells_structural`, `mass_properties_structural`) now give
the certified doors' verdicts on every body the closed form computes,
and refuse typed (`VolumeUncomputable`) on a face that needs the
quadrature. `role_battery_tests` holds that on its battery at ε 1e-9
and 1e-12.

What they still add is the call at a dual (no `CertifiedPolicy`
bound), where DL3 as signed on PR 8350 says the finding is the base
scalar's on the value channel. Their callers outside `topo`'s own
tests are `topo/examples/lane2_e2e.rs` and nothing in production
(grep over `crates`, `demos` and `tools`). Whether a validator at a
dual means anything, and so whether the twins stay, is the PR 8350
units' question. This row is the evidence for it. `[simple.checks]`
retires a door that exists only for checks.
