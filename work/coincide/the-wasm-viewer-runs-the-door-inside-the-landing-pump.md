---
id: the-wasm-viewer-runs-the-door-inside-the-landing-pump
kind: issue
title: On wasm the viewer's inline door seam runs the coincidence door inside the same pump that lands the evaluation
status: open
opened: 2026-10-11
priority: P2
cost: M
---

Found in review of PR 4670 (`the-symbolic-door-proves-at-one-strength-at-rest`).

The viewer runs the coincidence door at rest through `viewer::evalseam::DoorService`. The native build uses `ThreadProver`, on its own worker. The wasm build (`crates/viewer/src/app.rs` `prover`) and every session built by `DocSession::new` / `DocSession::inline` use `InlineProver`, whose `poll` runs the door. `DocSession::pump` polls it right after landing the evaluation, so on wasm the frame that lands a filleted document waits for the door's replay and discharge: seconds in release on the composed dies (die_composed_tour, 27.7 s).

That contradicts `DoorService`'s promise that a landing draws at once, and Ev's "off the draw path" (PR 4644) for that build. The evaluation seam has the same posture on wasm today (`InlineEvaluator` runs inside `poll`), so the fix is the same: a Worker-backed seam, or an inline slice that spreads the door across frames.

Done when the wasm build's landing draws before its door runs.

**2026-12-23:** the door replays only what its asking rows read (`ux/door-cone`). For a mirror across its own face with a fillet, a chamfer and a shell beside it, that is about 0.4 s where it was 6 to 7 s (release, native, one thread). A row that stands on a filleted body still waits for the fillet, so the row stands.

**2026-12-23, driven (UX, exploratory drive 3):** the "row that stands on a
filleted body" is an ordinary first part. An 80 × 50 × 6 mm plate with four
5 mm holes, its four vertical edges filleted at 6 mm, and a round boss drawn
on its top and united with it: the drive's `settle`, which waits for the
door, takes 14 to 15 s after opening the file and again after each later
edit, such as adding a circle on the boss (native release, 4 cores).

| the plate | the wait after the union |
|---|---|
| square corners, four holes | up to 1.8 s |
| four filleted corners, no hole | under 1.5 s |
| four filleted corners, one hole | 4.6 s |
| four filleted corners, four holes | 14 to 15 s |

On the desktop the body lands first and the checks come late, with one core
busy after every edit. In the browser build, going by this row, the page
would stop for it; that was not measured. All of six stack samples were in
the door's replay of the fillet at `Sym`: `sweep::blend::surgery::ring_clearance_pass`
→ `Position::norm_over` (`geom::curves::conic::polynomial::norm`), under
`coincide::replay::rungs`. So the cost is one reading per hole of the
filleted face, and that reading at the symbolic scalar is worth a look of
its own.

The table is from main `0561d22df`. On `4e28e7d0e` only the last row was run
again, as one script that opens the united part and settles: 15.9 s in all,
almost all of it one core's work.
