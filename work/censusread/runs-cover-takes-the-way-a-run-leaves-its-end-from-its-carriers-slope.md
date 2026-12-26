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

The way is read off places on the two curves (`runs_ahead`), and off the
slopes for two lines alone. `cover_rows::a_hooked_run_goes_the_way_its_places_do`
has the hooked run, each way.

**What a wrong answer cost, and why this is P3 and not P1.** The one reader is
check 6, which asks whether a planar loop whose turn it could not read is a slit
of no width (`validate::is_slit`).

- *Not covered, wrongly:* a slit refuses as `LoopTurnUndecided`. A body shows it,
  `planar_turn_rows::a_slit_on_a_spline_bent_back_is_the_gates`. It is a refusal,
  of a face with no width.
- *Covered, wrongly:* `runs_cover` alone shows it. No body was found, and by
  reading it could only drop the refusal of a face thinner than the band; its
  overlaps are handed to the at-rest gate all the same.

**Left undecided that the slopes decided:** a spline edge of 17 to 40 ε that
bends through some 95° or more, covered by one run as long as itself.
