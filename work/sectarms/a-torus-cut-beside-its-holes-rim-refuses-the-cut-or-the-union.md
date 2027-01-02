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

Read with PR 12226's code, which is closed for PR 12141; no row holds the
table on main. No answer was wrong, and a cut at `x = 0.99` built and united at
all three.

The refusals at `n > 0` are the march's, which is
`a-torus-march-gives-up-on-nearly-every-pair-within-1000-eps-of-tangency`. This
row is the others, at `n < 0`. There the section is exact and needs no march.

**Not traced:** which pair of edges spends its budget. By reading, it is the two
ovals of one section, or an oval and a wall's seam beside the pinch: two curves
that run near each other and are not one, which `curve_pair/one_spiric.rs`
leaves to the walk.

**Seen on main, and further out than 1000 zeros** (2027-01-02, CPAIR's
cone-axis lane): a torus of centre circle 1 and tube 0.3, cut by a half-space
brick at `x = 0.7 − d`. Three ops in both orders, as placed.

| ε | `d` | what it does |
|---|---|---|
| 1e-6 | 2e-5 | builds and passes tier 3, and tier 3' fails 6 of 6, `MeetUnread(Unsettled(Exhausted))` |
| 1e-6 | 1e-4 and up | reads |
| 1e-9 | 1e-5 | builds and passes tier 3, and tier 3' fails 6 of 6, the same |
| 1e-9 | 1e-6 | the same, 5 of 5 that ran before a time limit |
| 1e-9 | 1e-7 | `ResultInvalid` |
| 1e-9 | 1e-4 and up | reads |

So at 1e-9 a cut 10 µm inside the rim, 10,000 zeros, gives a built body that
the census cannot read, where the table above has a refusal at the door. Which
pair spends the budget was not traced here either.

**Done when** the cut at `n = −1000` and its union build at the three ε, or
refuse by a name that says that the two ovals are too near to tell apart.
