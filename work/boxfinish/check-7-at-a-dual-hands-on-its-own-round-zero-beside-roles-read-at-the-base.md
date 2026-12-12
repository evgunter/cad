---
id: check-7-at-a-dual-hands-on-its-own-round-zero-beside-roles-read-at-the-base
kind: issue
title: Check 7 at a dual hands on its own round-0 parts as the body certificate, beside roles read at the base
status: parked
opened: 2026-12-12
priority: P1
blocked_on: [a-replay-finish-admits-a-body-the-builds-own-finish-refuses]
---

Found by `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (`boxfinish/piece-sort`). That unit made a dual's role its base's read: `role_walk_set`'s dual arm, `AtRestPolicy::role_walk_at_base` (`topo::props`), copies the body out and walks the members there.

## The doors

These are `validate_geometric_structural`, `validate_geometric_certificate_structural`, `validate_pseudomanifold_structural` and `validate_pseudomanifold_certificate_structural` (`validate.rs`). Each takes any `T: Decide + Bounds + AtRestPolicy`, so each takes a dual.

## What check 7 does there today

`plus_v_by_sign` builds each solid's `SignCertificate` at round 0 at the dual and hands the set to `role_walk_set`, which reads the roles at the base. Then it:

- hands the dual's own round-0 parts on as the body certificate (`SignCertificate::assembled`), beside roles read at the base;
- for a sign left unresolved, reads `bracket(part)`, the dual's own round-0 bracket, into `VolumeSignUnresolved`, beside the base's refusal.

So a second finding reads as one. A certificate-returning structural door has no sentence at a dual once the role is the base's read (`docs/prompts/designer.md` §3).

## Who reaches it

No production door does: a dual's finish is tier 2. These tests do:

- `topo` `tier3_tests::a_structural_certificate_continues_at_a_dual_to_the_closed_form`;
- `role_battery_tests::a_duals_structural_door_reads_a_needle_as_its_base` and `a_dual_reads_the_far_anchored_slab`;
- `tests/geometric_cube.rs` (the dual through `validate_geometric_structural`, and `every_structural_door_judges_orientation_at_any_scalar`);
- `tests/review_m2_pr3.rs` (`triangle_prism::<Dual64>` through the `_structural` twin);
- `tests/mate9_crossing_rung.rs::the_structural_door_at_a_dual_refuses_the_declared_seat_typed_and_backs_no_crossing`;
- `examples/lane2_e2e.rs` (`validate_pseudomanifold_structural` at a dual).

## How it closes

By bound, in the switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`, unit 5). The dual finish becomes copy-out-and-run-the-base, so nothing runs tier 3 at a dual, and the structural doors' bound then excludes a dual. Not by a check; and not by handing the base's brackets back with the roles, which would make a second finding look like one.
