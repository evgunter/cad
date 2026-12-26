---
id: a-line-or-circle-refusing-as-a-splines-walk-has-four-answers
kind: issue
title: A line's or a circle's on-carrier reading that refuses as a spline's walk cannot happen, and its readers answer it four ways
status: open
opened: 2026-12-25
priority: P3
cost: M
---

`Curve3::on_carrier` refuses as `CarrierRefusal::Escalated` or `CarrierRefusal::Unwalked`. Only a spline is walked, so on a line or a circle the second cannot happen, and the type does not say so. The readers that know their carrier is one of the two each answer it in their own way:

- `RimUnread::from` (`crates/topo/src/rim_wedge.rs`): a kernel fault, `RimUnread::Fault`;
- `circle_refusal` (`crates/topo/src/boolean/reduce.rs`): `BooleanError::ClassificationInvariant`;
- `RingOuterVerdict::of_carrier` (`crates/topo/src/validate.rs`, check 9): `RingOuterVerdict::Unread`, a limit of the reader's;
- `Places::passes` (`crates/topo/src/region.rs`): the point is not decided passed.

Found by the review of PR 11006. What would close it: a reading on a line and a circle that refuses with an `Indeterminate` alone (`geom`'s private `ClosedForm` is the list of the two), which these sites call and `on_carrier` goes through, so that the arm goes away at each.
