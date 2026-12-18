---
id: check-9-reads-a-lone-vertex-ring-against-no-other-ring
kind: issue
title: check 9 reads a lone-vertex ring against no other ring of its face: ring_pairs drops a ring with no edge
status: closed
opened: 2026-12-17
closed: 2026-12-17
priority: P1
cost: E
parent: check-9-does-not-check-a-ring-nested-inside-another-ring
pr: 9509
branch: restfront/check-9-ring-inside-ring
---


## Finding

Filed and closed by PR 9509's fix pass, from its review.

Check 9's ring-vs-ring arms run over `ring_pairs`
(`crates/topo/src/validate.rs`), the broad phase over a face's rings.
It built each ring's box from its edges (`loop_cycle_of`, then
`crate::boxes::edge_box`), so a ring that is one lone vertex (`kemr`'s
mint, `LoopBoundary::Empty`) had no box and was in no pair. Neither
half read it against another ring: a lone vertex inside another ring,
on its edge or on another lone vertex's point passed tier 3. Against
the OUTER loop the same ring was already read
(`ring_outer_contact_about_as` reads its one vertex in arms 1 and 2,
`ring_side` places it).

P1 as its parent: the same unread nesting, one ring shape over.

## Resolution

- `ring_pairs` boxes a lone-vertex ring at its point, padded.
- Check 9's pair loop reads a lone vertex as the `ring` side, against
  the other's edges (`ring_outer_contact_about_as`), or, when both are
  lone, by position (`lone_rings_contact`, arm 1 alone).
- `ring_pair_nesting` skips the reading against a lone vertex, which
  bounds no region.

Held by `validate::tests::check_9_reads_a_lone_vertex_ring_against_the_other_rings`:
a lone vertex inside a triangle ring, on its edge, beside it inside its
box, on another lone vertex and apart from one, in both planting
orders.
