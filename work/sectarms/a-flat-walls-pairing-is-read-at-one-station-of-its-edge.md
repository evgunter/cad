---
id: a-flat-walls-pairing-is-read-at-one-station-of-its-edge
kind: issue
title: Where two flush faces are flat about their edge, which way they leave it is read at one station
status: open
opened: 2026-12-29
priority: P1
cost: E
---

Found by the review of the fold along a flush edge (PR 11649's lane).

## What

An edge's walk asks nine stations for a verdict. Whether two faces that touch go on
across the edge or lie folded back is asked in `second_order_walk`
(`crates/geom-brep/src/dihedral.rs`), which returns at the first station where
neither face bends away from the other. So between two flat faces the first
station's pairing is the edge's, and the other eight are not read. Beside a
cylinder, where each station has a bend to read, they are.

**Seen**: before `contact::sides_along`, a flat spline wall folded back over its
neighbour along 47% of their edge passed tier 3.

## Where it still shows

`sides_along` reads which way the faces leave the whole edge, and refuses a turn
that it finds. Where it ends unread the station's answer stands alone
([the three ways it does](../scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md)),
and there a wide fold passes that the other stations would find.

## The fix

Read the pairing at every station that touches, and refuse where two differ
(`MixedStations::Material`), bend or no bend. It wants its counts over the suites:
a station may be undecided where today it is not asked.
