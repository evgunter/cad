---
id: which-of-its-decisions-a-parted-edge-cites-follows-the-order-of-the-join
kind: issue
title: Which of the decisions about it a parted edge cites follows the order of the join, though each it cites is about it
status: open
opened: 2026-12-27
priority: P3
cost: M
---

**Found** by comparing cites in PR 11874's rows. `f64`, default ε. No body, no cell and no
record differs, only which decisions a record cites.

**The document** is the first of
`an_edges_record_follows_a_parted_face::an_edge_standing_on_an_edge_that_lies_in_a_face_is_parted_in_every_order`:
a slab less a lump, in 14 turns of the join's list. The lump comes with records, among them:

- 1: a corner `V` = (1.5, 1, 1) stands inside the edge `E` from (1, 1, 1) to (2, 1, 1);
- 2, 3: `E`'s two ends lie in the leaning face; 4: `E` lies in it;
- 5: the upright edge under `V` lies in the block's side, whose boundary holds `E`.

The three pairs that the parting leaves cite, by the turn:

| pair | some turns | the others |
|---|---|---|
| `E`'s left half | 2, 4 | 1, 2 |
| `E`'s right half | 3, 4 | 1, 3 |
| the upright edge | 1, 5 | 5 |

Each set decides its pair, and each decision in it is about that pair. But a set is meant to be
free of the order: a record cites every decision on every shortest chain between its cells
(`topo::coincidence::Cites`).

**Two causes**, by reading:

- `slit::divide` drops the edge's own edge-on-face record (4) where it divides the edge at a
  vertex, and each piece is then backed by its ends. `slit::rest_on_boundary` carries it.
  `work/parting/the-parting-reads-no-edge-lying-in-a-face-no-record-names.md` has noted it.
- a decision that an earlier parting made structure is cited by the edge parted at it later
  (`slit::Settled`), and one that places a vertex already on the loops when it is parted is not.

In the drawn set of PR 11874's delta review some operations of main cite by the order too.

**Done when** the document cites one set in every turn, or the promise on `Cites` says what a parting keeps.
