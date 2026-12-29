---
id: a-torus-cut-beside-its-holes-rim-refuses-the-cut-or-the-union
kind: issue
title: A torus cut by a plane within 1000 eps of its hole's rim refuses the cut, or its halves' union
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by `sectarms/a-loop-on-a-spline-chart`, 2026-12-29, beside the union of a
torus's halves cut through its hole.

A torus about `y` (centre circle 2, tube 1) is cut by the plane `x = 1 + n` zeros
of the band. At `x = 1` the plane touches the hole's rim from inside, and the
section's two ovals meet in a figure of eight.

| `n` | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| −1000 | the parts build, and the union refuses, `CurvedPierceUnsupported`, both orders | `ResultInvalid`, `LoopSelfMeetingUndecided` on `Unsettled(Exhausted)` | as at 1e-9 |
| −10 | `Escalated`, `Coincidence(EdgeOnPlane)` | `ResultInvalid`, the same | `Escalated`, `LoopTurn(Thin)` |
| −1 | `Escalated`, `Coincidence(EdgeOnPlane)` | `CurvedBooleanUnsupported` | `Escalated`, `Coincidence(EdgeOnPlane)` |
| 0 | `CurvedBooleanUnsupported` | the same | the same |
| 1 | `CurvedBooleanUnsupported` | `Escalated`, `Coincidence(EdgeOnPlane)` | the same |
| 10 | `GermSectionUnbuilt`, `CellBudget` | `Escalated`, `Coincidence(EdgeOnPlane)` | the same |
| 1000 | builds, and unites in both orders | `GermSectionUnbuilt`, `CellBudget` | the same |

No answer is wrong. `a_torus_cut_beside_its_holes_rim_is_never_a_wrong_body`
(`crates/sweep/tests/a_torus_cut_in_two_unites_again.rs`) holds that. A cut at
`x = 0.99` builds and unites at all three.

The refusals at `n > 0` are the march's, which is
`a-torus-march-gives-up-on-nearly-every-pair-within-1000-eps-of-tangency`. This
row is the others, at `n < 0`. There the section is exact and needs no march.

**Not traced:** which pair of edges spends its budget. By reading, it is the two
ovals of one section, or an oval and a wall's seam beside the pinch: two curves
that run near each other and are not one, which `curve_pair/one_oval.rs` leaves
to the walk.

**Done when** the cut at `n = −1000` and its union build at the three ε, or
refuse by a name that says that the two ovals are too near to tell apart.
