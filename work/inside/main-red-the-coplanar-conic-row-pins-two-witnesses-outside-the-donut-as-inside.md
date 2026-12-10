---
id: main-red-the-coplanar-conic-row-pins-two-witnesses-outside-the-donut-as-inside
kind: issue
title: Main red since PR 7801: germ_coplanar_conic's outer-equator row reads point_in_solid Out at two witnesses it pins inside the donut, and they lie outside it
status: closed
opened: 2026-12-10
priority: P0
cost: M
refs: [7801, main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours, main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb]
pr: 8915
branch: inside/coplanar-conic-out
closed: 2026-12-10
---

Item 2 of GREEN's `main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb`,
and the "2026-11-27" section of
`main-slow-since-7801-the-face-door-spline-arm-runs-slow-rows-and-the-mesh-budget-job-for-hours`,
which read it as a wrong material answer.

## The finding: the row is wrong and the kernel is right

`sweep::all germ_coplanar_conic::every_op_refuses_or_answers_its_closed_form`
(`crates/sweep/tests/germ_coplanar_conic.rs`, `fixtures`, "outer equator
arc in the box top") fails on main `fb1154b5c` at three reads, in 23 s:

    A ∪ B: point_in_solid (0, 0.2, 2.5) = Ok(Out)
    A ∩ B: point_in_solid (0, -0.2, 2.5) = Ok(Out)
    A ∖ B: point_in_solid (0, 0.2, 2.5) = Ok(Out)

A is the donut `R = 2`, `r = 1/2` about `y`: a point is in it when
`(ρ − 2)² + y² < 1/4`, with `ρ = √(x² + z²)`. Both `(0, ±0.2, 2.5)` have
`ρ = 2.5`, so `(ρ − 2)² + y² = 0.25 + 0.04 = 0.29 > 0.25`: they lie
outside the tube, about `0.039` from its surface. The row's
table pinned both of them in A (`([0.0, -0.2, 2.5], true, true)` and
`([0.0, 0.2, 2.5], true, false)`). With their true membership
(A: no; B, the box `y ∈ [−1, 0]`: yes and no), the true answers are
∪ Out at `y = 0.2`, ∩ Out at `y = −0.2` and ∖ Out at `y = 0.2`: exactly
the three reads above. Every other read on the three results agrees with
the closed form.

The witnesses were never read before PR 7801: `point_in_solid` refused
`PartialTorusFace` on all three results, and the row accepted that
refusal and pinned it as an outcome. PR 7801's spline arm made the
reads answer, and the first answers exposed the table. The volume
closed forms (`π²`, `0.64`, the midpoint-rule overlap) are right.

## The fix (`inside/coplanar-conic-out`)

- Each fixture carries its operands' closed-form membership predicates
  (`in_a`, `in_b`), and a witness is a bare point: its membership is
  read from them, never typed by hand.
- `the_closed_forms_hold_on_the_operands` (fast set) checks each
  predicate against `point_in_solid` on its operand at every witness,
  and that each witness is clear of both boundaries by `1e-3` along
  each axis. That read answers on the bare donut, and did before
  PR 7801 too, so main's hand-typed `true` at `(0, ±0.2, 2.5)` would
  have failed there as soon as it was written.
- The donut fixture keeps `(0, ±0.2, 2.5)` as near-surface Out-of-A
  witnesses and adds `(0, ±0.2, 2.4)` inside the tube.
- The outcome pins drop the three "point_in_solid refuses a partial
  torus face" lines: every witness on the three results now answers.

