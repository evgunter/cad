---
id: a-shared-crease-whose-ends-check-4-does-not-read-gives-no-side-to-the-faces-tangent-there
kind: issue
title: A shared crease whose ends check 4 does not read gives no side to the faces tangent there
status: open
opened: 2026-12-24
priority: P1
cost: M
---

## Finding

Where two faces tangent at a vertex share a crease there, tier 3 takes the
side beside it from check 4's reading of where the crease closes
(`tied_faces::Sector::crease`, `Tier3Facts::closes`). Check 4 names no end in
two cases, and the pair then keeps no side, whatever its other rim reads:

- an edge read station by station rather than over its whole length
  (`geom_brep::edge_wedge`, the `WedgeVerdict::Crease` with `closes: None`
  that the stations' signs give);
- a whole reading whose cover does not say which way it runs against the edge
  (`geom_brep::contact`, `Crossed::closes`).

The pair is left `topo::NoSide::SideUndecided`. No body that reaches either beside
two tangent analytic faces is known.

## Why P1

A pair with no side kept is refused by the embedding question once the
at-rest gate asks it (`work/embedgate/the-at-rest-gate-certifies-embedding.md`),
and until then nothing refuses it. Ev, on PR 10175 (2026-12-23), accepted that
silence as a transitional state "as long as actually fixing it is at least
P1".

## Repair shape

Have the cover carry which way it runs, and read an edge's end where only its
stations are read: at the vertex the two faces' first and second order are
exact, so the order it closes at is a reading there and not of the edge.
