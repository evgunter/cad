---
id: the-chord-schedules-search-costs-near-half-a-small-bodys-meshing-call
kind: issue
title: The chord schedule's search costs near half a small body's meshing call where an edge's image is a spline section
status: open
opened: 2026-12-07
priority: P1
cost: M
refs: [8331]
---


## Finding

The graded chord schedule (`crates/mesh/src/schedule.rs`, PR 8331) asks the speed bound once per piece it weighs, and on an edge whose image is a spline section each ask costs about 0.4 to 1.5 ms. On small bodies with no edge near a pole the search is a large share of the meshing call. Measured in release on PR 8331's head `fba5d877d5` by its lane, on a loaded box, so the times are to be read as shares:

| body | δ | meshing call | search | asks |
|---|---|---|---|---|
| cone and ball, d 1e-2, union | 2e-2 / 2e-3 / 2e-4 | 0.197 / 0.287 / 0.353 s | 80 / 118 / 167 ms (40 to 47%) | 55 / 149 / 459 |
| rod 3e-2 from the pole, difference | 2e-2 / 2e-3 / 2e-4 | 0.107 / 0.129 / 0.152 s | 18 / 36 / 35 ms | 17 / 35 / 59 |
| bodies with no spline section (`thru:0.1`, `tilt:1:1e-2`) | | | 1 to 13 ms | 121 to 1301 |

The review of that PR measured the same bodies base against head: the cone and ball 0.14 → 0.22 s at δ 2e-2, 0.14 → 0.28 s at 2e-3, 0.18 → 0.36 s at 2e-4; the rod far from the pole 0.106 → 0.172 s.

On the cone two section edges search and gain (60 → 21 and 97 → 28 chords at δ 2e-2); a search that gains nothing spends 0 to 5 asks, and on the rod two edges of whole-span count 6 spend 5 to 7 asks for no gain. The lane's reading: no root that is already tight is searched past what it takes to know it is tight, so there is no early exit that cannot change a count; the cost is the speed bound's own evaluation on a spline-section image, per ask.

## What is not known

Whether the per-ask cost is the bound's arithmetic or a re-derivation each ask could share (the image's control data, its derivative bounds); and what the search costs across the suite, which nobody measured.

## Fix

Profile one ask on a spline-section image first. If an ask re-derives what the edge could hold once, hold it; if the bound is the cost, a cheaper bound for the search with the exact one at the leaves is a design question and gets its own row.

- 2026-12-26 — **Re-banded P1** (TESSLANE orchestrator; Ev, in chat: whatever would be likely to cause a perceptible lag in a very common situation is P1 at least). Cuts of one curved surface by another are everyday parts, and the cost outlived PR 10528. Measured on main of 2026-12-26 (release, 4 vCPU): the tour's `klein_bottle`, tubes and cones joined on spline and spiric edges with no spline face, meshes in 164 ms at a δ of its diagonal over 1000 and 199 ms at 1/3000. On a loaded box, 385 ms at one δ, 788 ms at δ 1e9, and **330 ms with a warm `PatchMemo`**. The time that hardly turns on δ and that the memo does not spare is spent before the faces are meshed, in the chord pass. How much of it is the search and how much one ask is not profiled, and a rod through a round bar is not measured: both come first. A bound that an unchanged edge could hold from one tessellation to the next would spare the warm call too.
