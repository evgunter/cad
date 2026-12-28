---
id: a-cut-rims-minted-key-is-compared-with-a-ties-body-edges
kind: issue
title: A cut rim takes a minted edge key and a kept tie names the body's edges, so a tie at a cut rim may be missed
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-28
cost: M
---

Found by PR 10038's review, by reading. A body shows it (below).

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

## The body, and the cure (2026-12-28)

PR 10699's review found the body: a unit drum, a small drum touching it at the unit rim's own vertex, the two recorded a pair, and a second one whose vertex rests elsewhere on the rim. With the rim whole, the first drum's floor and the unit wall are embedded by the pair's tie. With the rim cut by the second drum they refused.

`clearance::boundary_of` now hands the question the name of each edge's end at a vertex of the face, where the question reads that edge under another key (`injective::EndNames`): its end piece where a tie cuts it, its class where a record ties it whole. `Facts::of` takes each tie, and each side kept along a face, by those names. The row is `tied_vertex::across_rows::a_tie_at_a_cut_rims_own_vertex_is_found`.
