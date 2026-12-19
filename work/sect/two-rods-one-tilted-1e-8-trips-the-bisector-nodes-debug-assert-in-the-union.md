---
id: two-rods-one-tilted-1e-8-trips-the-bisector-nodes-debug-assert-in-the-union
kind: issue
title: the union of two unit rods, one tilted 1e-8 rad about y, panics on the bisector node's debug assertion
status: closed
opened: 2026-12-14
closed: 2026-12-17
priority: P1
cost: M
pr: 9531
branch: sect/two-rods-tilted
---

Found by the review of PR 9275 (BAND, a contact's caps are one plane by geometry); the reviewer's probe `rv_p2_rod_tilted`, uncommitted. It is the same on main.

**What.** Two unit rods extruded 1 along z, about `(0, 0)` and `(2, 0)`, the second turned 1e-8 rad about the y axis through `(1, 0, 0.5)` (its sketch plane from `sweep::test_support::sketch_from_axes`, origin `(-0.5θ, 0, θ)`, axes `(1, 0, −θ)` and `(0, 1, 0)`). `topo::union` panics in either operand order, in a debug build: "both walls' outward radials at a bisector node are its common normal" (`crates/geom-brep/src/pair_section/cylinders.rs`, the `debug_assert!` in the bisector pose's node loop, near :789). Turned 1e-8 about x instead, the union refuses typed. A release build skips the assertion, and what it then builds was not checked.

**Why it matters.** It is a panic reached through a public door (`topo::union`) on two valid operands. A wall pair the band reads as non-coaxial should refuse typed, or build. The assertion's tolerance is `band.escalate()`, and at a 1e-8 tilt over a unit height the walls' radials differ by about that much.

## 2026-12-17 — measured and closed (SECT, branch `sect/two-rods-tilted`)

**Measured.** The pose is right: turned about y the axes are coplanar
and meet at a hair's angle, so `cc_axes_coplanar` reads `Zero` and the
bisector pose stands, its nodes at `|p| ≈ 2/θ` below the rods. The
assertion was read at every node, before the region test, and the
deviation it read is the node's own rounding at that distance:
2.98e-8 at `θ = 1e-8` (`|p| = 2e8`, one ulp of 2e8), 3.7e-9 at
`θ = 1e-7`, 2.3e-10 at `θ = 1e-6`. Each trip, at the default ε
(`θ = 1e-8`) and at 1e-12 (`θ = 1e-8, 1e-7, 1e-6`), was at a node the
region does not hold, which the section never lists.

**The fix.** The check reads the nodes the section lists, after the
region test. With it there, the path is the one an assertion-free build
takes (the repo's release profile keeps `debug_assert!`, so release
panicked too): every pose of `θ ∈ {1e-4, 1e-6, 1e-7, 1e-8, 1e-10}` × both
axes × both orders at ε 1e-9, 1e-6 and 1e-12 either builds a body at
`2π` or refuses typed. At the default ε the row's pose refuses
`curve_carrier_gap` at 5e-9 (the overlap at the bottom cap is `θ/2`, in
band); turned about x it refuses `curve_face_pose_belly_graze`. At 1e-6
both tilts build at `2π`.

**Pinned** in `crates/sweep/tests/two_rods_one_tilted_union.rs`: both
axes, `θ = 1e-8` and `1e-6`, both orders; a body must be a legal operand
at the closed form's volume. Reverting the fix reds the about-y rows at
the default ε and 1e-12.
