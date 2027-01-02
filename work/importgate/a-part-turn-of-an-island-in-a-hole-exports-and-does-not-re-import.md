---
id: a-part-turn-of-an-island-in-a-hole-exports-and-does-not-re-import
kind: issue
title: A part turn of an island standing in a hole exports to STEP and refuses to import
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found by a review of PR 10225. The fault is older than that change: two
regions revolved apart and grafted into one body give the same refusal.

## What

A frame with an island standing in its hole, revolved by less than a full
turn about an axis off to its side. The body is two solids, valid at every
tier, and exports to STEP. The import refuses it: the census there cannot
clear the curved walls of the one solid from those of the other. A full
turn, an extrusion and a path sweep of the same profile all come back at
the right volume.

## Done when

The part turn comes back as two solids at the volume that it was exported
with.
