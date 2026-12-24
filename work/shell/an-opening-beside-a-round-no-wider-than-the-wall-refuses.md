---
id: an-opening-beside-a-round-no-wider-than-the-wall-refuses
kind: issue
title: An opening beside a round of radius at most the wall refuses, and so does a shallow tray with a rounded top edge: the closed cavity that is cut has no such round
status: open
opened: 2026-12-24
priority: P2
cost: H
refs: [a-wall-does-not-end-square-at-an-opening, a-closed-shell-whose-round-vanishes-beside-a-crease-does-not-say-what-to-change]
---

## Finding

An opening is cut into the closed cavity, so a body whose closed cavity does
not build does not open either, even where the wall that is asked for has
none of the trouble. Two shapes show it:

- **the opened face is a round of radius at most `t`**, or runs into one that
  is. The moved round has no radius left;
- **a shallow tray with a rounded top edge**, opened at the round and the flat
  together: the cavity's floor comes up past where the moved round starts.

`crates/geom-brep/README.md` (O4, *Opened*) reads an opened face not at all,
so neither should refuse for it.

## What would close it

Give the opened faces another distance in the closed cavity than the walls'.
The rim cut reads no surface of an opened face, so any distance at which the
cavity builds gives the same body. `opening_depths` (`crates/topo/src/shell.rs`)
already picks one for an opened face that stays or goes in by its walls' ends.
The gates read that same cavity, so the distance must not hide a crossing that
the finished body has.

## Done when

Both shapes open at their closed-form volumes, and one body opened at two
distances comes out the same bit for bit.
