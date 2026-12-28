---
id: main-red-two-slow-rows-no-row-holds-a-curved-section-and-a-near-tied-cone
kind: issue
title: Main red: the plane's section reading at the least eps answers a wall it pins as refused, and a near-tied cone's derivative fuzz leaves its hull
status: closed
opened: 2026-12-24
priority: P1
cost: M
closed: 2026-12-25
---


Two slow rows red on main at `851888cd61` that no row named, met by the
SECTARMS lane on the curve-pair polish. Neither reaches the code that lane
changes: it logged every row that does. Seed `CAD_FUZZ_SEED=0x5eed1224`,
optimisation level 1.

1. `geom-brep::all plane_nurbs_readings::the_plane_reads_the_section_its_lane_read`,
   at the least ε 1.37e-12 alone (green at 1e-9 and 1e-6). The fixture "flat
   wall whose chart path bends" is pinned `Refused("TubeNotOneArc")` where ε
   is fine, and reads
   `Decided { ends: ["rim ChartSide { fixed: V, end: High } ChartSide { fixed: V, end: Low }"], regions: 0 }`
   (`crates/geom-brep/tests/plane_nurbs_readings.rs:255`). Whether that
   answer is right is not read here; if it is, the pin is stale.
2. `topo link::cone_oracle::three_pieces_near_tied_read_their_differences_derivative`,
   at 1e-9, 1e-6 and 1.37e-12: `off 1e-7: … wrong 0 … hull 1`, one draw of
   240 (turn 5) counted outside its hull
   (`crates/topo/src/link/cone_oracle.rs:973`). The draw's one-sided
   differences are 0.123 and −0.151, so its two sides straddle the tie;
   whether the count or the derivative is wrong is not read here.

## 2026-12-25 (GREEN, lane B, PR 11093)

1. The plane's section at the least ε turned when PR 9580 moved the least ε from
   1e-12 to 1.37e-12: run locally on main `9553aac6b8` it holds at 1e-12 and fails
   at 1.37e-12. Pinned red at the least ε at main's reading on SECTARMS's
   `the-bent-flat-wall-reads-one-rim-at-the-least-eps-where-1e-12-refuses` (P2).
2. The near-tied cone fails only at the seed `0x5eed1224`. It passes with random
   seeds (both nightlies, hosted probe 51760252144), and the seed fails before
   PR 10940 too. A fuzz finding, so held on ATREST's
   `the-near-tied-cone-fuzz-counts-a-draw-straddling-the-tie-outside-its-hull` (P2),
   not pinned.

This row closes.
