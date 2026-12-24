---
id: torus-wall-fixture-reverses-a-parallel-by-hand
kind: issue
title: The torus_wall test fixture spells a reversed parallel by hand rather than through Curve3::reversed
status: closed
opened: 2026-10-03
closed: 2026-12-24
priority: P4
cost: E
refs: [3895]
---


## What

`crates/topo/src/boolean/boxes.rs`, the test fixture `torus_wall`: its
descending parallel is the ascending circle with `axis: -axis` and its
`u_ref` moved to the arc's far end, a hand spelling of "the same circle
run back". JOIN-3 gave the reversal one home, `geom::Curve3::reversed`
(θ ↦ −θ about the flipped axis), read by every `chord_join` site; found
by JOIN-3's dual review (Q1). The fixture is not JOIN's ground, so it is
noted here rather than edited.

## Fix

Build the descending parallel as the ascending one's `reversed()`, its
interval `[−u1, −u0]`, if nothing reads the moved `u_ref`.

## Since `cover-topo-faces` (2026-11-08)

Not taken: the fixture (`boolean::boxes::tests::torus_wall`) is
unchanged.

## Closed (2026-12-24, tracker clean-up): not wanted

This is one circle in one test fixture (`crates/topo/src/boxes.rs`, the tests' `torus_wall`), spelled with a reversed axis where `Curve3::reversed` would do. The fixture is right as it is and no shipped code reads it.
