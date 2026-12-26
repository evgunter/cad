---
id: check-7-at-a-dual-hands-on-its-own-round-zero-beside-roles-read-at-the-base
kind: issue
title: The _structural validation doors: at a dual check 7 hands on its own round-0 parts beside roles read at the base, and elsewhere they are the certified doors with less reach
status: open
opened: 2026-12-12
cost: M
priority: P1
---

Found by `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (`boxfinish/piece-sort`). That unit made a dual's role its base's read: `AtRestPolicy::roles_at_base` (`topo::props`) copies the body out and walks the selections there; `role_walk_set` asks it for certificates already read at the dual.

## The doors

The four doors are `validate_geometric_structural`, `validate_geometric_certificate_structural`, `validate_pseudomanifold_structural` and `validate_pseudomanifold_certificate_structural` (`validate.rs`). Each is public and takes any `T: Decide + Bounds + AtRestPolicy`, so each takes `Dual64`. At a dual each now certifies every edge of the body at `f64`, on the copy its check 7 reads the sign on.

## What check 7 does there today

`plus_v_by_sign` builds each solid's `SignCertificate` at round 0 at the dual and hands the set to `role_walk_set`, which reads the roles at the base. Then it:

- hands the dual's own round-0 parts on as the body certificate (`SignCertificate::assembled`), beside roles read at the base;
- for a sign left unresolved, reads `bracket(part)`, the dual's own round-0 bracket, into `VolumeSignUnresolved`, beside the base's refusal.

So a second finding reads as one. A certificate-returning structural door has no sentence at a dual once the role is the base's read (`docs/prompts/designer.md` §3).

## Who reaches it

No finish does: a dual's finish is tier 2. But the four doors are public at `Dual64`, and these tests and examples reach the arm through them:

- sweep: `cert_m2r1_passes::m2r1_passes_dual64`, `cert_m2r1_head::m2r1_structural_dual_matches_f64_structural_and_shows_what_the_dual_loses`, `extrude_acceptance::dual_lane_value_channel_matches_f64_bitwise`;
- topo: `geometric_cube` (three rows), `mate9_crossing_rung::the_structural_door_at_a_dual_refuses_the_declared_seat_typed_and_backs_no_crossing`, `review_m2_pr3::e2e_prism_dual_lane_matches_f64`, and `tier3_tests::a_structural_certificate_continues_at_a_dual_to_the_closed_form`;
- topo, `role_battery_tests`: `a_duals_structural_door_reads_a_needle_as_its_base`, `a_dual_reads_the_far_anchored_slab`, and `a_duals_poisoned_sign_refuses_on_its_copy` (a structural certificate's measure at a dual). `a_duals_volume_roles_are_its_bases_on_the_battery` reads `shell_volume_role`, not a `_structural` door, so a bound on the doors leaves it compiling;
- `topo/examples/lane2_e2e.rs`.

**What a reader of the decision log sees there** (measured by the unit's reviewer): through the public `validate_geometric_structural` on a 10.5ε needle, `f64` logs 823 choices and 502 checks, `Dual64` 835 and 502. `editor-core::resolve::vdiff` (`Path::steps`, `first_turn`) reads only `Role::Choice`, so a path comparison across the two scalars that includes this door sees 12 choices `f64` does not make. The evaluator is not affected: the sort's and containment's role reads sit inside `side_at_infinity`'s check scope.

Any bound that excludes a dual stops these compiling, so the switch re-states or deletes each.

## How it closes

By bound, in the switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`, unit 5). The dual finish becomes copy-out-and-run-the-base, so nothing runs tier 3 at a dual, and the structural doors' bound then excludes a dual. It is not closed by a check, and not by handing the base's brackets back with the roles, which would make a second finding look like one.

- 2026-12-20 — moved from BOXFINISH to DUALFINISH by the track split (BOXFINISH log, 2026-12-20).

## Merged from `the-structural-doors-are-the-certified-doors-less-the-quadratures-reach` (2026-12-24, tracker clean-up)

**The switch (PR 9610) landed without this.** `validate_geometric_structural` and its three siblings still take `T: Decide + Bounds + AtRestPolicy`, which a dual meets, so the finding above stands and nothing else is scheduled to close it.

At a certifying scalar the same doors now give the certified doors' verdicts on every body that the closed form computes, and refuse typed (`VolumeUncomputable`) on a face that needs the quadrature. Their callers outside `topo`'s tests are an example and nothing in production. So settle first whether they stay at all (`[simple.checks]` retires a door that exists only for checks). If they stay, bar a dual by their bound, and pin the quadrature refusal, which no topo row holds today.


## Read 2026-12-26 (nothing run)

Callers at `Dual64` that the list above does not name, all in `editor-core`
tests: `m10_di_dual_corpus.rs`, `r2_m10_di_probes.rs` and
`r1_dual_probes.rs` call `validate_geometric_structural` on product bodies.
The first pins which corpus documents that door refuses at a dual (by
`VolumeUncomputable` and nothing else). A bound that excludes a dual stops
these compiling too, and the corpus row is the one that loses a claim.

A fifth public door has the same bound: `contact_marks_structural`
(`validate.rs`) takes `T: Decide + Bounds + AtRestPolicy`. By a search, its
only caller is `cert_m3r1_probes.rs`, so the question whether the doors stay
covers it. Outside tests, the search found no call to any of the four
validation doors beyond `validate.rs` and the example.
