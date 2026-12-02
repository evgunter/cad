---
id: the-graphs-own-edge-advance-is-held-against-the-band-as-a-length
kind: issue
title: graph_of holds its shared edge's advance along t against the band as a length over the piece, so the graph separator is undecided in any cell whose piece along the edge is shorter than the band
status: closed
opened: 2026-12-02
priority: P2
cost: E
closed: 2026-12-02
pr: 8036
branch: embedcorner/tangent-pair
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/tangent-pair` (2026-12-02), as
the sibling hit of its fix to `graph_run`. `graph_of`
(`crates/topo/src/injective.rs`) decides that the shared edge is a
graph over `t` by `t·c′ · (piece width)` at `SELF_INTERSECTION_GRAPH`
against the band, a length in metres. The run's other edge was read
the same way until `embedcorner/tangent-pair` read it for its sign
alone (`departing`'s argument: a premise of `γ`'s construction from the
stored carrier, which every member builds from its own; the band is
held on how the pair parts, `parts`). The own edge's piece is the
images' reach along the edge, so in a cell shorter along the edge than
the band (at ε = 1e-6 a cell of a micron; deep cells of a long edge)
the graph separator is undecided however steep the edge's advance.

No witness of that unit reaches it: every traced refusal there had a
piece of the cell's scale. Measure before reading it as a cause: a
cell pair across a curved shared edge refused at depth with the graph
the only separator that could part it.

## What a fix needs

Read the own edge's advance for its sign, as the run's is, or argue
why the shared edge's monotonicity needs the band where the run's does
not.

## Closed (EMBEDCORNER, lane embedcorner/tangent-pair, 2026-12-02, review's fix pass)

The same argument covers it, so it is read the same way: the own
edge's slope `m·c′ / advance` is hulled into `Psi::Graph`'s `slope`,
which sets the separator's gradient, divides `sign_on`'s rate and
weights `parts`' banded sum. `graph_advances` is now the one home of
both readings, for the edge's sign alone at `SELF_INTERSECTION_GRAPH`.
Pinned by `the_graphs_own_edge_is_read_by_its_sign_over_a_piece_shorter_than_the_band`
(red under the length mutant).
