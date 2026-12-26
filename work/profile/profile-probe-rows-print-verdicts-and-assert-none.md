---
id: profile-probe-rows-print-verdicts-and-assert-none
kind: issue
title: Seventeen profile probe rows print what the doors answered and assert none of it
status: open
opened: 2026-12-25
priority: P3
cost: E
---



## Finding

Seventeen `#[test]` rows of `profile`'s `all` binary, none of them
`#[ignore]`d, print what a door answered and assert nothing about it.
Found by reading; not run, so no answer is quoted here. Each reds on a
panic, or on an `unwrap`, `expect` or `unreachable!` where it has one,
and on nothing else.

**The name or the doc states a claim that nothing checks:**

- `p4_a_line_partner_corner_with_a_negative_rho_arc_leg`
  (`crates/profile/tests/enclose_refusal_r2_probes.rs:515`): "the gate
  must fire on it". The twelve answers go through `label` to a
  `println!`, so an enclosing radius that built would be green.
- `p6_hunt_a_surviving_no_corner_side_candidate_witness` (same file,
  `:556`): counts the line×arc corners that answer
  `NoCornerReason::NoCornerSideCandidate`, and prints the count. The doc
  of `an_arc_arc_radius_larger_than_both_carriers_refuses_as_the_enclosing_class`
  (`crates/profile/tests/arc_fillet.rs:521`) says that no row witnesses
  that reason. If this count is not zero, this row is the witness and
  should pin one of the corners it finds.
- `r1_the_two_sides_of_the_band_tell_two_stories`
  (`crates/profile/tests/r1_bool11_review_probes.rs:554`): a
  `.tangent().line_to` target 5ε and 15ε off its ray. The same file's `regime`
  already sorts the two answers into `Escalate` and `Refuse`. The
  `Ok(())` arm prints "ACCEPTED" and passes.
- `cert4r1_the_enclosure_width_scales_with_the_profile`
  (`crates/profile/tests/cert4r1_e2e.rs:98`): prints a width at each
  scale. It passes where a scale is refused, and `eye_at`'s
  `unwrap_or_default` passes it where no scale can be authored.
- `probe_unequal_legs_need_not_have_a_vanishing_cross_product`
  (`crates/profile/tests/bool8_r1_probes.rs:124`): counts the nonzero
  products and prints the count.

**Reports, by name or by doc:**

- `report_the_seam_fillet_window` (`:103`),
  `report_the_fused_fillet_window` (`:149`),
  `report_back_to_back_fillets` (`:192`),
  `report_the_arc_incoming_door` (`:243`),
  `report_the_far_scene_verdicts` (`:293`),
  `report_fixed_turns_against_the_committed_band` (`:309`),
  `report_the_recourse_at_a_far_scene` (`:461`) and
  `report_the_interval_loops_with_the_door_read_suppressed` (`:485`), of
  `crates/profile/tests/review_fillet_stored_tangency_r1_probes.rs`. The
  last says that it prints what validation answers under a mutant of
  `Core::build`, which no run of the suite builds.
- `r2_k_count_per_fillet`
  (`crates/profile/tests/review_fillet_stored_tangency_r2_probes.rs:515`)
- `r2_lily_near_kite_sections_are_where_the_demo_would_panic`
  (`crates/profile/tests/bool12r2_probes.rs:460`)
- `e2e_a_rounded_slot_authored_through_the_public_doors`
  (`crates/profile/tests/enclose_refusal_r2_probes.rs:689`)
- `r1_open_fillet_before_a_declared_continuation`
  (`crates/profile/tests/r1_bool11_review_probes.rs:243`)

Two rows beside them can skip their subject.
`p2b_unbracketed_extremes_never_swallow`
(`crates/profile/tests/blend7_review_probes.rs:283`) checks a built
fillet against its carriers, and prints how many of its sixteen corners
built without asserting that any did.
`a_large_radius_fillet_loses_its_carrier_to_the_bulge_not_the_sagitta`
(`crates/profile/tests/review_fillet_stored_tangency_r2_probes.rs:455`)
follows the levers only `if let Some(radius) = first_hit`, and nothing
says at which ε some radius is refused.

`topo-probe-rows-print-verdicts-and-assert-none` and
`r2-union-wall-probe-only-prints` are the same shape in other crates.

## What a unit here owes

A decision per row: an assertion over the printed answer, or retirement
naming the row that owns the claim, or `#[ignore]` with its run command
for a report that is still wanted, as `r2_fillet_differential_dump`
(`crates/profile/tests/review_r2_differential.rs:147`) is marked. The
answers move with ε, so an assertion is made at each ε row the suite
runs.
