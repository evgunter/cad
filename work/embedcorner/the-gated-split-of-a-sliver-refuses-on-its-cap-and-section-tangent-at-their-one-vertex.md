---
id: the-gated-split-of-a-sliver-refuses-on-its-cap-and-section-tangent-at-their-one-vertex
kind: issue
title: With the at-rest gate in the split, the seamless drum's tangent split refuses its sliver: the cap and the section, tangent at the one vertex they share alone, are refused Departure
status: closed
opened: 2026-12-19
priority: P2
cost: M
closed: 2026-12-23
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/lens-one-vertex` in its fix pass
(2026-12-19), measuring its body row on the gate.

`topo::test_support::seamless_drum(0.53, 1.1)`, split by the plane through
its one vertex `V` on the top rim that holds the rim's tangent there and
leans 0.2 rad into the drum, gives a sliver of one vertex, two edges and
three faces: the wall's crescent, the cap and the section. The cap's rim
circle and the section's ellipse are both closed at `V` and tangent there,
so the cap and the section share `V` alone and leave it along one ray.

On main the door refuses that pair `Uncertified { Vertex(V), Departure }`,
and `crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`
pins the refusal as its third verdict. With the at-rest gate in the split,
the split checks its result through the same door and refuses at once:

```
the sliver as built, at f64: splits: Finish(ResultNotAtRest { side: Above,
  findings: NotFinished { findings: [EmbeddingUncertified { refusal:
  Uncertified { a: FaceKey(3v1), b: FaceKey(5v1), shared: Vertex(VertexKey(2v1)),
  arm: Departure }, width: Cell }] } })
```

and the same at `Interval`. So the body row turns red where the gate lands:
its first assertion is that the drum splits.

## Evidence

Hosted `probe.yml` run 50509535560 on `embedcorner/lens-one-vertex-fix-measure`
(MEASUREMENT ONLY: the PR's head `40b7b03c4d` with the row's budgets spelled
by struct update, merged with `embedgate/main-into-gate-1217` `a666bdfbe3`),
`package=topo`, the row's filter, slow set: both rows fail at their first
pose with the refusal above.

## What is owed

A reading of two faces that share a vertex alone where each face's edge
there is a closed curve and the two leave the vertex along one ray: here
two plane faces, each read at `V` by its own closed edge's join, tied by
tier 3 at `V`. Then the row's third verdict moves, and the gated split
builds the sliver. Until then the row cannot hold on the gate; it is not
weakened on main.

## Closed (2026-12-23, EMBEDGATE)

The two caps are read tangent at `V`, each face off the other's plane at order two along its closed edge and order one across it, held to tier 3's tie (`tangent_at`, `curve_bends_to`, `held_to_facts` in `crates/topo/src/injective.rs`; `[ev]` PR 9753). The gated split builds the sliver, and the row's third verdict is `Embedded` in every pose at both scalars.
