---
id: the-admission-floor-is-a-distance-budget-at-the-box-diagonal
kind: unit
title: the admission floor is a distance budget at the session box's diagonal, shown by an interval test per family, with stored lengths asked against the reach
status: closed
opened: 2026-12-18
priority: P1
cost: H
parent: site-rounding-charges-owed-a-re-posing
branch: oneround/ev-admission-floor
refs: [9580, 9010, 8299, 6380, 6964]
closed: 2026-12-24
pr: 9580
---


Ev approved `[ev]` PR 9580 on 2026-12-18 ("this plan sounds good!"). The unit builds that PR's text on its branch, `oneround/ev-admission-floor`, and the README text merges with the code, not before.

## What it builds

- **The constant.** `ADMISSION_FLOOR` is `32 · u · D`, where `D = 2√3 · box` is the session box's diagonal. ε_min(K) follows from it: 1.37e-12 m at K = 10, from 2.0e-13. `SHORT_CHAIN_ULPS` and anything it means elsewhere are re-read against the new text. Its doors stay where they are: no new door in `geom_core::running`.
- **The family tests.** One test per family of posed readings. Each reads the reading's own generic formula at `Interval` on inputs a diagonal apart, and holds the `f64` value within the floor of both ends of the enclosure. The families are those of the ten sites on `world-difference-chains-exceed-the-admission-floor-at-the-diagonal`, and every reading a unit has shown under the old floor.
- **The reach refusal.** Where the session box is asked of a piece, every length its carrier stores (a radius, or a stored centre's, apex's or axis point's distance from the box's centre) is asked against the rounding reach `R = D·(K − 1)·ε / ADMISSION_FLOOR`. A longer one refuses, typed as past the run's reach, unless the carrier is held about a point of the piece it serves.
- **The count.** Before landing, count what newly refuses:
  - (a) runs admitted today below the new ε_min;
  - (b) carriers past the reach, on the workspace's suites, the batteries and the demos.

  A class of (b) that refuses geometry someone is likely to write naturally goes back to Ev first (Ev's word on PR 8299, 2026-12-12).
- **Rows at the least ε.** Rows and CI jobs that run at ε = 1e-12 move to an admitted ε. The tightest admitted ε replaces them, chosen once and named in one place.

## Tier

H; a dual review under `docs/SECOND-REVIEWER-PROTOCOL.md` (the kernel's one rounding constant, a new refusal at every session-box door, and the least ε moved across the test tree). Written 2026-12-19 at the review's dispatch, from the cost letter H set when the row was filed.

## Not in this unit

- The ten charged sites. Each loses its charge in its own unit, shown inside by its family test.
- The two-chain argument (a stored number held to the construction that made it). It goes to a row of its own.
