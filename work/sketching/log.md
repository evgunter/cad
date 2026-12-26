# SKETCHING — the log

## 2026-12-23 — opened

Opened on request in chat, after a survey of what stands between the
kernel and everyday use put the missing constraint sketcher second,
behind blends on curved intersections. Nothing dispatched.
- 2026-12-24 — **From SMOOTH, a crossing on this program's ground:** `smooth/arc-modes-at-directed` has `arc_to` take `Bulge`, `Via` and `Center` from a directed tip, checked against the bound direction. In `crates/viewer/src/sketch.rs`, `Site::place` gives such an arc the shape that leaves along that direction (`Site::aimed`). Filed `an-arc-freshly-placed-to-the-start-is-shaped-to-another-point`. (arc-modes lane)
- 2026-12-26 — **Picked up; the track is active.** The design fork is dispatched to two designers (protocol `52f05eaad`; the draw is on its analysis branch), and beside it a lane that measures solvers on real sketches, whose numbers go to the designers in their second round. Not waited for: what a constrained sketch is does not depend on which solver is fast.
- 2026-12-26 — **The row missed ratified text.** `crates/editor-core/README.md` W1 to W9 already rules how a solution is chosen (a stored witness, certified by containment) and the two layers of the diagnosis, and `work/doctail/a-sketch-has-no-constraint-solver.md` and `work/doors/the-viewer-has-no-sketcher.md` hold the build of the solver and of the sketcher, both at P2 because "nobody is known to need it yet". The designers are told so. Whether those rows move here is decided with the cut of the build.
- 2026-12-26 — **The two easy rows go to one lane** (`sketching/placed-arcs`), single review of style: both change only the numbers that a freshly placed arc starts with.
- 2026-12-26 — **Both first reports are in** (on the fork's analysis branch), and round 2 is dispatched. They agree that the relations are stored and no solved number is, that a sketch left loose refuses by name and the GUI offers to pin it as drawn, and that W1 to W9 (PR 79) predates what it should build on. They differ on whether relations sit on the profile's steps or are a second written form, on solving against constructing, and on what says which solution is meant: the drawing, or a written side.
- 2026-12-26 — **A second measuring lane** (`sketching/sketch-corpus`, evidence only, never merged): what share of published real sketches closed-form steps can order. One designer's answer rests on that number. The solver lane also measures how often following a solution along a path refuses, on which the other's rests.
