---
id: a-bend-whose-corner-ends-arcs-on-a-round-wall-refuses-to-shell
kind: issue
title: A slightly bent wall whose corner ends arcs on a round face often refuses to shell, typed
status: open
opened: 2027-01-02
priority: P2
cost: M
---

A prism with one side bent by 40 ε over its length, 1 m long, and a round
scoop across the top, so that the bend's upper corner is where two arcs on the
bar's wall meet. Shelled 2 cm thick, each answer is right (at rest, and of the
volume the moved walls leave) or a typed refusal. None is wrong. By ε, of eight
bodies (square and turned, bent in and out, two places of the bar):

| | 1e-9 | 1e-6 | least |
|---|---|---|---|
| walls on their corners | 4 build, the turned 4 refuse | 8 build | 8 refuse |
| one wall 0.45 ε off | 8 refuse | 8 refuse | 8 refuse |

Main gives the same answer on every one, at each ε.
Row: `a_bent_prism_with_arcs_at_its_ridge_shells_right_or_refuses`
(`crates/sweep/tests/a_wall_bent_by_a_little_moves_with_its_solid.rs`).

## What refuses

- `ReplaceFaceRead::VertexAgreement` and `VertexDisagreement`, 1 cm apart where
  a wall stands off its corner. A face is moved by itself, and the corner's own
  roots on the two walls are then compared. Each root is where the wall's plane
  meets the other edge, so what the corner stands off is divided by the walls'
  sine.
- `CertifyRead::EndpointStart` on a 5 cm shell at 1e-6, in the band at 1.0000 ε:
  the corner moves beside the ridge by the thickness times half the bend, 1 ε
  there, and an arc's end stays behind.

`UnitVec3::meet` and the move by what is asked serve a corner of planes alone.
A corner of two near-parallel planes and a round wall needs the same: the two
walls' line found by `meet`, and its meeting with the round wall read along it.

A drafted wall of this body refuses as `NeighbourNotPlanar`, by design. At a
bend of 1e4 ε the scoop itself refuses, `CurvedSectorSideUnsupported`.
