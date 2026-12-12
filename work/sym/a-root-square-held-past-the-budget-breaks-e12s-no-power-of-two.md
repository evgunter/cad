---
id: a-root-square-held-past-the-budget-breaks-e12s-no-power-of-two
kind: issue
title: A root square whose reduction is past the budget is held, so a form carries sqrt or abs to a power of two
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Found by the `sym/lowterms` reviews (r1 m3/m4 and its spec deviations)
of `the-mitres-feet-distance-freezes-at-sym`.

E12's identity test (`Roots`' docs in `crates/geom-core/src/sym/form.rs`)
says no form carries a `sqrt` or `abs` atom to a power of two or more
in the walk that knows the roots. `form::reduce_and_settle` HOLDS the
power instead where the reduced form is past the budget or the
reduction is refused on it: the node keeps `s²` rather than freezing,
as the retry ladder's kept atom would keep it, because freezing lost
`the_kept_atom_shapes_close_without_the_ladder…` when it was tried.

`Form::add` reducing its numerator closed the case the reviews found
(`1/s + s`; `form::lowest_terms::a_sum_over_a_root_key_reduces_its_square`),
so a held power is now only ever a budget's: each hold notes
`form::fell_short` and a decision it leaves unproven reads `Budget`
(`form::lowest_terms::a_held_root_square_is_noted_as_the_budgets`).
What is left open is the invariant itself: a held form is a second
spelling of a value its reduced form spells, so two such forms need
not be one.

Done when a form past the budget with a root square either freezes
without losing what the held power meets, or E12's sentence is
narrowed to the budget, with Ev.
