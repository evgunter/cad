---
id: free-identity-is-two-expressions-in-one-scalar
kind: issue
title: free_identity pairs one expression's numeric reading with a symbolic question about another in one Sym scalar
status: closed
opened: 2026-12-10
closed: 2026-12-24
priority: P3
cost: M
---


`Decide::free_identity` (`crates/geom-core/src/sym.rs`) returns a `Sym` whose number is the caller's margin and whose node is an identity built over a free variable; the identity's own number is discarded. It is the one place a single scalar carries a numeric reading of one expression beside a symbolic question about another. EX2 (PR 8855) names it as an exception to "a `Sym`'s number is its node evaluated". The second designer of fork 8855 called it "honest only as a pair that is not a scalar".

Open: whether it should be a pair type, a reading node, or stay as it is. Its callers are unread. Every free variable also mints one shared node, `nullary(at.value, SymOp::Free, 0)` with payload 0, at whatever number its caller passes.

## Closed (2026-12-24, tracker clean-up): merged into `register-equal-and-free-identity-are-answered-by-every-scalar`

One change would do both; what this row asks for is carried under its own heading in `register-equal-and-free-identity-are-answered-by-every-scalar`.
