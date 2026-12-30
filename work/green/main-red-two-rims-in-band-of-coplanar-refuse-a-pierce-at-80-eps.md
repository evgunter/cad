---
id: main-red-two-rims-in-band-of-coplanar-refuse-a-pierce-at-80-eps
kind: issue
title: Main red (slow set): two rims 80 ε off coplanar refuse a pierce where the row wants a decision
status: open
opened: 2026-12-26
---

`sweep::all a_ruling_lying_on_a_wall::two_rims_the_band_reads_coplanar_are_one_curve_only_within_it`
(`crates/sweep/tests/a_ruling_lying_on_a_wall.rs:895`) is red on clean main `520274d0ec5` (hosted, slow set, ε 1e-9; run 51973129117).
At k = 80 the union `t ∪ b` is refused `CurvedPierceUnsupported`, where the
row wants it to escalate on `geom_brep::ConicBendRead::Bend`.
