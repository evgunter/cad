---
id: touch-margin-and-limb-2-carry-their-witness-arm-at-run-time
kind: issue
title: TouchMargin's arm and limb 2's Witness branch are compile-time facts of the scalar carried at run time
status: open
opened: 2026-12-20
priority: P4
cost: M
refs: [a-boxed-fillets-tangent-seam-refuses-its-touch-hull-at-the-extrude-door]
---


Found by PR 9656's review (the tangent touch's identity over a box).

**What.** `geom-brep` `edge_nurbs::tangent_touch_limb` returns
`TouchMargin<T>`. Its arm is chosen by `T::WITNESS`: `Scalar(T)` at an
enclosure scalar, `Enclosure(Interval)` at a point scalar, because a
point scalar cannot hold an enclosure (`enclosure_hull` is NaN at
`f64`). The arm is a fact of the scalar's type, fixed at compile time,
but every consumer carries it at run time. A test at a known scalar
matches an arm that cannot occur and `panic!`s on the other: three
such `panic!`s on PR 9656. `edge_nurbs::limb2` reuses the same branch
(`match (T::WITNESS, offset)`, the `Exact` arm into
`limb2_enclosure_as`), with the same shape.

**The change.** Choose the touch's margin type and limb 2's enclosure
arm by the scalar's trait, so a consumer at a known scalar names the
one type it holds. The one form PR 9656 considered is an associated type on the
certification trait, the enclosure scalar's being `T` and a point
scalar's `Interval`. It was not taken, for want of a clean fit beside
`Certifies`' seal and `topo`'s "no `Bounds` in default signatures"
(`edge_nurbs.rs`'s module docs). No other form was looked for, and the
review did not look.
PR 9656's `TouchMargin::decide` keeps both consumers to one decision
each, so this costs readability and tests only, not correctness.

**The test that says it is closed.** No test decides a touch through
a `match` on its arm. `TouchMargin` either has no run-time arm or is
gone, and limb 2's `Witness` branch is chosen by type.
