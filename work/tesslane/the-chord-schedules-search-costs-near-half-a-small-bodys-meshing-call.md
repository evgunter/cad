---
id: the-chord-schedules-search-costs-near-half-a-small-bodys-meshing-call
kind: issue
title: The chord schedule's search costs near half a small body's meshing call where an edge's image is a spline section
status: closed
opened: 2026-12-07
closed: 2026-12-26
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

## Closed

Measured first, release, 4 vCPU, bodies 0.6 to 4 long, at δ 4e-3, "again"
the same call a second time:

| body | spline edges | before, first / again | after, first / again |
|---|---|---|---|
| round bar drilled square; oblique; off axis | 4 | 8 to 11 ms / 8 to 11 ms | the same |
| two equal bars joined, square and oblique | 0 | 1 ms / 1 ms | the same |
| bars of radius 1 and 0.98 | 4 | 23 / 23 ms | the same |
| ball cut into a cylinder | 2 | 148 / 68 ms | 67 / 10 ms |
| ball joined to a cylinder | 2 | 166 / 78 ms | 60 / 12 ms |
| cone and ball joined | 3 | 223 / 90 ms | 100 / 14 ms |
| rod by a ball's pole | 4 | 182 / 51 ms | 71 / 5 ms |
| ring drilled | 2 | 115 / 20 ms | 56 / 5 ms |
| ring joined by a bar | 2 | 77 / 22 ms | 43 / 5 ms |

- **A cylinder's face asks nothing** (its rows lay no lattice to size a
  chord against), so a rod through a round bar never searched.
- **The search was not the largest part of a first call.** The reading of
  the whole edge that precedes it was: 99 ms of the ball and cylinder's
  170 in an instrumented run, nearly all of it each knot span's greatest speed, against 53 ms of
  search in 60 asks.
- **An ask read again what the edge could hold.** It restricted the net to
  every part of every knot span it met, some 83 restrictions an ask, and
  all but the parts at its two ends are the same for every ask.

So a projected net's speeds and whole parts are held for the process under
the image's numbers, and beside them the answer to each span asked
(`geom_brep::pcurve_cache::speed`, `NetTable`), on the terms that hold a
spline wall's bounds. The meshes are the same bytes on every body above at
four δ. What a call on the last bars costs is not the search:
`work/tesslane/laying-the-division-is-most-of-meshing-two-crossing-bars.md`.
