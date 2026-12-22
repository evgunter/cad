---
id: the-registered-door-reads-a-fact-only-at-the-node-it-was-stated-on
kind: issue
title: The registered-identity door reads a fact only at the node it was stated on, not at another node of the same form
status: open
opened: 2026-12-06
priority: P2
cost: M
refs: [registrations-sealed-inside-frozen-compounds]
---

## What is shown

The registered-identity door aliases DAG nodes, not forms
(`crates/geom-core/src/sym.rs`, the registry's lookup by node id).
After `f(Sym::one()).register_equal(w, …)` with `f(s) = sin(s·u)`,
under `SymRules::shipped()`:

- `f(Sym::one()) − w` is proved (`symbolic: 1`);
- `f(integer(8) / integer(8)) − w` is not (`numeric: 1`),

although the two arguments are one form under the constant-denominator
fold (`crates/geom-core/src/sym/form.rs`, `Form::quotient`). The row that
shows it was a review's local scratch row (PR 8169's fold pass,
2026-12-06), not kept.

## Where it cost theorems

On PR 8169, `geom_brep::SubRange::station` at `i == n` spelled the range's
end `integer(n) / integer(n)`, and four of `r2_link`'s scaffold-arm
`carrier_matches_mapped_source` decisions (`crates/geom-brep/src/certify.rs`,
the `Resolved::Scaffold` arm) went from symbolic to numeric (symbolic
857 → 853 in `sym11_the_exact_channel_never_contradicts_past_the_ceiling`'s
replay). `Arc2::register_endpoints` registers the far endpoint on the node
`Arc2::landing` builds, `point_from(a, T::one())` (`crates/geom-core/src/arc.rs`).
That those four decisions go through this door is BY INSPECTION: the
instrument was not replayed with the registered door shut. The PR fixed
the spelling (a range's end station is `at(T::one())`), which brought the
four back; the door's reach is what is left.

## The question

Whether the door should key a fact by the argument's form (as atoms are
keyed), so that a registration reaches every spelling of the node it was
stated on, and what that costs the registry's lookup.
