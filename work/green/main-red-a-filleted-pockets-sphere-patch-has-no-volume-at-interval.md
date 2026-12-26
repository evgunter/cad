---
id: main-red-a-filleted-pockets-sphere-patch-has-no-volume-at-interval
kind: issue
title: a rounded pocket with every edge filleted is not finished at Interval at the default ε (sweep slow set, red on main)
status: open
opened: 2026-12-25
priority: P2
cost: E
---

`sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
(slow set) fails on main at `da1eed6f35` at ε 1e-9, about 40 s alone. It
passed on a branch that had merged main at `7f263c904f`, so what broke it
landed on 2026-12-25 between the two.

On the grid, at `Interval`, the fillet refuses where the row expects it to
build: `NotFinished`, one finding, `VolumeUncomputable` at a sphere patch,
`Escalated` with `MarginDiag(Invalid)` under
`geom_brep::SphereFaceRead::LoopArea`, `check: Inventory`. At `f64` it
builds.

**Not bisected.** PR 10193 (`nearpoint/sphere-shape`) landed in that range and
is about the shape of a sphere's face, so it is the first place to look.

Found by the BAND round-rim-corner lane, whose own change is not in it: the
row fails alike on main's commit alone.
