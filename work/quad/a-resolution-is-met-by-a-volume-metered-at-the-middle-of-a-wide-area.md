---
id: a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area
kind: issue
title: A measurement says Met on a volume of 6.6 ± 13.9 for 0.47, because its width is metered at the middle of a wide area
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-24
pr: 10431
---


Found by the review of PR 10431 (LATHE) on that branch, and then on main.

`mean_boundary_displacement` (`crates/geom-brep/src/props/quad/run.rs`) turned
a flux's width into a length at the middle of the area's enclosure. An area
known only from above has a middle that is no area of the face, so the length
came out too short by as much as the enclosure was wide, and
`mass_properties` answered `Stop::Met`.

**On main** (`f78e733a56`), the solid 2 m tall with one rational wall whose net
is a quarter ellipse raised by a factor of the coefficients shown, in turn, at
a resolution of 1.02e-6 m:

| wall | factor | volume (truth 0.4728) | area read | stop |
|---|---|---|---|---|
| (8, 1) | 1, 20, 1/20 | 0.479 ± 0.016 | 1.7e6 ± 1.7e6 | Met |
| (5, 1) | 1, 200, 1/100 | 6.6 ± 13.9 | 2.0e10 ± 2.0e10 | Met |
| (11, 1) | 1, 20, 1/20 | 3.0e4 ± 7.9e4 | 1.2e12 ± 1.2e12 | Met |

The enclosures hold the truth. What is wrong is the answer that the width asked
for was reached.

## How it was closed

The length is read at the least area enclosed, so a resolution is met only
where it is met for every area the face may have. `[tolerance.measure]` asks
for the displacement that the width *may* amount to. With no area shown
positive no length bounds the width, and the walk goes on. The three walls
above now read 0.47280 ± 2.4e-6, ± 1.7e-6 and ± 4.1e-7. Held by
`the_convergence_meter_reads_the_least_area` and
`a_volume_beside_a_wide_area_is_measured_to_its_resolution`.
