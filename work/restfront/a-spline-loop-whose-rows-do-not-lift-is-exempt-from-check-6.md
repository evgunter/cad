---
id: a-spline-loop-whose-rows-do-not-lift-is-exempt-from-check-6
kind: issue
title: A spline face whose loop has an unstored row or a missing joint element reads no chart side, so check 6 exempts it
status: open
opened: 2026-12-21
priority: P3
cost: M
refs: [a-wrong-sense-spline-wall-whose-loops-wind-a-closed-channel-passes-check-6]
---


Moved off `a-wrong-sense-spline-wall-whose-loops-wind-a-closed-channel-passes-check-6`
when PR 9729 closed that row's closed-channel class.

Check 6 reads a spline face's sense through
`topo::spline_trim::chart_side`; a loop with an unstored row or a
missing joint element answers `ChartSideUnread::Unlifted`, and the
face is exempt. Measured on three `Approx` faces of bodies that refuse
elsewhere (`r1_lane0_e2e::the_interval_seam_refuses_at_every_public_door`,
`offc_r1_probes::a_skinned_base_approx_face_earns_the_germ_pair_refusal`).
A body carried at a dual scalar with fitted rows stores none. No
accepted body is known to reach this exemption; a row that does, and
then a reading of its side, would close it.
