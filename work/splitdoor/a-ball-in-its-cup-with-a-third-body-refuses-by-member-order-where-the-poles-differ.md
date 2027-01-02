---
id: a-ball-in-its-cup-with-a-third-body-refuses-by-member-order-where-the-poles-differ
kind: issue
title: A ball, its cup and a third body unite in some member orders or none, by where the two spheres' poles stand
status: dispatched
opened: 2027-01-02
priority: P1
cost: M
branch: splitdoor/ball-in-its-cup
---


Found by PR 11536's lane on main of 2027-01-02, at ε 1e-9, with its reviewer's probe.
It is no regression: the kernel of a week before refused these poses in every order.

## What

Three members: the cup, which is a block `[-2,2]² × [-2,t]` less the unit ball at the
origin, with `t` = -0.3 or 0.4; the unit ball; and a block `[-0.9,0.9]² × [0.8,1.5]`.
The cup's sphere and the ball's may have their poles on different axes. Orders are
positions in that list.

| ball's pole | cup's pole | `t` | refuses |
|---|---|---|---|
| the same axis | | both | nothing |
| x | y | -0.3 | `[0,1,2]`, `[0,2,1]`, `[2,0,1]` |
| y | x | -0.3 | the same three |
| any other unlike pair | | both | all six |

Every two of the three members unite, in both orders and at every pole.

Poles on one axis refused in `[0,2,1]` and `[2,0,1]` too, by the sphere cut-in. That
is fixed, and `crates/sweep/tests/a_ball_in_its_cup_is_cut_in_beside_it.rs` holds it.

## Where

Traced by running. Each refusal is `NaryRefusal::Class`, raised before any fold step.
`one_description_per_class` (`crates/topo/src/boolean/nary.rs`) moves the later
member's spherical face onto the first listed record (`Across::act_on`,
`crates/topo/src/one_record.rs`), and the moved member then does not finish. The
record's pole falls inside the face or inside one of its edges
(`ChartSingularityNotAVertex`), and the face's own seam now ends at no pole
(`WrapTipOffChartSingularity`). The three orders that build move the cup's face, whose
boundary keeps both sets of poles outside it. A union of two members has no such
step, so a pair never meets this there.

The output's merge does meet it in a pair. A unit ball cut at z = -0.3 into two bodies
whose poles are on unlike axes refuses to unite, with the same two findings, for the
twelve unlike pairs of x, y, z and (0.3, 0.8, 0.5). Two equal balls and a rod do so as
well (`work/borders/two-equal-balls-with-unlike-poles-and-a-rod-refuse-as-a-kernel-defect.md`).

## Tried

A moved face that takes the kept centre and radius and keeps its own poles builds
every row of the table in all six orders, to the volumes. So does leaving the spheres
of a class as they are. Neither cures the merge.

## Done when

Every pole pairing above unites in all six orders at the three ε, to the sum of the
volumes less what overlaps, or a refusal that stays is named with its reason.
