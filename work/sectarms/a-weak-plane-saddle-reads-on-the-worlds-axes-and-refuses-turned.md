---
id: a-weak-plane-saddle-reads-on-the-worlds-axes-and-refuses-turned
kind: issue
title: A plane met by a wall in a weak saddle reads on the world's axes and, turned, runs the accounting out of cells
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found on PR 10186, tracing a refusal that its review saw change name.

## What happens

The wall `z = (g/2s)(x² − y²)` over `x ∈ [−0.07s, 0.13s]`,
`y ∈ [−0.12s, 0.08s]`, against the plane `z = 0`: a node at the origin
whose lines are square to each other. With `g = 0.01`, `s = 1` and ε 1e-9:

| pose | answer |
| --- | --- |
| on the world's axes, also moved 100 m out | read: one node, four arcs, under 1 s |
| the pair turned 0.9 rad about `(2, −1, 3)` | `Pinched`, `NurbsSectionRead::CriticalUnread`, 14 s |

Turned, all four arcs certify, and the chart accounting
(`exhaust::account_chart_partner`) then runs out of its 200 000 cells
(`SsiError::CellBudget`). Turned, `g = 0.1` and
`s = 100` refuse alike, and `g = 1` is read, in 12 s. The turn alone does
it, and it is not PR 10186's: with that PR's point reading switched off the turned
poses tried at 1e-9 refuse there too.

Where that PR moves a refusal here from `SectionLimbRead::TubeTransversality`
is the same pose further out (`s = 100`, 1e5 m out, ε 1e-9; `s = 1`, 100 m
out, ε 1e-12): an arc's end was not placed there and now is, so the search
goes on to the accounting, which refuses.

## A guess, not checked

A curved partner is read in the pair's own frame (`ssi::enclose::Seat`),
and a plane's in the world's (`ChartPhi::seat` answers the world for it).
A box of a turned wall along the world's axes is wider by the turn, across
the plane, than the wall's own height over it, and a weak saddle stands
near the plane over most of the wall.

`a-spline-node-the-reading-cannot-account-for-reads-as-a-tangency` is the
same budget met by lines near each other.

## Done when

The turned pose answers as the unturned one does, at the three ε.
