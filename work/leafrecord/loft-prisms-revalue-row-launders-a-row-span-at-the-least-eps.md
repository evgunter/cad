---
id: loft-prisms-revalue-row-launders-a-row-span-at-the-least-eps
kind: issue
title: revalue_loft_prism launders geom_brep::ContactRead::RowSpan at the least eps, since its re-pin in PR 11208
status: open
opened: 2026-12-28
priority: P1
cost: E
---


`editor-core::all` `revalue_corpus::revalue_loft_prism`
(`crates/editor-core/tests/revalue_corpus.rs`) passes at ε 1e-9 and 1e-6 on
main `070f3ba4009` (2026-12-28, a local box) and fails at the least ε,
1.37e-12, on a laundering:

```
loft_prism: the predicates whose margin re-values away from the p1 build (laundered: a computed value re-entered as a constant) — Found { compared: 1537, moved: 603, drifted: 0, opaque: 216, escalated: 0, laundered: {"geom_brep::ContactRead::RowSpan"}, … mode: Some(Apart), … }
```

What is left unread there is as pinned (`EdgesMeet` 32 unread, `Crossing` 8
opaque). One margin of `geom_brep::ContactRead::RowSpan` re-values away from
the moved build's bits: a computed value re-enters as a constant at that ε.

**Red at BOXFINISH PR 11208's merge** (`d51f3a2c14a`), which pinned this row
again under `Move::Apart` with its `EdgesMeet` steps. The row was red on main
before that for another reason (six `CensusRead::EdgesParallel` flips), so no
earlier merge holds it green to compare with. Found by GREEN (lane C, round 13)
while reading the editor-core rows at the three ε; the nightly of 2026-12-27
built no shards, so no nightly has read it.

The row is pinned red at the least ε on this stop. At the other two it holds.

**The row is another prism's since PR 11433.** Two walls of `loft_prism` are
planes there, and the apart move bends them, so it is compared in step, which
launders nothing at any ε. The laundering shows on a prism whose walls all
bend, `revalue_corpus::revalue_a_prism_of_curved_walls`, which is pinned red
at the least ε on the same stop: 603 margins move there under the apart move,
and one of `RowSpan` re-values away.

## Done when

The `RowSpan` margin re-values to the moved build's bits at the least ε, or
the row owes it by name with the sentence that says why, and the wrapper comes
off.

`CAD_TOLERANCE_EPS=1.37e-12 RUST_MIN_STACK=8388608 cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'test(=revalue_corpus::revalue_a_prism_of_curved_walls)'`
