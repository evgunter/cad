---
id: a-ringed-spline-faces-region-proof-is-read-again-for-each-window
kind: issue
title: A ringed spline face's region proof is read again for each window of its measure
status: open
priority: P2
opened: 2026-12-24
---

## Seen (SECTARMS, PR 10291, 2026-12-24)

`trim_lifts` (`crates/topo/src/props/quad_lane.rs`) asks
`loops_bound_a_region` of a face with rings, and the lane runs it on every
window of rounds a measure reads the face at. The answer does not change
between them. In a debug build a call takes 3 to 70 ms, and a measure makes
1 to 18 of them: 0.1 to 0.5 s of measures whose quadrature takes 1 to 40 s
(the pierced lens and the pocketed walls of `crates/sweep/tests/`). A
refusal costs up to twice a pass, since loops not shown clear of the band
are read once more against its zero end.

## Owed

The lift read once for a face and held across its rounds, as the chart's
extracted cells are (`held`), if the share ever grows to matter.
