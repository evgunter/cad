---
id: rule-g-s-exact-quotient-is-a-no-op-in-lowest-terms
kind: issue
title: Rule G's exact quotient (root_quotient) is a no-op once every form is in lowest terms, and its dial is still read
status: open
opened: 2026-12-10
priority: P3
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

