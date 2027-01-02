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
| z | z | both | nothing |
| x | x | both | `[0,2,1]`, `[2,0,1]`: `Step … Escalated(Sphere(CutIn), margin Invalid)` |
| y | y | both | the same two |
| x | y | -0.3 | `[0,1,2]`, `[0,2,1]`, `[2,0,1]`: `Class … ChartSingularityNotAVertex` |
| y | x | -0.3 | the same three |
| any other pair | | both | all six, mostly by the same `Class` |

## Where

Not traced. By reading only, for the `Class` refusals: `one_description_per_class`
(`boolean/nary.rs`) moves one sphere onto the other's record, and that record's pole may
fall inside a face, where no vertex stands.

## Done when

Every pole pairing above unites in all six orders at the three ε, to the sum of the
volumes less what overlaps, or a refusal that stays is named with its reason.
