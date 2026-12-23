---
id: a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run
kind: issue
title: A recorded end a few float steps from its shallow crossing refuses as Escalated since PR 9249 made its window the end's run
status: closed
opened: 2026-12-14
closed: 2026-12-23
priority: P1
cost: M
refs: [a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span, a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone, three-readers-hold-three-rules-for-a-window-at-an-end, 9249, 9241]
branch: scalar/a-recorded-end-is-crosss-meeting
pr: 9771
---

Found by the review of PR 9249 (`scalar/a-past-the-end-window-holds-its-root`, MAJOR 1, demonstrated). Ruled 2026-12-14: the refusal stays, and the reading is filed here.

**What moved.** PR 9249 makes a refused end's window the end's run: from the end inward to where f is decided past the band. That run is at least (K−1)ε÷sine long, and `cross` widens it by Kε over the least speed. `topo` `splitting::classify`'s `window_at_an_end` reads a window as the end's only when the window's far end is decided outside the span. A run's far end is always inside, so no window the walk makes is read as an end's any more. Over the reviewer's 35,859 spans, the refusals read as the end's went from 536 / 784 / 766 at the base (ε 1e-9 / 1e-12 / 2e-13) to 0 / 0 / 0.
- At ε 1e-12 and 2e-13 the base read 29 and 52 of those with the root inside the span, past the band (up to 1,500 bands). Those were silent losses, and PR 9249 closes them.
- At ε 1e-9 none of the base's 536 readings was wrong by the exact oracle. They now refuse.
- Through `edge_roots`: a straight cubic that stops within three float steps of its crossing of a 1 km cylinder at sine 1e-4, with the stop recorded, at ε 1e-9. The base answers `Ok(([], true))`; PR 9249's head answers `Err(Method { SplineComposite, Escalated })`, at 6 of 6 stops. PR 9249 pins that refusal with a row that names this one.

**The route (DL5.2, `crates/geom-core/README.md`).** A searched value is admitted inside the enclosure its search proved, by the residual of the equation it solves. A reader then decides for every candidate in the enclosure, or carries the bound as an allowance.
- The run is the end's monotone piece, so it holds at most one root.
- At an end whose record puts it on the face (a recorded stop), the run's root is therefore the end's meeting. The reading is sound once the run is carried as the meeting's allowance.
- The base's silent losses came from reading the end's meeting with no allowance (a point). It was not wrong to read the end at all.

So the reading comes back once the meeting carries its run. PR 9241's end carries the run and an arc, set at one site per arm (`work/scalar/log.md`, 2026-12-14 08:19Z). This row is the reader's half:
- `edge_roots` answers a recorded end's meeting with the run as its allowance;
- each reader of that answer decides for every candidate in the run, or refuses typed.

PR 9249 deletes the composite arm of `window_at_an_end`, which no walk-made window reaches; this row's reader is built against the run, not that arm.

Done when the row PR 9249 pins as a refusal (`edge_roots` at a recorded stop near a shallow crossing, ε 1e-9) reads the end's meeting with its run carried, and a mutant that drops the allowance (a point meeting) reds a row whose root is past the band inside the span, at ε 1e-12.


## 2026-12-21: PR 9688 deletes the reader this row was dispatched against

SPLICE's `one-owner-of-an-end` (PR 9688) deletes `classify::window_at_an_end` and `edge_roots`' window arm. At the split plane what an end owns is now `cross`'s answer alone: a meeting the end rule gives an end (by its chord, or by its run as `OnSpan::Joined`) is that end's and inserts nothing, and any window left refuses `CrossingEscalated`. The vertex's record is only checked against it (`curve_face::ends_agree`: a met end's vertex is not decided off). A window is never read as an end's because the vertex is recorded on the plane. So the dispatched branch `scalar/a-recorded-end-reads-its-run` (last pushed 2026-12-14, 267 lines in `classify.rs`) conflicts with PR 9688 in `edge_roots`. Its "edge_roots answers a recorded end's run" has to be rebuilt on `cross`'s answer: a recorded end's shallow meeting is the end's where the end rule joins it, and refuses where it does not.

## 2026-12-22: built along DL5.2 (unit `a-recorded-end-is-crosss-meeting`)

The re-scoped route is built in the composite walk, not in a reader. An end the walk reads ON is the end's meeting, `cross`'s answer, carrying its run as its arc. `edge_roots` is unchanged and reads that meeting through `ends_agree`. The arms changed, in `crates/geom-brep/src/curve_face/composite/walk.rs`:
- `past_the_end`: an end read ON was the end's meeting only where the continuation's reach was decided within the band's zero. It refused over the end's run where that reach read in the gap (`Escalated`, `spline_composite_end_stretch`) or past the band, or where no continuation crossed (`Unsettled::Tangency`). It is now the end's meeting wherever a continuation of the end's polynomial is shown on the other side within a width of the end, by more than its rounding, which bounds how far out the crossing stands (`walk::outward`). Where none is, it refuses `Tangency` as before.
- `near_end`'s "`f` read zero at the end" arm answered a point meeting with no arc. It now carries the end's run. On the shallow cubic at `10⁻¹²`, a stop 30 bands past the oracle's root was answered at the stop's point alone.

An end the band reads in its gap keeps today's window (`[ev]` PR 9733). The 9249 row (`ε 10⁻⁹`) now answers the stop's meeting, and a mutant answering the end alone reds the `10⁻¹²` row (`end_window_rows::an_end_read_on_is_its_meeting_with_an_arc_that_holds_the_crossing`).

At `Interval` this row's fixture still refuses, in an arm this unit did not change: that case is `two-composite-end-arms-decide-on-by-a-length-along-the-crossing`'s.

## Closed by PR 9771 (2026-12-23)

An end the composite walk reads ON is `cross`'s meeting, and its arc holds the crossing it stands for, or the walk refuses `Tangency`. That is this row's reading at `f64` and at a dual. What is left is not this row's:
- **At `Interval`** the fixture above still refuses: `two-composite-end-arms-decide-on-by-a-length-along-the-crossing` (P2).
- **An end in the band's gap** keeps its window: SPLICE's `[ev]` PR 9733.
- **An end flat to order 4 or more** (degree 5 and up) refuses `Tangency` where its side cannot be told from rounding within a width past it.
