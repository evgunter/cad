---
id: a-spline-loop-whose-rows-do-not-lift-is-exempt-from-check-6
kind: issue
title: A spline face whose loop has an unstored row or a missing joint element reads no chart side, so check 6 exempts it
status: closed
opened: 2026-12-21
closed: 2026-12-25
priority: P3
pr: 10970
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

## Closed (2026-12-25)

Check 6 refuses such a face now: `ValidationError::SplineSideUnread` with
`SplineSideWhy::Unlifted`. No accepted body is lost by it. Over the fast
suites of `topo`, `sweep`, `verbs`, `editor-core`, `step-import` and
`step-export`, every body that holds such a face is refused by another check
too.

At a dual, a face whose rows are not owed (`topo::pcurves`' `not_owed`) does
not lift either. The product that a dual finishes is validated at its base,
where the rows are. Four doors run check 6 at a dual when they are asked:
`geometric`, `validate_geometric_structural`, `contact_marks_structural` and
`validate_pseudomanifold_structural`. The second refuses every spline face at
check 7 already, having no flux for it, and `geometric` makes no check 7. What
was run: a lofted body at a dual, whose rows lift, passes `geometric`; and a
rod whose top is trimmed on a flat spline sheet was refused by the first three
before this change (`SliverDihedral`). No sound body that a dual refuses for
this alone was found, and none was proved not to exist.
