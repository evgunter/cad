---
id: main-red-the-rod-by-a-cones-base-rim-refuses-at-a-minted-edges-start
kind: issue
title: Main red: the rod by a cone's base rim refuses at a minted edge's start endpoint at the default ε, where the row asks for its end, since PR 10890
status: closed
closed: 2026-12-27
pr: 11224
opened: 2026-12-25
priority: P4
cost: E
refs: [a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description, 10890]
---

`sweep::all a_rod_crossing_a_cones_side_at_a_tangency::a_rod_crossing_near_the_cones_base_rim_refuses_in_every_order`
(slow set) is red on main at ε 1e-9. The pose is still refused, and at another
check of a minted edge's description:

- **The row asks for** `DescriptionUncertified { Minted, EndpointEnd }`.
- **The first run, `K ∪ rod` with `K` first, answers**
  `DescriptionUncertified { Minted, Escalated { EndpointStart, sample 0 } }`,
  margin 1.1956e-9, in the band of 1e-9 to 1e-8.

The row stops at its first run, so what the other five answer was not read. At ε
1e-6 and 1.37e-12 it passes, run at `6a177e8c22`.

**PR 10890 moved it** (a cone stores its slope and not its half-angle), bisected
with the test-only check of `k_stats::replay_or_derive` off: the row passes at
`2ef88b95d1`, and is red at PR 10890's merge `db78f89c8a`. Between the two on
main, no merge touches the source of `geom-core`, `geom`, `geom-brep`, `topo` or
`sweep`. From there the refusal is the same, margin included, at `6a177e8c22`,
`401da323c3` and with main at `419a623821`.

It was not seen that day because the check made the row run past 25 minutes
(`the-check-behind-a-held-reading-makes-slow-boolean-rows-many-times-slower`).

**To do.** Read which check each of the six runs refuses at now, and say why the
slope moves the refusal from the end to the start: a margin so near the band's
edge may have moved by rounding alone, and that was not looked at. If so, the row
follows, and so do the margins that
`work/sectcone/a-crossing-near-a-cone-faces-rim-refuses-at-the-minted-edges-description.md`
states, whose gap this pose is.

**Closed by PR 11224.** The pose builds at the default ε in all six runs, and the
row (now `a_rod_crossing_near_the_cones_base_rim_builds_or_refuses_by_band`) asks
for that. Main at `b11d9e6b81` passes the row as it was.
