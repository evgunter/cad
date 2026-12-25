---
id: the-wall-gate-counts-a-slots-air-as-material
kind: issue
title: a body with a slot narrower than two walls refuses to shell, the gate reading the slot's air as material
status: open
opened: 2026-12-24
priority: P2
cost: E
---

## Finding

`wall_clearance` (`crates/topo/src/shell.rs`) reads every pair of planar
faces whose outward normals oppose, and takes the distance between their
planes as `plane_offset(..).abs()`. Two such faces have the body between
them or the air of a slot, and the sign it drops says which. The two sides of
a slot move away from each other, so they never collide.

Measured on main's gate at `42ae4ebb1`: a channel 40 × 30 mm in section, with
19 mm of material either side of its slot, shelled closed at 1 mm.

| slot | result |
|---|---|
| 1 mm, 1.9 mm | refuses: "two faces face each other across 0.001 m of material and the walls between them need 0.002 m" |
| 2.1 mm, 4 mm | shells |

The refusal says material where there is air, and its recourse, a thinner
wall, is no use to a body with walls 19 mm thick.

## What would close it

Read the signed distance and pass a pair with the air between them. The sign
is decided at the band, and a pair in the band refuses as it does now. A row
for the channel above, closed and with its top opened.
