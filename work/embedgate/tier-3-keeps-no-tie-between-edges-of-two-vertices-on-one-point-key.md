---
id: tier-3-keeps-no-tie-between-edges-of-two-vertices-on-one-point-key
kind: issue
title: Tier 3 ties the edges of one vertex only, so two vertices on one shared point key keep no tie between their edges, and an order-two reading held to that fact refuses a valid body
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [fourteen-bodies-refused-where-two-faces-meet-at-one-vertex]
---

## Finding

Cause 2 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex`, measured at `85793e605a`, `f64`, default ε. The body is
valid.

**Test:** `crates/sweep/tests/a_split_through_a_wrap_edges_vertex.rs`,
`a_boolean_tangent_to_a_two_arc_holes_rim_builds_sound`, its `A ∪ B`.

The union's touch is two vertices on one point key. `tied_vertex` ties edges
of one vertex, so the facts hold no tie between an edge of one and an edge of
the other, though they leave along one ray and part at 0.42 per metre. Six
pairs of faces meet there. The order-two branch asks a tie of each tangency
and refuses all six.

Measured with every fact assumed: five certify. The sixth is two faces of one
plane (`two-faces-of-one-plane-touching-at-a-point-along-a-tangent-are-parted-by-no-separator`).

**Next to** `a-solid-whose-only-ties-are-shared-point-keys-gets-no-sides-reading-at-the-gate`,
which is about reading sides at the same ties.

## Next

Tier 3, or tier 3′ at the gate, decides the tie between two edges of a point
key's class as it does between two of one vertex, and the question reads it by
the class name. Must refuse: two such edges that part within the band.
