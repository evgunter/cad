---
id: the-second-and-third-pairs-of-a-mate-are-lit-in-one-blue
kind: issue
title: The second and third pairs of a mate are lit in one blue, so the picture does not say which is which
status: open
opened: 2026-12-26
priority: P3
cost: E
---

## What

When a mate of several pairs lands, the picture lights them all. The first
is in the one colour and every other pair in the second
(`PlacementEditor::lights`, `crates/viewer/src/placement.rs`: `pair.nth > 0`
is `PairRole::Second`), so of a mate of three pairs nothing in the picture
says which face goes with which.

## Done when

- Each pair can be told from the others in the picture, or pointing at a
  row lights its pair alone.
