---
id: a-root-square-substitution-forms-the-product-the-work-bound-refuses
kind: issue
title: A root square's substitution forms the whole product the work bound refuses, then holds
status: open
opened: 2026-12-11
priority: P2
cost: E
---


Found timing PR 8960 (`sym/lowterms`) against the per-test bar.

`Poly::mul` (`crates/geom-core/src/sym/form.rs`) refuses a product
before building it when its term pairs `|a|·|b|` pass
`SymBudget::max_work`. `form::reduce_roots`, which substitutes `s² = X`
(or `|X|² = X²`) into a numerator, builds the same product term by term
into an ordered map and checks only the map's size, the distinct
monomials, against `max_work`. A substitution whose pairs pass the work
bound but collapse to fewer monomials is formed in full. When its result
is past the reach, `form::reduce_and_settle` throws it away and holds the
power. The budget then pays for the whole product and gets nothing back.

The witness is `sym::tests::a_decision_that_closes_only_with_rule_g_off`
(`closes_only_with_rule_g_off`, `X = mixed(6)`, 64 terms). The product
`X²·X²` is 729 × 729 = 531 441 pairs, which `Poly::mul` refuses at
the test budget's 524 288. The substitution of `|X|²` into the
729-term `X²·|X|²` forms the same 531 441 pairs into `X⁴`'s 15 625
monomials, which is past the 4 096-term reach and is held. The test does
this on every attempt it makes. It takes 14.06 s alone on the gate's
build (run 48742954090), against 0.09 s at its merge base
(probe run 48750276711).

A probe confirmed the cause (run 48752526573, branch
`sym/lowterms-speed`, since deleted). It refused in `reduce_roots`
before the loop, once `Σ |factor| over the numerator's terms` passes
`max_work`. With that change the test ran in 0.18 s, and every
`sym::tests` row passed unchanged, including this test's columns.
The probe ran nothing outside geom-core's `sym::tests`, so what the
change moves elsewhere is unmeasured. The bound's documentation
(`SymBudget::max_work`, the form module's "Two bounds" paragraph) says the work bound limits "a root
substitution's running sum", so the fix changes what it bounds.

For now PR 8960 puts the test in the slow set.

Done when a root substitution is refused on the pairs it would form,
the same way a product is, with the documentation saying so, and
`a_decision_that_closes_only_with_rule_g_off` is back under the
per-test bar and out of the slow set.
