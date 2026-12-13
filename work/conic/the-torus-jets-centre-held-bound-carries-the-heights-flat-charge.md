---
id: the-torus-jets-centre-held-bound-carries-the-heights-flat-charge
kind: issue
title: A centre-held conic's torus jet is bounded ~25x looser than its running arithmetic: Position::height charges each coefficient a flat short chain
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Found by `conic/poly-torus` (PR 9167). `implicit::conic_torus_jet` composes `F`'s jet from first degrees along the conic: the three world coordinates of `q` and its height along the torus axis, each `geom::Position::height(c, e)` read by `ConicPoly::jet_at`. On a conic held at its centre, each coordinate's bound at `a = 1e6` is about 3.5e-9 m, or `~32u·a`. The old running jet carried `~5u·a`, so `F`'s jet bound is about 25× looser: 2.1e-6 against 8.3e-8 in metres of residual, at `a = 1e6`. Held on its arc, the bound is ~3e-15 m per coordinate, and there is no gap.

The dominant term is not a rounding counted twice. `Position::height` (`crates/geom/src/curves/conic/polynomial.rs`, `height`) sets each coefficient with `ConicPoly::set`, which charges a flat `rounding_charge` of its magnitude: 8u·|S − c| on the constant and 8u·a, 8u·b on the pair. The operations' own rounding is about `u·|S − c|` (`geom::plane_offset_rounded` reads 4e-16 m there) and a few `u·a`. `jet_at` then adds the transcendental's ulp, 2u·a. PR 9150 moved `Position::squared_distance` to running arithmetic for the same reason. Moving `height` there too would close most of the gap for every first-degree reader, since only bounds move and no value bits do.

It moved no verdict in the lane's measurement (the ellipse × torus door, `a` up to 1.7e6, centre-held: refused before and after, `Unsettled::Exhausted`). A far-centred circle × torus near the band could refuse where the old jet answered.
