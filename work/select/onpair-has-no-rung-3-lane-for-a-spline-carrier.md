---
id: onpair-has-no-rung-3-lane-for-a-spline-carrier
kind: issue
title: OnPair refuses a spline carrier (Unimplemented): no between-sample bound like Intersection's rung-3 lane
status: closed
opened: 2026-10-13
priority: P3
cost: M
branch: sectarms/a-fitted-edge-lies-on-its-glued-face
pr: 10440
closed: 2026-12-24
---


## Finding

Filed by TANG's `OnPair` lane (`tang/onpair-description`), from its review (m5).

`Intersection` with a `Curve3::Nurbs` carrier between two analytic
surfaces certifies through the rung-3 lane (`analytic_rung3`), which
bounds the carrier between the schedule's samples. `OnPair` has no such
lane, so certification check 1 (`geom_brep::certify::run_checks`)
refuses a spline carrier on a pair `CertifyError::Unimplemented` rather
than certify it on nine samples
(`certify::tests::on_pair_meters_incidence_on_both_surfaces` pins the
refusal). No door mints one today (the must-carry doors' carriers are
lines and conics); a fitted smooth seam would need the lane.

## Closed (SECTARMS, 2026-12-24)

By PR 10440, with `onpair-on-two-analytic-surfaces-refuses-a-spline-carrier`,
which asks for the same bound: a spline on a pair of analytic surfaces is
bounded from each over its span (`certify.rs` `analytic_chart_bound`).
`on_pair_meters_incidence_on_both_surfaces` now certifies the spline it
pinned refused.
