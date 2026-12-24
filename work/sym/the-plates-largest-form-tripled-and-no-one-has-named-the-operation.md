---
id: the-plates-largest-form-tripled-and-no-one-has-named-the-operation
kind: issue
title: The plate's largest symbolic form tripled, 38 terms to 111, with arcs' radii stored as decided, and the operation that builds it is not identified
status: open
opened: 2026-11-28
priority: P4
cost: M
---


Found by BOXFINISH's signed-radius unit (PR 7686) and asked of it by
its review. `editor-core`
`m10_sym_profile_interval::the_plates_largest_form_is_under_the_growth_guard`
guards the two-hole plate's largest form (numerator plus denominator
terms, over every op of its nominal replay) at twice the largest
measured. On main the largest is 38 and the guard 76; on the unit's
head it is 111 under every dial set, and the guard is 222.

The unit's first account, "a rim gap's squared offset", was a guess:
nothing derives 111, and the gap's numerator is now a product of two
two-term sums (`geom_core::radius_gap`) with the largest form
unchanged at 111, so that reading is not what builds it. The ledger
the row prints is per walk (calls, forms, frozen), not per op.

**Not measured:** which op's `max_terms_out` is 111, on which margin,
and whether it is the recorded radial's frame (`u` the radial placed,
node for node), the registered radial facts, or the gap.

**The tests that say it is closed.**
- The op is named at the pin with the form's derivation, or the form
  is back at 38 and the guard at 76.

**2026-12-24 (tracker clean-up):** P4: the form has 111 terms under a guard of 222, and no cost has been shown to follow from it.
