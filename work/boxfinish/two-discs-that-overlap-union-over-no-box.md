---
id: two-discs-that-overlap-union-over-no-box
kind: issue
title: Two overlapping discs union and intersect at f64 and over no box: a rim's root on the other's wall is held to the zero over the whole box
status: dispatched
opened: 2026-12-27
priority: P1
cost: H
---

**The document.** Two discs of radius 1 and height 1, each rim split in two (at 0.3 and 0.7 rad),
standing level. The second is at `(1.2 + s, 0.17)`. Their union and their intersection, evaluated once at
`Sym<Interval>` with the drive's dials, ε 1e-9:

| `s` | union | intersection |
|---|---|---|
| 0, at `f64` | builds | builds |
| ±1e-6 | refuses, 17 s | refuses, 16 s |
| ±1e-3 | refuses, 30 s | stopped at 45 s |

(Unoptimised build.) The same with the second disc 2 high and 0.5 lower, so that no cap is level: refuses alike,
the union at both widths and the intersection at ±1e-6. **Two blocks, and a disc with a block, so placed
build at both widths.** At ±1e-6 they leave nothing open.

**What refuses.** `CurvedPierceEscalated`, `ArcCylinderRoots`, on `ConicQuadricRead::SubSide`: a margin of
±1.2e-6 for `s` in ±1e-6, and of ±1.2e-3 for ±1e-3.

**Where, by reading.** A rim against the other's wall is placed between the two extremes of its first
harmonic (`curve_face::circle_roots::roots_between_extremes`), by bisection
(`half_angle::placed_between`). Over a box the bisection stops at a bracket that holds every member's root,
and the residual read there is as wide as the box. It has to read zero, so no box wider than about ε passes. A
bisected root is no expression of `s`, so the symbolic scalar cannot cancel it. A circle against a sphere has
its roots in closed form (`sphere_roots`), and a circle square to a wall has the same harmonic.

**Not tried:** whether the closed form cures it, and what refuses next.

**Do not only accept the wide bracket.** The readers of an edge against a face rely on the root being held to the
zero: PR 11623 loosened the walk's reading and broke
`no_certified_root_of_a_shallow_crossing_is_placed_past_the_band`.

**Done when** the union and the intersection build over ±1e-3 with nothing open, or a row says what is left.
