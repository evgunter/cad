---
id: a-root-square-substitution-forms-the-product-the-work-bound-refuses
kind: issue
title: A root square's substitution forms the whole product the work bound refuses, then holds
status: closed
branch: sym/rootsub
opened: 2026-12-11
priority: P2
cost: E
closed: 2026-12-11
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

## Implemented

Branch `sym/rootsub`.

- **The refusal.** `form::reduce_roots` now refuses a pass before it
  builds it. Once each power's factor `X.num^k · X.den^(h−k)` is formed,
  it sums the term pairs, each numerator term against its factor's
  terms (`Σ |factor|`). If that sum passes `SymBudget::max_work`, it
  notes `refused(Refusal::Budget)` and answers `None`, so
  `reduce_and_settle` holds the power and notes `fell_short`, as before.
- **The size read is gone.** The old check read the map's size inside
  the loop. The pair count bounds that size, so the check could no
  longer fire, and it is removed.
- **The docs.** `SymBudget::max_work`, the form module's "Two bounds"
  paragraph and `reduce_roots`' own doc now say the bound limits the
  term pairs a product or a root substitution would form.
- **The guard row.**
  `sym::form::lowest_terms::a_root_substitution_past_the_work_bound_is_refused_before_it_is_built`:
  `s²·Σ_{a+b=64} x^a·y^b` for `s = sqrt(x² + y²)` forms 130 pairs, past
  budget(1)'s 128, though they collapse to 67 monomials. It reds with
  the gate dropped ("130 > 128", shown locally).
- **The slow set.** `a_decision_that_closes_only_with_rule_g_off` is
  0.158 s in a parallel probe pass (run 48837902022), down from 14.06 s,
  and is out of the slow set. `a_decision_that_closes_only_with_rule_a_off`
  is 2.97 s in the same pass (3.05 s with the gate and 3.19 s without it in the review's like-for-like probes, runs 48846750973 and 48846846063), so it stays in. Its cost is not this one:
  filed as `rule-a-offs-decision-costs-five-times-mains-in-lowest-terms`.
- **The suites.** geom-core whole with `sym-profile-testing` and the
  slow set ran in run 48837902022. editor-core whole with the slow set
  ran in run 48837743395. Neither has a red caused by this change. The
  three reds are source rosters that read files this diff does not
  touch, and all three are red at the merge base (run 48847412768):
  - `recourse_roster` (`sym/scalar.rs: sign_within`);
  - `sym_rule_f_rows`' copysign sites (geom-brep and sweep);
  - `fix_loop_polygon_expr` (`persist/check.rs`).
- **The door's census, paired twice** at merge base `06d3bd1b3b`:
  - head 48837686447 and 48840032523;
  - main 48837691965 and 48840039807.

  Every proof kind on all 35 documents is identical to main's in all
  four runs. The door's totals were 73.6 / 61.9 s on head and
  63.4 / 75.0 s on main: the pairs disagree in sign, so the difference
  is runner noise. No pin moved.
- **Swept** for a size read after building where the pairs were known
  before, in `sym/` (`.len() > …max_terms|max_work`). This change
  covers `form.rs`. `turn.rs`'s product is capped by its step count.
  `algebra::poly_subst_square` has the same gap, filed as
  `the-rule-substitution-of-a-square-is-not-refused-on-its-term-pairs`.
  The grep cannot see a bound spelled as a field other than these two.
- **Fix pass**, from the review (`review/rootsub.md` on
  `sym/rootsub-review`):
  - **The boundary is pinned.** The guard row now sits at the bound:
    128 pairs are formed and 129 refused.
  - **The count is pinned.** A new row,
    `a_root_substitutions_pairs_are_counted_per_power`, mixes the
    powers: 20 terms at `s⁴`, 30 at `s²` and 8 plain make 128 pairs and
    are formed; a ninth plain term is refused.
  - **Both mutants red.** `>=` for `>` reds both rows (run 48850859350).
    Counting every term against the largest factor reds the new row
    (run 48850888477).
  - **One index.** The count and the loop now read the factor through
    one closure.
  - **The profile sees the gate.** It notes `FreezeCause::Terms`, as
    `Poly::mul` does. `profile::note` is read only when a node freezes,
    so a held power records nothing.
  - **Docs.** Module docs and `max_work` now say which refusal freezes
    and which holds.
  - **Timings.** `rule_a_off`'s timings are re-sourced.
  - **The suite.** geom-core whole is green but for the two inherited
    rosters (run 48850822801). editor-core whole, slow set included, is
  green but for the inherited `fix_loop_polygon_expr` roster (run
  48850918807), so the profile note moved no pin.

## Closed

Closed 2026-12-11 by PR 8985 (`sym/rootsub`), which merges with this closure.
