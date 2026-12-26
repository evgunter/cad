---
id: editor-core-review-probes-print-the-refusal-they-claim
kind: issue
title: Editor-core review rows print the answer they claim to hold, so any refusal passes, and ten rows assert nothing
status: open
opened: 2026-12-25
priority: P3
cost: E
refs: [mate6r1-shared-has-eleven-tests-and-no-assertions]
---

Found by reading; none of these rows was mutated or run for this
finding. All of them run in the ordinary suite (none is `#[ignore]`d),
and all paths below are in `crates/editor-core/tests/`.

## Rows whose claim is the refusal, and which take any refusal

`review_binders_a.rs` states kinds of refusal and holds only that *an*
error came back, printing which one:

- `every_one_body_seat_refuses_a_family_at_the_door` (`:201`) says that
  each seat handed the row whole "refuses by kind (found `Bodies`), and
  `xs[k]` at the same seat is admitted". Only an accepted whole read is a
  leak. A refused `xs[k]` is printed (`{what}: member REFUSED`) and
  passes, and so is a whole read refused for another reason. A seat whose
  node is mis-authored, refusing both, is green. The kind to hold is the
  one that the neighbouring row in `review_binders_b.rs` matches,
  `EditError::SlotVarKind { found: VarKind::Bodies, .. }`.
- `every_one_body_seat_refuses_a_family_at_load` (`:302`) edits each
  save by finding the member's `at` list. Where it finds none
  (`hits == 0`) it prints and goes on to the next seat, so a change to
  how a read is written on the wire turns the whole row off and leaves it
  green. A refusal at load is printed and never matched, so an edited
  file that is merely malformed passes too.
- `containment_a_set_members_cannot_leave_the_product_on_a_k_reader`
  (`:40`), `containment_set_yields_cannot_leave_the_product_on_a_k_reader`
  (`:108`) and
  `containment_a_redefinition_cannot_make_the_products_body_a_k_reader`
  (`:455`) take any `Err` from the door as containment.

`review_binders_delta.rs` `d_refactors_over_a_binder_leave_loadable_documents`
(`:405`) holds its documents where a refactor answers, and prints a
refused split, inline or flatten. If all three always refused, all that
it would hold is that its source document loads.

`review_s5b_r2_probes.rs`
`r2_a_named_world_copy_selection_outlives_its_measure` (`:107`) returns
green where the delete is refused, before its one assertion.

`m10_5_r1_probes_interval.rs`
`e2e_a_real_tolerance_gets_a_holds_over_zero_leaves` (`:1111`) asserts
only where the fold has no leaf, and its own doc comment says that the
drive now certifies the whole box in one leaf. By that account the arm
that runs only prints.

## Rows that assert nothing

Each ends in `println!` or `eprintln!`, and goes red only on a panic
in its setup:

- `r2_m10_2_probes.rs`: `r2_a_sub_epsilon_tilt_at_ten_millimetres`
  (`:729`), `r2_an_assertion_over_a_non_finite_measure` (`:1389`)
- `review_binders_b.rs`: `rb_a_non_yield_k_reader_read_outside_report`
  (`:408`), `rb_yielding_a_constant_report` (`:450`),
  `rb_heat_sink_shape_dump` (`:469`)
- `review_binders_delta.rs`:
  `d_an_instance_of_a_part_whose_product_is_a_family` (`:364`),
  `d_a_split_leaving_the_binder_behind` (`:507`)
- `review_s5b_r2_probes.rs`: `r2_observe_flush_press_fit` (`:515`)
- `r1_dual_probes.rs`: `r1_is_dl3s_measured_problem_reproducible`
  (`:748`), which evaluates the whole corpus at two scalars to print a
  table
- `review_9816.rs`: `instances` (`:731`)

The five rows left in `mate6r2_probes.rs` are the same class and are held
by `mate6r1-shared-has-eleven-tests-and-no-assertions`.

## Owed

Run the suites once with `--no-capture`, then for each row either assert
the printed answer or delete the row, naming the row that owns its claim.
For the refusal rows, match the error's variant; for the load row, assert
`hits > 0` at every seat.
