---
id: a-zero-numerator-keeps-its-denominator-and-freezes-its-square
kind: issue
title: A form whose numerator is the zero polynomial keeps its denominator, so a power or product of it freezes on that denominator's size
status: closed
opened: 2026-12-10
priority: P3
cost: E
branch: sym/lowterms
refs: [the-mitres-feet-distance-freezes-at-sym]
closed: 2026-12-11
---


Found by `the-mitres-feet-distance-freezes-at-sym` (2026-12-10, probe
run 48516734553, with `EARLY_AB_TERMS` lifted on a probe commit). A
box mitre's chord component `foot − end` reaches the form `0 / D`,
`D` of 503 964 terms at degree 21. `Form::add` (`form.rs`) cross-
multiplies two distinct denominators, and nothing folds a zero
numerator's denominator to one. The norm then squares the component
(`powi_form`, `form.rs`), which multiplies `D` by itself past the
16M-term budget, and the node freezes. The chord is the zero form,
yet the margin `max(sqrt(c₁² + c₂²), …)` reads as four frozen atoms.

`0 / D = 0 / 1` holds wherever `D ≠ 0`, which clause 1 already
guarantees: it is the same side condition as rule E's and the
quotient's (`quotient.rs`, "Why the side conditions are free"). On
the mitre it buys nothing at the door's budget, where the component
never reaches `0 / D` (the per-node A/B wall,
`the-mitres-feet-distance-freezes-at-sym`). It is the class that
needs settling: any zero form over a large denominator, freezing at
its next product. Whether the fold belongs in `Form::held` (the plain
form's representation) or in the early walk is the same kind of
choice as the constant-denominator fold.

## 2026-12-10 — subsumed by lowest terms (`sym/lowterms`)

Every form is now a quotient in lowest terms (`crates/geom-core/src/sym/form.rs`,
`settle`): a zero numerator settles to the form zero with no keys, so `0/D`
is `0` at the operation that forms it and its square or product carries no
denominator. The zero-normalisation arm in `sym.rs`'s `combine` is retired
with it. Close when `sym/lowterms` merges.

## Closed

Closed 2026-12-11 by PR 8960 (`sym/lowterms`), merged.
