---
id: rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms
kind: issue
title: Rule G's exact quotient and its dial, and seven products by a constant denominator that is one, may be dead in the symbolic tier but are not proved so
status: open
opened: 2026-12-10
priority: P4
cost: E
refs: [the-mitres-feet-distance-freezes-at-sym]
---

Found by `sym/lowterms` (lowest terms, `the-mitres-feet-distance-freezes-at-sym`).

`SymRules::root_quotient` (DECIDE-4, `crates/geom-core/src/sym/root.rs:98-115`)
mints a root over `N/D` as `sqrt(Q)` where `D` divides `N` exactly. Every
form is now a quotient in lowest terms before a root is minted over it, so
`D` divides `N` only where `D` is one and the step never fires. Measured:
every fold `crates/geom-core/tests/decide_4_root_quotient_rows.rs` pins now
proves with the dial off too (`assert_folds` asserts both), and the split
spelling it traded away is traded by the normal form itself
(`the_split_spelling_is_what_the_quotient_trades`, both refused).

The dial is still a field of `SymRules` (`crates/geom-core/src/sym.rs`,
`pub root_quotient`), read in `root.rs` and set in every tier
constructor. Retiring it is a public-API change to `SymRules` the lowest
terms unit did not make (its brief named rule E's dial only).

Done when the dial and its step are removed, or kept with a measured
reason recorded here.

## Merged from `readers-of-a-constant-denominator-other-than-one-are-dead-under-the-fold`

Since PR 8169 a form's denominator is one or holds an indeterminate (asserted in `Form::held`), so nine arms that handle another constant denominator never run: in `sym.rs` (`constant_value` and two in `combine`), `sym/turn.rs`, `sym/trig.rs`, `sym/manifest.rs` (`magnitude`'s first branch) and `sym/root.rs`. Delete them and let the invariant carry it, with its `debug_assert` as the guard.

## Merged from `rule-gs-magnitude-door-never-asks-rule-c`

`root.rs`'s `magnitude_of_root` asks `manifest::magnitude` and falls to `magnitude_atom_in` on `None`. `magnitude` answers `None` only from its constant branch's `d.recip()?`, which the argument's constant denominator cannot reach, so the fallback never runs (a planted `panic!` never fired, DECIDE-7's review). Rule C, which the original row asked about, is retired. Delete the fallback.

**2026-12-24 (tracker clean-up):** Dead code and no wrong answer, so P4 by the README's bands.

## What is left, and why it stays (2026-12-26)

Deleted: the zero tests on a constant denominator in `sym/trig.rs` (two), the constant arm of `root.rs`'s `denominator_sign_in`, the reciprocal in `manifest::magnitude`, and `magnitude_of_root`'s fallback (`magnitude` now always answers). `Form::held` asserts the invariant again: the `debug_assert` that the merged row above relies on had gone with the lowest-terms change.

- **Seven sites still multiply by the reciprocal of a constant denominator**: `constant_value`, `trig_at_rational_pi` and the `sqrt`/`abs` constant fold in `sym.rs`, `read_argument` and `fold_at_half_pi` in `sym/trig.rs`, and `mint` and `as_poly` in `sym/turn.rs`. The factor is one, but the product is not a no-op: `Rat::mul` puts the coefficient through `Rat::from_parts`, which refuses one wider than the ring's current bound, and it counts in the profile's `rat_ops`. A retry runs at a wider bound over the same atom table. Deleting them needs an argument that no reader is handed a coefficient built at a wider bound than its own.
- **The dial and the exact quotient are not shown dead.** The body above says that a root's argument is always in lowest terms. `a-form-is-not-in-lowest-terms-past-a-declined-gcd` says otherwise: where the settle's division or gcd runs out of work the form keeps the factor, and there `D` can still divide `N`. The settle's division has the larger cap (`SymBudget::max_work` against `max_terms`), but it divides by one key at a time, and `N` over one key can be a longer quotient than `N` over all of `D`, so the caps alone do not show that the step never answers where the settle declined. No case has been built. Retiring the dial is also a public change to `SymRules`.
