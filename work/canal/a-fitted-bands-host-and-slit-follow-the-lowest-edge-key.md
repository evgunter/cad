---
id: a-fitted-bands-host-and-slit-follow-the-lowest-edge-key
kind: issue
title: Which support of a fitted band between two curved walls is its host, and which seam its slit is named for, follow the arena's order
status: open
opened: 2026-12-28
priority: P2
cost: M
---

A trim of a blend is named for its support as `Host` or `Mate`
(`RimSide`). The host is the plane where there is one; between two curved
walls it is the first face of the run's lowest-keyed edge
(`crates/sweep/src/blend/grown.rs`, `standing`), as it is for a rim with an
arm. And a fitted band's slit is named for the seam at the crossing it
starts from, the first of the run's crossings that serves
(`crates/sweep/src/blend/fitted.rs`, `plan`), which the run's order picks.
Keys are the arena's order and no property of the solid. So an edit that
does not touch the fillet, but changes the order in which a boolean mints
the rim's edges, can swap the names of the two trims, or hand the slit to
the other wall's seam, and a selection of either then resolves to the wrong
edge or to none.

A tee of the same two rods, a branch of radius 3 mm on a pipe of 10 mm,
filleted at 1 mm: with the branch's seam at 0.3 rad and the pipe's at 0.4
the host is the branch, and with both seams at 0 it is the pipe.

A covariant rule would say which wall by a name: the two walls' own names,
or the edge's side.

## Done when

The names of a fitted band's trims and slit do not change when the edges of
the source body are minted in another order.
