---
id: a-refusal-citing-a-minted-vertex-names-nothing-its-input-holds
kind: issue
title: A refusal citing a vertex the sweep minted names nothing its input holds, and carries no point to say where
status: open
opened: 2026-11-30
priority: P2
cost: M
---


Found by `vgeom/boolean-site`, which added `BooleanError::site()`
(`crates/topo/src/boolean/site.rs`). A site's key indexes its
operand's working copy, which shares the input's key for every entity
the run did not mint. Several refusals cite a vertex that, by their
own docs, the sweep may have minted on an edge: `PairingMismatch`,
`CrossingsAlongAContactLine`, `LineMaterialUnread`,
`SharedVertexCrossings`, `VertexReadTwice`, `PartnerAlongFace`,
`SlitLineCrossed` (and `NonManifoldResult`'s vertices at a point).
`a_vertex_read_by_two_sector_passes.rs`'s `refuses` helper pins a
minted one (`x.vertices().all(|(k, _)| k != vertex)`).

Once the boolean returns, the working copy is gone, so such a key
names nothing a reader can resolve: the evaluator
(`vgeom/a-node-failure-carries-its-site-as-stable-names`) can only say
it could not name it, and the viewer lights nothing.

`SiteEntry::point` is the slot for this: a point on the cited entity
in the operands' computing frame. The raise sites hold the vertex's
point (the working copy is in hand); carry it in the payload where the
key was minted, or cite the input edge it was minted on (its split
root, as `EdgeCarrierUnsupported` already does for edges) with the
point on it. Entities first: the edge plus a point, not a bare point.
