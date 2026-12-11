---
id: the-narrow-sector-rods-profile-does-not-validate-at-1e-6
kind: issue
title: The narrow-sector rod fixture's profile does not validate at ε 1e-6 (ArcDiameterClearance), so its row panics before asking anything
status: open
opened: 2026-12-10
priority: P2
---


Found by PR 8769's measurement (hosted `probe.yml`, ε 1e-6, slow set):
red on main's tree (run 48634755046, main `df0e599bd9`) and on the
merged head (run 48634796128) alike, so not that PR's.

`self_intersection_proves_injectivity`
`a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`
(named `…_and_refuses_turned_at_the_pair_budget` on main) panics in
0.01 s at `crates/sweep/src/test_support/keyed.rs` (~:114): "the
fixture's profile is a valid loop set: Escalated { site: Segment(loop
0, segment 1), gate: ArcDiameterClearance, … }". `sector_rod` builds
radii `1e-3` and `1e-4` (and `1.3` times each) at every ε; at `1e-6`
one of them is within the arc-diameter clearance of the band. The
nightly's 1e-6 row is therefore red on this row and asserts nothing.

The fix is the fixture's: scale the radii with ε, or stand the small
radius down by name below the ε it builds at
(`test_utils::vacuity::stood_down`), not a silent return.
