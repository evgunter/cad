---
id: an-edge-that-parts-from-a-face-one-order-down-can-be-classed-on-it
kind: issue
title: An edge that leaves along a face and parts from it only by its bend can be classed on the face, though it goes into the solid or out of it
status: open
opened: 2027-01-02
priority: P2
cost: M
---

`vtxfac::cone_classes` reads such an edge `On`. A name asks only whether a class is
`Out`, so an edge that is inside is named right by it, and one that is outside is not.

On main at f563aab9b16, each class against the solid just along the edge, in all six
operations (families of the branch `probe/self-touching-faces`):

| Family | Documents drawn | Read `On`, inside | Read `On`, outside |
|---|---|---|---|
| `through`, an arc beside an arc | 100 | 9 | 0 |
| `rod`, a rod, a cone or a ball | 120 | 0 | 36 |

**One cause, traced on 2026-12-28** and not again since: where the partner has two
vertices at the point, 4e-17 apart, the bound-side reading takes the edge over that
distance, and its slack rule (`Unresolved::Slack` in `crates/topo/src/bound_side.rs`)
gives no side of a curved edge over any distance but none. The cone then reads the
edge at first order, on the corner's bound. Whether the edges counted above are that
case is not known. PR 11980 takes the slack off the height that such an edge is shown
to rise, and gives the side that is left: **the first step is to take both counts again
with it in.**

**Done when** both counts are none, or each has its cause.
