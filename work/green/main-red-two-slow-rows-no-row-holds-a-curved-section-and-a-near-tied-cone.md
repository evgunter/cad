---
id: main-red-two-slow-rows-no-row-holds-a-curved-section-and-a-near-tied-cone
kind: issue
title: Main red: the plane's section reading at the least eps answers a wall it pins as refused, and a near-tied cone's derivative fuzz leaves its hull
status: open
opened: 2026-12-24
priority: P1
cost: M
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
