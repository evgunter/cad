---
id: runs-cover-takes-the-way-a-run-leaves-its-end-from-its-carriers-slope
kind: issue
title: runs_cover takes the way a run leaves its end from its carrier's slope there, which a certified spline may have backward
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P3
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

## Closed

Where either edge is a fitted spline the way is read off places on the two
(`runs_ahead`); lines, conics and spirics keep their slopes, which are exact.
`cover_rows::a_hooked_run_goes_the_way_its_places_do` has the hooked run, each
way.

**What a wrong answer cost, and why this is P3 and not P1.** The one reader is
check 6, which asks whether a planar loop whose turn it could not read is a slit
of no width (`validate::is_slit`).

- *Not covered, wrongly:* a slit refuses as `LoopTurnUndecided`. A body shows it,
  `planar_turn_rows::a_slit_on_a_spline_bent_back_is_the_gates`.
- *Covered, wrongly:* `runs_cover` alone shows it, and no body was found. By
  inspection, what keeps it out is upstream: `is_slit` asks only of overlaps
  handed on, and `loop_crossing` and `tied_vertex` refuse the loops that would
  abuse it.

**Left undecided that the slopes decided:**

- a run that leaves the vertex of a closed spline edge backward, at any size: so
  a closed spline covered in two or more parts. One whole turn along another held
  the same way is read. No body of the suites has either;
- on an open spline, some short edges: in a random sweep none of 1 m, and the
  longest some 850 ε long.
