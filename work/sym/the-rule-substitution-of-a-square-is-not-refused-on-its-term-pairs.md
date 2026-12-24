---
id: the-rule-substitution-of-a-square-is-not-refused-on-its-term-pairs
kind: issue
title: algebra's square substitution is bounded on its running sum's size, not on the term pairs it forms
status: open
opened: 2026-12-11
priority: P3
cost: E
---

Found sweeping for `a-root-square-substitution-forms-the-product-the-work-bound-refuses`
(branch `sym/rootsub`). That item's fix refuses a pass of
`form::reduce_roots` (`crates/geom-core/src/sym/form.rs`) before it is
built, once its term pairs pass `SymBudget::max_work`.

`algebra::poly_subst_square` (`crates/geom-core/src/sym/algebra.rs`)
substitutes `id² = N/D` term by term in the same way, and its bounds
have the same gap:

- Each term's product `term · N^k·D^(h−k)` is gated by `Poly::mul`'s
  pair gate.
- The running sum is checked against `max_terms` after each term ("the
  running sum").

A substitution whose terms collapse onto few monomials passes both
checks, so it can spend `Σ |factor|` pairs over the whole polynomial,
with no bound from `max_work`. It also re-forms each term's factor
`N^k · D^(h−k)` for every term, and re-merges the growing sum once per
term (`acc.add`). That is the quadratic `reduce_roots` replaced with one
ordered map.

Its refusal there is a bare `return None` with no `refused(Budget)`
note, so a decision it leaves unproven may not read `Budget`.

No test is measured slow on it, so this is a sibling found by reading
the code, not a measured cost.

Done when the substitution is refused before it is built on the term
pairs it would form, as `reduce_roots`'s is, or a reason is recorded
why it need not be.

## Merged from `the-substituted-numerator-is-built-before-the-quotients-pre-bound-refuses-it`

The same function, `algebra`'s `poly_subst_square`: its running sum is refused past `max_terms` now, but the pre-bound on the quotient is still asked only after the numerator is built. DECIDE-7 measured 33.7 s of a pad leaf inside it, before lowest terms; take the share again first. One bound asked before the build, on the term pairs, answers both rows.
