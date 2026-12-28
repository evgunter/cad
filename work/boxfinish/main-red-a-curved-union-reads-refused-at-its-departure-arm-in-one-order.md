---
id: main-red-a-curved-union-reads-refused-at-its-departure-arm-in-one-order
kind: issue
title: Main red (slow set): review_curved's union reads Refused at the shared edge in one operand order, Embedded in the other
status: closed
opened: 2026-12-28
closed: 2026-12-28
priority: P1
cost: M
refs: [main-red-the-bearing-plates-violated-gap-runs-out-of-cell-pairs, main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses]
---

`sweep::all review_arm_vs_reach_probes::review_curved_unions_are_one_embedded_solid_past_the_shared_corner`
(`crates/sweep/tests/review_arm_vs_reach_probes.rs`, slow set, 1e-9; it asks nothing at 1e-6):

```
lb=0.04: B ∪ A: the solid SolidKey(1v1) is embedded; it reads Refused(Uncertified { a: FaceKey(1v1),
b: FaceKey(11v1), shared: Edge(EdgeKey(5v3)), arm: Departure, spent: Some(40) })
```

`A ∪ B` reads `Embedded`, and that is right: the body is the one that the row
`main-red-review-curveds-union-now-embeds-where-its-departure-pin-refuses` was closed on.

**The first merge that fails is PR 9588** (3b289eb4f8c, ONEROUND: a proof claims only what is true of every value
an enclosure holds), by a bisection of main's own merges (2026-12-28, this row alone, dev build, ε 1e-9). The merge
before it that touches a crate, fff221fe307, passes. PR 9588 turned the tour's bearing plate red too, which refuses
for want of cell pairs. Whether the two are one cause has not been traced.

**The rule stays** (`crates/geom-core/README.md`, "What an enclosure lets a reader claim"): the cure gives back no
allowance in ulps.

**Closes when** both orders read `Embedded` with the rule kept, and the cause is named here.

## Closed: the sum's bounds, and not the walk

The disc's wall `11v1` is stored at `u = 6e-17`, and `B ∪ A` reads its copy one turn on. `0 + 2π` is exact, so the box of
the shared arc's end began at the float `2π`; `6e-17 + 2π` is not, so the wall's own line began one float under it,
outside the box that holds it. `JointEnd::gives_up` failed by that float, the arc was not named, and the walk spent its
depth of 40 on a sliver 3e-15 wide between the two. `A ∪ B` cuts its cells elsewhere and has no sliver.

A sum's end now steps outward only where the sum was rounded inward (`interval-transcendentals/src/round.rs`), so a box
shifted holds every member shifted. Main's red and the bearing plate's are two causes: the plate still runs out of
cell pairs with this cure.
