---
id: the-pole-guard-reads-every-pair-of-an-ids-copies-not-only-the-polygons-sides
kind: issue
title: the pole guard reads every pair of an id's copies, not only the polygon's sides
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Found by PR 8606's review (2026-12-06), which filed it as a style finding (confidence: likely).

## What it is

`trimmed::repeat_columns` raises the lattice's column count until no mesh id the polygon holds at two UV places has exactly one column strictly between two of its `u`s. It builds its spans from every pair of an id's distinct `u`s (the `spans` vector over `us[i + 1..]`), not from the polygon's sides between two copies. A pole met by two pole sides has four copies, so six pairs, of which two are sides: the other four bound no side.

The reviewer's witness is the fixture "two pole sides of one pole" in `trimmed::tests::repeat_columns_holds_every_pole_side`, handed 2: the guard answers 6, where the two sides alone clear at 2. The pair that holds it up is a cross pair such as (0.26, 0.61).

By the argument PR 8606 made for the least count (`[mesh.sizing]`: the coarsest step the bound allows; the guard is not a bound), columns laid for a pair that cannot carry #678's fan are columns nothing asked for.

## What is not known

Whether a cross pair can carry the fan. #678's shape is two triangles sharing an edge between two copies of one mesh vertex with one lattice column between; the argument is with `curved::pole_columns` today and moves with unit 6 (`rectangle-faces-move-to-the-chart-lane`). If the fan needs a polygon side between the two copies, the cross pairs go and the count falls on a pole with two sides. If a cross pair can carry it (two sides of one pole close enough that a triangle spans from one side's copy to the other's), the guard is right as it is and its doc should say which pairs it reads and why.

No suite or tour face has a pole with two pole sides on the chart lane: the fixture is a polygon built by hand. So the first step is to say whether such a face is reachable (a sphere wedge cut twice through its pole, or a pole rectangle unit 6 routes here whose loop visits the pole twice).

## Fix

Decide which of the two it is, from the fan's argument, and either read sides only or say in the doc that every pair is read and why. A row with a pole on two sides, through the public doors if a body reaches it.
