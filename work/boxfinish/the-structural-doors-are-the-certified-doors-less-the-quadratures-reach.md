---
id: the-structural-doors-are-the-certified-doors-less-the-quadratures-reach
kind: issue
title: At a certifying scalar the _structural doors are now the certified doors less the quadrature's reach: whether they earn their place
status: closed
opened: 2026-12-11
closed: 2026-12-24
priority: P3
cost: E
---


Filed by `oneround/certified-role`. That unit made a role's sign certify
through the scalar's own lane at every door (`topo::props::Round::certify`
reads `T::quad_lane()`). So at `f64`, `Interval`, `Probe` and `Sym` the
`_structural` doors that read a role (`validate_geometric_structural`,
`validate_pseudomanifold_structural`, `classify_shells_structural`)
now give the certified doors' verdicts on every body the closed form
computes. They refuse typed (`VolumeUncomputable`) on a face that needs
the quadrature. `contact_marks_structural` and
`mass_properties_structural` read no role and did not change. `role_battery_tests` holds that on its battery at ε 1e-9
and 1e-12.

What they still add is the call at a dual (no `CertifiedPolicy`
bound), where DL3 as signed on PR 8350 says the finding is the base
scalar's on the value channel. Their callers outside `topo`'s own
tests are `topo/examples/lane2_e2e.rs` and nothing in production
(grep over `crates`, `demos` and `tools`). Whether a validator at a
dual means anything, and so whether the twins stay, is the PR 8350
units' question. This row is the evidence for it. `[simple.checks]`
retires a door that exists only for checks.

## "A face needing quadrature refuses typed" is pinned by no topo row

That sentence is the whole of what `_structural` still means at a
certifying scalar. The mutant
`StructuralPhase::NoLane => PlusVCheck::Through(T::quad_lane())`
(`topo::validate::structural_via`) survives topo's suite (PR 9016's
review). The mutant makes the structural door measure through the
certified quadrature. A row on a body with a quadrature face (a
cylinder cut by a plane at an angle, so no closed form reads it), held
`VolumeUncomputable` at the structural door and validated at the
certified one, would pin it, if the doors stay.

## Closed (2026-12-24, tracker clean-up): merged into `check-7-at-a-dual-hands-on-its-own-round-zero-beside-roles-read-at-the-base`

Both rows ask what the four `_structural` doors of `crates/topo/src/validate.rs` are for. The survivor would bar them at a dual by their bound; this row adds that at every other scalar they are the certified doors with less reach, and that production does not call them.
