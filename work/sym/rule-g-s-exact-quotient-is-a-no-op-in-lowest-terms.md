---
id: rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms
kind: issue
title: Dead arms that lowest terms and the constant fold left in the symbolic tier: rule G's exact quotient and its dial, nine readers of a constant denominator, and the magnitude door's fallback
status: dispatched
opened: 2026-12-10
priority: P4
cost: E
refs: [the-mitres-feet-distance-freezes-at-sym]
branch: embedsmooth/quick-symdead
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
