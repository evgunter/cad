---
id: two-rods-one-tilted-1e-8-trips-the-bisector-nodes-debug-assert-in-the-union
kind: issue
title: the union of two unit rods, one tilted 1e-8 rad about y, panics on the bisector node's debug assertion
status: open
opened: 2026-12-14
priority: P1
cost: M
---

Found by the review of PR 9275 (BAND, a contact's caps are one plane by geometry); the reviewer's probe `rv_p2_rod_tilted`, uncommitted. It is the same on main.

**What.** Two unit rods extruded 1 along z, about `(0, 0)` and `(2, 0)`, the second turned 1e-8 rad about the y axis through `(1, 0, 0.5)` (its sketch plane from `sweep::test_support::sketch_from_axes`, origin `(-0.5θ, 0, θ)`, axes `(1, 0, −θ)` and `(0, 1, 0)`). `topo::union` panics in either operand order, in a debug build: "both walls' outward radials at a bisector node are its common normal" (`crates/geom-brep/src/pair_section/cylinders.rs`, the `debug_assert!` in the bisector pose's node loop, near :789). Turned 1e-8 about x instead, the union refuses typed. A release build skips the assertion, and what it then builds was not checked.

**Why it matters.** It is a panic reached through a public door (`topo::union`) on two valid operands. A wall pair the band reads as non-coaxial should refuse typed, or build. The assertion's tolerance is `band.escalate()`, and at a 1e-8 tilt over a unit height the walls' radials differ by about that much.
