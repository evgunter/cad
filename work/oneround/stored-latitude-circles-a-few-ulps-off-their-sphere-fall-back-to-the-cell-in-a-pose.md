---
id: stored-latitude-circles-a-few-ulps-off-their-sphere-fall-back-to-the-cell-in-a-pose
kind: issue
title: Stored latitude circles a few ulps off their sphere fall back to the cell in a sphere pose, because the pose places a row at asin(Z/R)
status: open
opened: 2026-12-15
priority: P3
cost: M
parent: site-rounding-charges-owed-a-re-posing
design: true
refs: [9030]
---

## Finding

From ONEROUND U13 (PR 9030, `oneround/chart-turns`), raised by its
review (M2).

`crates/topo/src/injective.rs`, `on_sphere`, decides whether a stored
circle lies on a stored sphere. It reads the distance form
`√(|c − C|² + ρ²) − R` and the centre's offset across the circle's axis,
each at `Interval`, and holds only where each enclosure contains zero.
Its reader is `posed_extent`. That reader places each point of a row at
latitude `asin(Z/R)`, which is the point's latitude only where it lies
on the sphere. Where `on_sphere` reads no, `posed_extent` grants no
extent, and the pose places by the cell alone.

A circle stored as a revolve stores it (centre `(0, 0, R·sin θ)`, radius
`R·cos θ`, at `f64`) is generally off its sphere by a few ulps of `R`.
Over 1,194 such circles (R ∈ {1, 2.5, 7, 100, 1e-3} at 199 latitudes
each, and R = 2.5 about `(300, −17.3, 42)`), the same at ε 1e-9 and 1e-12:

| reading | on the sphere |
|---|---|
| each enclosure contains zero (`on_sphere` today) | 1,099 |
| the squared residual within `8u·max(R², 1)` (before PR 9030) | 1,143 |
| the distance form `Zero` at the band | 1,194 |

The worst offset is `5.7e-14`. The review's own construction counted
1,115 of 1,194 today against 1,166 before.

**On bodies**: a no is a fallback, not a refusal. On the review's 126
bodies (72 revolved sphere zones, 54 balls through plates) the verdicts
and the cell receipts were identical before PR 9030 and after it.

**What is open**: whether a row a few ulps off its sphere can be placed
in a pose without the extent losing the face, and at what cost.

