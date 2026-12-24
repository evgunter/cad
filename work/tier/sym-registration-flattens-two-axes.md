---
id: sym-registration-flattens-two-axes
kind: issue
title: SymRegistration flattens witness and registry into six arms: the call, and what it costs
status: closed
opened: 2026-09-06
closed: 2026-12-24
priority: P1
cost: D
---

**Raised in review of M10-9** (the registered-identity door) and
DECIDED by the implementer in the fix pass; filed so the decision and
its cost are on the record rather than only in a doc comment.

`geom_core::real::SymRegistration` has six arms — `Recorded`,
`Already`, `Contradicted`, `Cyclic`, `Witnessed`, `Unwitnessed` — over
two independent axes:

- the **WITNESS**: did the value channel find the two values one real
  (witnessed / contradicted / unable to say);
- the **REGISTRY**: recorded / already there / refused as cyclic / not
  consulted.

## The call: keep the six flat arms

Two reasons, and one cost.

1. **The impossible states are unspellable.** A `{witness, registry}`
   struct makes `{Contradicted, Recorded}` a value the type permits and
   the door must never produce. The flat enum's arms are exactly the
   reachable combinations.
2. **A registrant reads one answer.** `register_equal` returns to a
   constructor that must decide, now, whether it built what it claims.
   One `match` over one value is the shape that decision has; two field
   reads is not.

**The cost, stated.** "Was this refused?" is a two-arm match
(`Contradicted | Cyclic`) rather than a field read, and every caller
pays it by hand: both shipped registrants, both planted-lie pins, and
the door's own tests each spell the same alternation. A helper on the
type would remove the duplication without reopening the shape, and is
the obvious next edit if a third registrant lands.

Recorded in the type's own doc comment
(`crates/geom-core/src/real.rs`), so a reader meets the argument where
the type is.

## Re-homed at M10's exit sweep (2026-09-13)

Here because it records the door's shape and its cost; the type is
`geom_core::real::SymRegistration`, reached in PROPS' `real.rs` by announced seam.

From `work/m10/` at M10's close (`docs/DOC-LEDGER.md` sweep 13; the walk and the directory are recoverable at the SHA it names). The id is unchanged.

## Closed (2026-12-24, tracker clean-up): not wanted

The row records a decision and owes no work. The decision and its cost are in `SymRegistration`'s own doc comment (`crates/geom-core/src/real.rs`, now seven arms with `Disputed`), and the helper the row wanted for callers that only ask "was this refused" exists: `SymRegistration::handle`, the one arm table every registrant calls.
