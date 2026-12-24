---
id: onpair-on-two-analytic-surfaces-refuses-a-spline-carrier
kind: issue
title: OnPair on two analytic surfaces refuses a spline carrier, though incidence_limbs over two analytic operands bounds one
status: closed
opened: 2026-10-15
priority: P3
cost: M
branch: sectarms/a-fitted-edge-lies-on-its-glued-face
pr: 10440
closed: 2026-12-24
---

Found by PR 5194's review (m4, and style S2).

## What happens

An `OnPair` between two ANALYTIC surfaces with a spline (`Curve3::Nurbs`) carrier refuses `CertifyError::Unimplemented` (`crates/geom-brep/src/certify.rs`, the `OnPair` arm of `run_checks`). The comment there argues that two analytic surfaces' per-sample residuals do not bound a spline carrier between samples. But `ssi::certify::incidence_limbs` over two `IncidenceOperand::Analytic` operands is exactly that bound: `analytic_limbs`' limb 2 is the implicit-composite hull, the one the `Intersection` + spline carrier path already runs through its `rung3_lane`.

The same refusal sits at two sites:
- check 1's spline-carrier gate exempts `OnPair` only so that the arm can refuse it after `plane_nurbs_pair`;
- the arm's own `Unimplemented`.

## What closing it needs

Route an analytic-pair `OnPair` with a spline carrier through a lane function that calls `incidence_limbs` with two analytic operands, as `plane_nurbs_incidence` does with one. That needs a `NurbsLane` pointer, because certify's `T: Real` cannot call the `CertifiedEnclosure`-bounded limbs. Then retire the second `Unimplemented` site.

## Merged from `onpair-has-no-rung-3-lane-for-a-spline-carrier` (2026-12-24)

### Finding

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

An `OnPair` of two analytic surfaces takes a spline carrier, its distance from each operand bounded over the span by the read a net on a chart takes (`certify.rs` `analytic_chart_bound`), with that read's refusals. Check 1 now admits a spline under every description that names a surface: a chart description that states no image has its derived one bounded over the span by the carrier's own distance from the chart (`ImageBound::Derived`). Rows: `a_spline_is_on_a_pair_where_it_is_on_both_surfaces_over_the_span` (`tests/analytic_rung3_certificate.rs`) and `Stated::Derived` in `pcurve_cache/analytic_net_rows.rs`.
