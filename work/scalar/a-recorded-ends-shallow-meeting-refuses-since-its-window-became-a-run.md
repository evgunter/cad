---
id: a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run
kind: issue
title: A recorded end a few float steps from its shallow crossing refuses as Escalated since PR 9249 made its window the end's run
status: parked
opened: 2026-12-14
priority: P1
cost: M
refs: [a-past-the-end-window-is-a-point-that-misses-the-root-inside-the-span, a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone, three-readers-hold-three-rules-for-a-window-at-an-end, 9249, 9241]
blocked_on: [a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone]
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


## 2026-12-22: stopped, the route no longer holds on main (unit `a-recorded-end-reads-its-run`)

The branch `scalar/a-recorded-end-reads-its-run` built this row's route against 9241's head. That base was `8a4b87e11a9`, with 9241's later head `0c10529f` merged in. The build is at `aa4bc305`, not merged with main, and no PR is open. It made one function, `curve_face::end_meeting`, answer whether a window or a meeting is an end's, with the end's run as its allowance. `edge_roots` read a refused composite end run as the end's meeting wherever that end's vertex was recorded on the plane. Both done-when rows were built, and the point mutant reds them.

Measured on main `bee3b34def6`'s merge target (main of 2026-12-22), two texts now decide the question this route answers, and they decide it the other way:
- `crates/geom-brep/README.md` (PR 9688, `splice/one-owner-of-an-end`, merged 2026-12-21): "What an end owns is `cross`'s answer, and whether the end's vertex lies on the object is the vertex rows'. A reader that holds both decides neither by the other". The two are checked one way (`curve_face::ends_agree`). Main's `edge_roots` now refuses on any window ("Any window refuses") and calls `ends_agree`. `window_at_an_end` is gone. The route here lets the vertex's record decide that a refused window is the end's, which that text rules out.
- `crates/geom-core/README.md` DL5.2 (PR 9181, ratified 2026-12-14): a decision about where a crossing's root stands against an end "is asked of the model …: whether the end's point lies within the band of the surface". Where the model puts the two within the band of each other, they are one meeting. The question goes to the model, not to the vertex's record.

What this measured that bears on the next route. At the six stops of PR 9249's row (`ε 10⁻⁹`), and at the `10⁻¹²` stops 10 and 100 bands past the root, the walk's end reads ON at `spline_composite_root_on`. The refusal is the continuation's reach (`spline_composite_end_stretch`, in the gap) or a `Tangency` stretch. So the model already puts the end's point within the band of the surface, and the run is the end's monotone piece, which holds one root. Under DL5.2 that is one meeting, the end's, and it is `cross`'s own answer to give, with the run as its allowance (as `OnSpan::Joined` gives one). It is not a reader's to give from a record. That makes the fix a change to the composite walk's `near_end`/`past_the_end` arms on SPLICE ground (`crates/geom-brep/src/curve_face/composite/walk.rs`), with `edge_roots` unchanged. That is a re-scope for the orchestrator. The riding row (`three-readers-hold-three-rules-for-a-window-at-an-end`) is largely answered by PR 9688 for the plane readers. `departure` and the `landings` gate are outside its list of `ends_agree` callers, and still to be read against it.
