---
id: the-gate-reads-a-confirmed-contact-record-as-a-tie
kind: unit
title: The gate reads each confirmed contact record inside a solid as a tie: tier 3' keeps its sides in the verdict, the question reads it as shared, kind by kind
status: review
opened: 2026-12-06
priority: P0
cost: H
refs: [a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate, the-embedding-question-reads-two-vertices-on-one-point-key-as-one, boundary-meets-itself-cannot-tell-an-unrecorded-touch-from-a-crossing]
branch: embedgate/record-ties
pr: 8650
---


## Why

Ev's answer on PR 8574 replaced the `[open.self-contact]` interim
(`SelfContactUnread`) with the ties rule in `[topology.tiers]`'s
finished-body paragraph. At the gate, in order:

- tier 3′ confirms each record and reads the **sides** at every tie
  (which way each sheet's material lies);
- the verdict keeps where the tie lies and how the sheets leave it;
- the injectivity question reads each tie as it reads a shared edge or
  vertex, from those facts, and examines everything else of both faces.

What still refuses, typed:

- a tie the census cannot read (a record held on its citation alone);
- a kind of tie the question has no reading for yet, named, retiring
  kind by kind;
- an area contact inside one shell (`TouchesItself`).

About 205 workspace tests refuse `SelfContactUnread` on `embedgate/gate`
today (the gate row's census, 2026-12-06).

## Spec

Branch `embedgate/record-ties`, off `embedgate/gate`; stacks on
`the-embedding-question-reads-two-vertices-on-one-point-key-as-one` if
that lands first.

1. **The verdict keeps tier 3′'s tie facts.** Tier 3′ already confirms
   each record and reads its material sides. Keep, per confirmed
   record of a solid against itself, where the tie lies (a point, or a
   span of one line) and the sheets' directions there, as tier 3's
   facts are kept for a shared edge. The facts are derived at each
   finish; records still store no witness.
2. **The question reads the tie as shared, by kind.**
   - Vertex–vertex: a shared vertex (the reading that exists).
   - Edge–edge along a span: a shared edge over that span, with the
     angle from tier 3′'s facts in place of tier 3's.
   - Every other kind (vertex–edge, vertex–face, edge–face, an edge
     crossing at a point): refuses typed, naming the kind. This replaces
     `SelfContactUnread`, which narrows to a typed "no reading for this
     kind yet" carrying the kind. Each kind retires as it gets a reading;
     file one row per kind with its workspace count.
   - A record tier 3′ cannot read (held on its citation) is no tie: the
     solid refuses typed, as today.
3. **Examine the rest.** Both faces are still examined everywhere off
   the tie. A pin must show this: a recorded vertex–vertex or edge–edge
   tie whose faces also cross elsewhere still refuses `BoundaryMeetsItself`,
   naming the crossing.
4. **`crates/topo/README.md`, tier 3′:** say that sides are read at
   every tie of a solid, shared point keys included, and that the
   question reads ties as shared. This lands with the change. It is the
   ratified rule (PR 8574) written where the code lives, not a new
   decision.
5. Re-measure the gate row's census: the `SelfContactUnread` set by kind
   before and after, and the kinds left.

Review tier: dual Opus (a new fact type the verdict carries and the
question reads).
