---
id: runs-cover-takes-the-way-a-run-leaves-its-end-from-its-carriers-slope
kind: issue
title: runs_cover takes the way a run leaves its end from its carrier's slope there, which a certified spline may have backward
status: open
opened: 2026-12-25
priority: P1
cost: E
---

Found by reading in review of PR 11070, 2026-12-25 (CENSUSREAD,
`edge-direction-error`). **No body shows it yet.**

`runs_cover` in `crates/topo/src/census/curved.rs` asks whether a run goes on
along `own` from an end of the run that lies on `own`. Its closure `leaves` takes
the sign of the two carriers' derivatives there, with no band
(`LoopTurnRead::Along`).

A spline is certified to lie within `ε` of its faces, and nothing is certified
of its slope (`crates/topo/src/link/README.md`, "A spline edge's direction").
One whose first control point stands a tenth of `ε` behind its start leaves it
backward and is certified all the same: the `hook` of
`ground_rows::an_edge_runs_the_way_its_spline_goes`. There the sign is
reversed, on either of the two carriers. A run that stops is then read as going
on, and a stretch of `own` that nothing covers can read as covered; or the run
that carries it is read as stopping, and a covered edge as not.

## Done when

- The way is read off a place: where the run is, a stretch on from its end,
  against where `own` is, decided past what the two may stand apart by, as
  `ground::along_faces` turns its line. An edge too short to tell is undecided.
- A row has a hooked run, each way.
