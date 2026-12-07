PR 8331 arm census, part 1: the 144-cell ε 1e-12 grid is 144/144 Ok on the final rule, and the apex arm fires only at the four rod cells.

- Grid (reviewer's probe, 144 cells, ccb402c421's code): every cell Ok, check_mesh true, open 0.
- landing over the grid: Some(apex) at exactly the four rod:1e-2:a-b cells (δ 2e-1/1e-1/7e-2 on side (12,18), δ 2e-2 on (19,31); split point 4.85e-16 from the pole). stray 0, two-apex 0.
- Earlier runs, same code: mesh whole at ε 1e-9/1e-6/1e-12 (slow set in), Some(apex) only at those four cells at 1e-12; sweep meshing modules at 1e-6/1e-12, no arm fired.
- No cell that meshed on 45808492b7c refuses now.
- sweep at 1e-9 is running now (with the fold-cure census of item 3); then mesh and sweep again at all three ε.

Fix list 2: items 1, 2, 4(a,b), 5 pushed as e799409859.
- Item 2's Side::over row with a real image is not buildable: the chart door refuses every image through the pole (spline and circle both: NoGeneralLane Pose). So no door-made image reads on one piece and refuses on another through the singular set; the synthetic partition row holds the arm.
- 4(c) sweep done (9 hits); the premise is added to five of them, dispositions in the report.
- Items 3, 6, 7, 8 are next.
