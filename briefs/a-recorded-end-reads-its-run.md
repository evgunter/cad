# Unit brief: a recorded end reads its meeting with its run

**Branch.** Work on `scalar/a-recorded-end-reads-its-run`.
- Branch from `origin/scalar/a-kept-crossing-is-placed-with-its-reach` at `8a4b87e11a9` (PR 9241, through review, on its last fix pass). Fetch first, and name the sha in the PR body.
- Open the PR against `scalar/a-kept-crossing-is-placed-with-its-reach`. It retargets to `main` once 9241 lands.
- Bring 9241's branch in by merging whenever it moves.

**Rows.**
- The unit carries `work/scalar/a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run.md` (P1). Read it in full: it states the defect, the route and when the unit is done.
- `work/scalar/three-readers-hold-three-rules-for-a-window-at-an-end.md` (P2) rides with it. The reader this unit builds is that row's one function, so it is built once.
- The orchestrator edits both headers at state-sync. Leave them alone; a dated measurement section on either row is welcome.

## What this is

PR 9249 made a refused end's window the end's run: from the end inward to where `f` is decided past the band. Since then `topo` `splitting::classify::edge_roots` reads no window the walk makes as an end's (`geom_brep::curve_face::window_at_an_end` asks for a far end decided outside the span, and a run's far end is inside). A recorded stop a few float steps from a shallow crossing now refuses `Escalated`, where the base answered it.

The route is DL5.2's allowance route (`crates/geom-core/README.md`): a reader decides for every candidate in the enclosure, or carries the bound as an allowance. It is not a design fork.
- The run is the end's monotone piece, so it holds at most one root.
- At an end recorded on the plane, that root is therefore the end's meeting.
- The reading is sound once the run is carried as the meeting's allowance.
- The base's silent losses (29 and 52 at ε 1e-12 and 2e-13, measured by 9249's review) came from reading the end's meeting as a point. Reading the end at all was not the error.

PR 9241's `Meeting::End(t, run, arc)` carries both facts, each set at one site per arm of `walk.rs` `near_end`:
- the run, 9249's;
- the arc, the reach the meeting stands for (`Bracket::reach`, `on_surface::reach_of`).

## The final state

1. **One function answers "is this window, or this meeting, the end's, and with what allowance".** It reads the end's meeting as 9241's end carries it, the run and the arc.
   - Its home is where both crates can call it. Today three readers hold three rules (the riding row names them):
     - `window_at_an_end`;
     - the gate in `region::landings` that 9249 added;
     - `carrier_distance::departure`.
   - Each calls it, or says at its own site why its question differs.
2. **`edge_roots` answers a recorded end's meeting with the run as its allowance.** Each reader of that answer decides for every candidate in the run, or refuses typed. Name every reader of `EdgeRoots` and say what each does with the allowance.
3. **No point meeting comes back.** Every end meeting that leaves the function carries its allowance. A reader that cannot take one refuses typed; it does not read the end at a point.

**Done when** (the row's own words, kept):
- the row PR 9249 pins as a refusal (`edge_roots` at a recorded stop near a shallow crossing, ε 1e-9) reads the end's meeting with its run carried;
- a mutant that drops the allowance (a point meeting) reds a row whose root is past the band inside the span, at ε 1e-12.

Also pin the other two readers' agreement with the one function, each by a row a dropped call turns red.

## Measure first

Check each of these against the tree before building on it. If one is false, STOP and report it.
1. The 9249 refusal row is red as the row says when its assertion is flipped to an answer, and the window is a run whose far end is inside the span.
2. `window_at_an_end`'s composite arm is gone (9249 deleted it), and its other arms still decide something a row reaches.
3. `departure` and `landings`' gate still read the same run differently, as the riding row says.

**Stop and report, rather than build,** if either of these holds:
- the one function cannot serve all three readers without one of them losing a reading it has today;
- answering with an allowance needs a type change outside `topo` and `geom-brep`'s `curve_face`.

## Coupled lanes

- **PR 9241** (`scalar/a-kept-crossing-is-placed-with-its-reach`) is your base. Its last fix pass touches `walk.rs` `near_end` docs, `on_surface.rs` `reach_of` and `region.rs`, and may move again before it lands. Merge it in.
- **PR 9245** (`scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own`) works on `topo` pcurves and trim, not on this ground.

**Review tier.** DUAL, letter M, sequential (`docs/SECOND-REVIEWER-PROTOCOL.md`). Nothing here changes how you work; it is logged before the draw.
