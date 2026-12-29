---
id: an-edge-on-a-wall-with-its-ends-tied-and-its-own-record-missing-spends-the-gates-pair-budget
kind: issue
title: An edge on a cylinder's ruling whose ends are tied and whose own record is missing spends the gate's whole pair budget, where the vertex tie alone answers a crossing at once
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## Finding

The body of `record_ties::an_edge_up_a_ruling_from_a_tied_vertex_is_a_slit_and_its_sunk_twin_is_refused`
(`crates/topo/src/record_ties.rs`): the unit drum, and a part standing off
its wall with an edge up the ruling from `(1, 0, 0)` to `(1, 0, 0.3)`. With
the two vertices at `(1, 0, 0)` tied, and the edge's upper end recorded on
the wall, but **no record of the edge on the face**:

- the records confirm, each reads as a tie, and the sides rest, so the gate
  asks the embedding question;
- the question answers `Budget { Pairs { max_cell_pairs: 65536 } }` on the
  wall and one of the part's faces.

Measured on `embedgate/gate` 04990b3bc3b at ε = 1e-9, one run each: 215 s.
With the part turned inside out, a cavity whose edge lies on the wall, the
question takes 225 s, and `finish` 213 s to refuse `EmbeddingUncertified`.

The refusal is safe: no record states the edge's lying on the wall. The
finding is its cost and its name. With the vertices' record alone the
question answers `Crosses` in under 0.1 s, and with the edge's record too it
certifies the outside body in 0.1 s. Tying the far end takes the quick
crossing away.

No operation is known to leave such a body: each hands on every record.

## Next

Not looked into: which cells near the edge the search keeps dividing. An
edge whose two ends are tied to one face, lying on it at its middle, may be
a crossing that the search could verify there first.

