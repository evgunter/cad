---
id: an-assembly-leaves-flat-touches-unread-that-a-blend-of-it-records
kind: issue
title: An assembly leaves flat touches unread that a blend over the same pieces records
status: open
opened: 2026-12-29
priority: P2
---

Found on PR 11327 (2026-12-29), in two of some 480 random
scenes of flat pieces beside an L with one filled edge.

`blend(p ⊔ q)` records touches between flat cells that `blend(p) ⊔ q` says it did
not read. The blend carries a record that the `⊔` made before the fill was there.
Assembled after it, the same two solids are read afresh, and a pair among them
does not decide, so none of their touches is recorded. The blend's answer is the
better one. The two differ all the same, and DESIGN `[operations.operators]`
says that they are one.

The two scenes, each piece, then the size and the edges chamfered. `prism 3` is
the ring of three corners and two heights, `slab` the ranges in x, y and z, and
`ell` the L of `crates/editor-core/tests/a_blend_over_an_assembly_is_each_pieces_blend.rs`:

    one1-1-slope | c | ell ; prism 3 1.05 1.15 1.15 1.05 1 1.95 0.4 0.6 | 0.2 edge 1 1 0 1 1 1
    multi1-34-tri | c | prism 3 1 1.3 1.45 1 1 1.95 0.6 0.7 ; slab .4 .6 .4 .6 -.5 0 ; ell | 0.3 edge 1 1 0 1 1 1 , edge 2 1 0 2 1 1

In each a ridge or a corner of the second piece rests on one of the L's walls
past the fill, and the assembly says 5 pairs unread.

**Done when** the assembly records there what the blend carries.
