---
id: changing-a-mates-kind-empties-its-seats-unsaid
kind: issue
title: changing a mate row's kind empties the seats the new kind cannot read, and says nothing, so the change looks as if it did not take
status: closed
opened: 2026-12-18
priority: P1
cost: E
branch: ux/mate-rows
pr: 9792
closed: 2026-12-23
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). Ev: "i already added a plane mate ... changing it to an axis mate
doesn't seem to work either". `Change::ChooseKind` (`placement.rs`
about 3301) builds a fresh row of the new kind and re-seats each old
pick by `MateSeat::filled_by(kind, ...)`; a flat face reads no axis, so
the axis seats come up empty, and the row only says "none picked". It
reads as if the kind change did nothing.

## Fix

When a kind change drops picks, say so on the row ("the two flat faces
read no axis: pick an edge or a round face"), and draw the emptied
seats as waiting for a pick, so the next step is plain.
