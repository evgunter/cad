---
id: a-cut-rims-minted-key-is-compared-with-a-ties-body-edges
kind: issue
title: A cut rim takes a minted edge key and a kept tie names the body's edges, so a tie at a cut rim may be missed
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by PR 10038's review, by reading. **Unproven: no body or fixture shows
it.**

A rim that a tie cuts is read as pieces, and each piece takes a minted key
(`piece_key`, `crates/topo/src/clearance.rs`). `Tie.edges`
(`crates/topo/src/injective.rs`) keeps the body's own edges, as tier 3 kept
them. `injective::ties_between` finds the ties of a pair by comparing the two:
an edge that the face's boundary holds under its minted key is not the tie's.

So at the vertex of a cut rim where tier 3 also kept a tie, the tie may not be
found. **It can only refuse:** a missed tie parts nothing and certifies
nothing.

`Facts::owns` holds the face's own edges behind each name, so the comparison
could go through it. Not tried.

## Done when

A row holds a tie at the end of a cut rim and finds it, or shows that no such
pair reaches `ties_between`.
