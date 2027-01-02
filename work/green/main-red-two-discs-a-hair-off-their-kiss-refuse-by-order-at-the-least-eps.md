---
id: main-red-two-discs-a-hair-off-their-kiss-refuse-by-order-at-the-least-eps
kind: issue
title: Main red at the least ε (slow set): two discs 30ε into each other refuse as a desync in one order and escalate in the other
status: open
opened: 2027-01-02
priority: P2
cost: M
---

## Measured (2027-01-02)

`sweep::all a_touch_on_a_glued_tangent_line_reads_the_glues_decision::a_hair_off_the_kiss_answers_one_kind_in_both_orders`
is red at `CAD_TOLERANCE_EPS=1.37e-12` on main `00023a7daf5`, and in the same words on `f4e1aa9ab2c`, the main before PR 12424:

```
crates/sweep/tests/a_touch_on_a_glued_tangent_line_reads_the_glues_decision.rs:424
the discs, -4.11e-11 off the kiss, ∪: one kind in both orders
  left: Err(JoinDesync)
 right: Err(Escalated)
```

It passes at 1e-6 on the same main. The two discs overlap by 30ε. No order answers a
wrong body, but one names a broken invariant of the kernel where the other says that the
pose is too close to call. The test stops there, so its later poses are not read.

Not traced: which desync it is, and since when.

`work/embedwalk/a-grazing-planes-bodies-run-the-distance-walk-to-the-depth-floor.md` names
the test too, for what the distance walk spends on its bodies.

## Done

Both orders answer one kind, and not a desync.
