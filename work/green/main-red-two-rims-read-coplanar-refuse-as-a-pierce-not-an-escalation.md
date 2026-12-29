---
id: main-red-two-rims-read-coplanar-refuse-as-a-pierce-not-an-escalation
kind: issue
title: Main red (slow set): two_rims_the_band_reads_coplanar_are_one_curve_only_within_it gets CurvedPierceUnsupported at k = 80, not an escalation
status: open
opened: 2026-12-26
priority: P2
cost: M
---

`sweep::all a_ruling_lying_on_a_wall::two_rims_the_band_reads_coplanar_are_one_curve_only_within_it`
is red at eps 1e-9 (`crates/sweep/tests/a_ruling_lying_on_a_wall.rs:895`): at
k = 80, `t ∪ b` refuses `CurvedPierceUnsupported { operand: A, trim: None }`
where the row asks for an escalation on `ConicBendRead::Bend`. No wrong volume.

Seen by the hosted probe on 2026-12-26 on `0a4cf80146a` (TOPO's PR 11493 with
main in it, now on main), run 51953483607. Not bisected. Whether the row's
expectation or the refusal moved is open. The gate leaves slow rows out, so no
PR run shows it.
