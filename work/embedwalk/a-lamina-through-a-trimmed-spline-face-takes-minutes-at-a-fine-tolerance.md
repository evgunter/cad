---
id: a-lamina-through-a-trimmed-spline-face-takes-minutes-at-a-fine-tolerance
kind: issue
title: The embedding ask of a lamina through a trimmed spline face takes about 240 s at ε 1e-12, against 0.16 s at the default ε
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by PR 10001's implementer and timed by its review; that PR does not
touch the walk.

**What.** `topo::all
clearance_windows_on_a_spline_chart::a_lamina_through_a_trimmed_spline_face_crosses_it`
(`crates/topo/tests/clearance_windows_on_a_spline_chart.rs`) asks
`clearance::embedded` of a plane lamina crossing a trimmed spline face. It
answers `Crosses` at every ε, but its time grows about 1500-fold with the
tolerance:

| ε | head | time |
|---|---|---|
| default (1e-9) | PR 10001 | 0.16 s |
| 1e-12 | PR 10001 | 238 s |
| 1e-12 | its merge base | 236 s |

**Where it is spent.** Three stack samples some 5 s apart at 1e-12: one in
the walk's halving (`clearance::split_by`, `halves`, `Cell::on`), two in
`cell_region::witness` → `contain::curved_face_placement` →
`spline_region::carrier_walk`, at `Interval`. Which grows with ε, the number
of cells asked or the cost of one placement, was not measured.

**Why P3.** The answer is right. The cost is a few minutes of the nightly's
1e-12 row, and an ask on a user's body at a fine tolerance that would take
as long.
