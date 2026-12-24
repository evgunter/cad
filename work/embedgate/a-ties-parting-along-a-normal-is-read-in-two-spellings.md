---
id: a-ties-parting-along-a-normal-is-read-in-two-spellings
kind: issue
title: A tie's parting along a separator's normal is read in two spellings, and one of the two asks only the first tie
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by PR 10038's review, where main and the gate met.

**One quantity, two spellings.** How far a kept tie parts its two edges along
a normal at the vertex, as a sagitta at the tie's arm:

- `tied_vertex::parting_along`, main's, asked by `injective::arc_pencil`;
- `injective::held_to_facts`, the gate's, which takes the separator's rate over
  its gradient and turns it by the tie's order itself.

The reviewer compared them 80,000 times at each ε, and they never decided
opposite sides. So this is a second copy to keep true, and not a wrong answer.

**They ask different ties.** `arc_pencil` takes the first tie between its two
edges, and `held_to_facts` asks all of an end's. `arc_pencil`'s two edges are
not closed (`one_arc_node`), so each leaves the vertex once and there is one
tie to find. That premise is in a comment and in no check.

## Done when

One function reads the parting, both callers ask it, and `arc_pencil` either
asks every tie or refuses where there are two.
