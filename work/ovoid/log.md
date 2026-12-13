# OVOID — log

## 2026-11-22 — opened (PROFILE cut lane)

Cut out of PROFILE (load 35/30 before the build was priced) by the cut
of Ev's PR 7289 ruling. Parts 1 and 2 of the build are 53 points
(8 + 8 + 8 + 3 + 8 + 3 + 3 + 1 + 8 + 3); load at opening is units 1 and
2, 16. Part 3 went to SPLINEWALL, opened beside it. The parent row
came from profile by `git mv`, id kept, parked on the last unit here
and the last on SPLINEWALL.
- 2026-12-07 — (TESSLANE orchestrator, unit 6, PR 8613) `demos/tour/src/lily.rs`: two lines of text say "chart lane" where they said "trimmed lane" (a comment and a panic message); no scene or pin changed.
- 2026-12-12 — (TESSLIE, lane `tesslie/finished-body`) `demos/tour/src/lily.rs`: `seamed_lantern` returns the carved lantern as its subtract finished it (`AtRestBody<f64>`), since `mesh::tessellate` takes a finished body. No scene or pin changes.
