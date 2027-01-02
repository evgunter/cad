---
id: an-extruded-prism-folded-just-past-the-band-does-not-re-import
kind: issue
title: An extruded prism whose top is folded a few ε past the band refuses on re-import, at VertexBuilt or EdgeOnDescription
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by the review of PR 10209 (2026-12-23), at its merge base
`4008f4f284` and at its head alike. Against DESIGN `[tolerance.boundary]`: "a
file the kernel exports from a finished body imports, at the tolerance the
body was built at".

The body is a prism 2 m long and 1 m deep, extruded from a pentagon, its top
two planes that meet along a ridge at mid length, lifted by the height below
over each 1 m half. Built, exported and imported at ε = 1e-9:

| lift | outcome |
|---|---|
| 0.8 to 4.9 ε | the profile door refuses to build it |
| 6 ε | builds and exports; import refuses at `VertexBuilt` |
| 20 ε | builds and exports; import refuses at `EdgeOnDescription` |
| 100 ε | imports |

The probe is `p4_a_native_crease_round_trips_whole` in
`review/PR-10209/probes.patch`, on branch
`importgate/review-one-record-sets`.

The same shape built at ε = 1e-10 and read at 1e-9, by the distance `g` of
each top off the other's plane:

| `g` | outcome at PR 10209 |
|---|---|
| 1.1 to 4 ε | refuses: undecided whether the two are one record |
| 5 to 8.9 ε | refuses at the edge's certification, its crossing angle undecided |
| 9.0 to 9.98 ε | imports, of the exact volume, and re-exports |
| 10.02 to 12 ε | refuses at `VertexBuilt` |
| 40 ε | refuses at `EdgeOnDescription` |

A line drawn into an arc and typed to 4 to 9 decimals
(`crates/sweep/tests/a_joint_typed_a_hair_off_tangent_builds.rs`, its sketches
at turns 0 and 0.7, extruded) meets the same refusal at `VertexBuilt`, where
the joint reads a decided shallow corner. Refused of tried, on the way out
and back:

| ε | joint decided | joint undecided |
|---|---|---|
| 1e-9 | 21 of 381 | 1 of 27 |
| 1e-6 | 0 of 154 | 0 of 36 |
| 1.37e-12 | 236 of 382 | 4 of 49 |

At the parent of PR 10868, 236 of 379 refused at 1e-9.

## What to find out

No cause is established. A guess: the section of two planes that nearly
coincide is ill-placed along them by the printed digits over the fold, so
the ridge rebuilt from the two planes stands off the printed ridge by more
than the file's band. The certification rows of the second table are
`an-imported-crease-chosen-over-its-faces-run-refuses-at-certification-over-the-edges-own-extent`.

## A sweep of ours at `VertexBuilt`, with its root

A square swept along a spline (`spline-sweep`, seed 31, case 8 of the
round-trip survey) comes back from a file that states 1e-9 or 1e-6 m. From
one that states 1e-5 m, some of its nearly flat walls are read as planes, and
import refuses at `VertexBuilt`, 1.13e-3 m off. The vertex is a corner between
four walls. `build::rooted` takes it where one wall's plane crosses the
straight edge between two others, which it meets at a small angle, so a plane
that moved by less than the band moves the root by a hundred times as much.
Nothing asks how far the root can move before the vertex is placed there.
The advice printed, to re-export the file, does not help: the file is sound.
