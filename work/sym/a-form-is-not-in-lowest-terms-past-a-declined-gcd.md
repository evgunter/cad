---
id: a-form-is-not-in-lowest-terms-past-a-declined-gcd
kind: issue
title: A form is not in lowest terms where the gcd declines, on its work bound or on no lifting prime
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Found by the `sym/lowterms` reviews (r1's spec deviations, r2's Q5) of
`the-mitres-feet-distance-freezes-at-sym`.

ERROR-DESIGN E12 says the form is in lowest terms. The settle
(`crates/geom-core/src/sym/form.rs`, `settle_parts`) keeps a key whose
gcd with the numerator declines, so the form then holds a factor above
and below the line. Two declines reach it:

- **the work bound**: `gcd::gcd` spends `gcd::Work`, bounded by
  `SymBudget::max_work`, and declines past it; so does an exact
  division at its step cap (`Poly::div_exact_any`) and a square-free
  split (`mint`). These are reported now: each notes
  `form::fell_short`, the walk marks the node (`Session::budget_short`),
  and a decision it leaves unproven reads `Budget`
  (`froze_on_its_budget`; pinned by
  `sym_deferred_rows::a_cancellation_out_of_work_is_over_the_budget`).
- **no lifting prime**: `gcd::gcd` tries twelve primes; where none
  yields a candidate that divides both inputs over Q it declines, and
  nothing reports it. No measured document has been seen to reach this
  (r2's 400-case planted-factor fuzz declined 0 times).

The form stays exact either way (the docs on `Form`: "a cancellation
missed, a larger form, never a wrong one"), but two spellings of one
rational function can then be two forms, and key two atoms.

Done when a declined gcd cannot leave a form outside lowest terms
(a fallback that always answers, or a bound that makes the second
decline impossible), or this row records why it is accepted.
