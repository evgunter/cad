---
id: a-straddling-rate-names-the-axis-to-halve-under-a-bound-the-walk-keeps
kind: issue
title: A rate that straddles zero names the axis whose term dominates its width, under a bound the walk keeps on how far it follows a hint
status: parked
opened: 2026-12-10
priority: P1
cost: M
design: true
blocked_on: [a-split-names-the-axis-its-failed-reading-needs-halved-where-a-cell-holds-two-opposite-zero-sides]
---

## Finding

From the design fork weighed on 2026-12-10 (draws and reports on
`analysis/design-fork/a-cone-sliver-between-two-zero-rulings`). Shape A's residue
of the apex census row (a cone cell beside one shared ruling, 0.049 wide across
it at depth 40, the departure sine `[−0.053, 0.004]`) is the centred rate's
`n·Φ_uv·Δu` term: only halving `u` shrinks it, and the walk halves `v` by metres.

A probe-only hack in which a straddling rate in `sign_on`'s `departs` names the
axis of the larger of `rates_on`'s two width terms (branch
`embedcone/fork-sliver-80c2a6-zs`, run 48475593454) clears A: the 30° cone 2 → 0,
`r1_other_half_angles` 22 → 4, `r1_partial_windows` 66 → 18, the sliver `1e-3`
past a graze `Embedded` in all four poses. **Followed without limit it starves
other cells:** `r1_a_cone_on_a_cylinder` 1 → 20 (`Pairs`, 1.3 million hinted
splits), the holed plate (`LEAN`'s guard) 8 refuse `Pairs`, the notched rod 1
refuses `Departure`. The hack let a hint pick both the cell and the axis with no
bound; it also matched hints by surface pointer and rectangle overlap, so some of
the regression may be the hack's.

**Open (design):** the bound the walk keeps on how far it follows a rate's hint,
which is the trade `LEAN` already manages for the side. Lands after
`a-split-names-the-axis-its-failed-reading-needs-halved-where-a-cell-holds-two-opposite-zero-sides`,
which builds the channel this rides.
