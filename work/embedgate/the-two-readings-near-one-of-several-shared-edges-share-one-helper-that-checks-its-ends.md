---
id: the-two-readings-near-one-of-several-shared-edges-share-one-helper-that-checks-its-ends
kind: issue
title: parted_at_one_edge and parted_edge_by_edge build the same pair near one shared edge, and only one of them checks that a tied edge's ends are one point
status: open
opened: 2026-12-24
priority: P2
cost: C
---


## The two readings

- `injective::parted_at_one_edge` (PR 10264, on main's side) asks a pair near
  two shared edges again near each edge alone, both cells whole. Any surfaces.
- `injective::parted_edge_by_edge` (PR 10663, on the gate) reads one face in
  the pieces it has at a corner, and the whole partner near each piece's own
  edge. Planes alone, and a face presented near all the edges.

Neither holds the other's cases. The first certifies nothing where both cells
hold a stretch of both edges, which is the second's case. The second reads no
curved face, and no plane strip between two shared sides, which near both is
presented no way: the first's cases.

Measured on PR 10663's head `c18538663fb` with the first's code copied in, over
84 unions that fill a notch's corner, at 1e-9, 1e-6 and 1e-12 alike:

| asked | embedded |
|---|---|
| neither | 0 |
| `parted_at_one_edge` alone | 0 |
| `parted_edge_by_edge` alone | 82 |
| both | 82 |

With both in, PR 10663's rows pass, the bodies that must refuse included.

## What to do when they meet

PR 10264 reaches the gate with a merge of main. Whoever makes that merge:

- builds `parted_at_one_edge`'s pair by `injective::near_one_edge`, which PR
  10663 has for its own: the pair near this one edge, with its ends, once the
  two faces' own points at each end are decided one point within ε. The body of
  `parted_near_one` is then `first_order` on it. Main has no ties, so PR 10264
  needs no check there. On the gate a record can make two edges one by name,
  wherever each lies. No body was found that `parted_at_one_edge` certifies on a
  false record: the check is a precaution there. It asks nothing of an edge both
  faces hold by its own key, and nothing at a cut, where the census decides the
  span;
- asks `parted_at_one_edge` first and `parted_edge_by_edge` after it.

**One function only when a body needs pieces on a curved face.** Both cover one
face by parts and read the partner near each part's own edge, and the first is
the case of one part.
