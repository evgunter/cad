# Unit brief: a leg's section side of a searched crossing is read at every candidate

- **Branch** `scalar/a-legs-section-side-reads-every-candidate`. Its base is PR 9147's head `4c9c76dfddd8e5600e7020c5236ff764ce374d35` (`scalar/the-composite-states-its-enclosure`, the ring composite states a bracket that encloses its root), which is under review now and not yet merged.
  - This unit is stacked on 9147: merge that branch in whenever it moves, and merge main once 9147 lands.
  - Open the PR against main. Put "stacked on PR 9147; merges after it" as the first line of its body.
- **Row** `work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md`, whole, including its 2026-12-04 correction.
- **Ratified text** `crates/geom-core/README.md` DL5.2, as ruled on `[ev]` PR 8145: a searched crossing's check encloses the root, and a reader decides for every candidate the door could store, or refuses.
- **What 9147 hands a reader** (its PR body, "What a composite crossing hands its readers now"; read it in full):
  - A ring composite's crossing is `Place::Proposed(Proposal)` with `Held::Composite(Bracket)`. The door stores no parameter outside `[lo, hi]`.
  - `Place::decide_each` gives `Each::Every`: the reading at each scalar of the bracket, which is one or two at f64. At Interval, overlapping ends are read at both, and ordered ends are halved up to four scalars, past which it is `Each::Stretch`.
  - On main before 9147, a composite crossing was `Each::Stretch` whole. That is why this unit waited.
- **Precedent** topo's `boolean/face_reading.rs` `joined_on_face`, with its `every_candidates_walk`. It reads a joined end's run at every scalar of the bracket through `decide_each`, and refuses `Unsettled::Reach` where the readings differ or where the place is a stretch. Copy its shape.

## What must be true

1. In `crates/geom-brep/src/curve_pair/on_surface.rs`, the `keep` closure of the edge-against-leg reading (the `None => m.place.decide(|_, point| section_at(point))` arm) reads the section's side at every scalar `decide_each` hands it, at the carrier's point there. It keeps or drops the meeting on the answer they share.
2. Readings that differ, or `Each::Stretch`, refuse. The refusal names the reach (`Unsettled::Reach`, as `every_candidates_walk` does), threaded to the callers' `MeetFault` and whatever enumerates `MeetRefusal`'s kinds. A refusal at any one scalar is that refusal.
3. A solved root and a joined end's meeting are read as now.
4. What leaves stays a selection or the value channel, as the closure's comment says: no `T` is held past the read. The `OnEdge::Inside { t: m.place.value() }` and `m.place.point()` hand-ons stay. Say in the PR body whether they still hand on the candidate the door will store.
5. The closure's comment now cites this row as an open gap. Re-word it to what the code does.
6. The `LegOverEdge` arm reads the leg's solved crossing (`m.place.solved()`). Confirm in the PR body that no searched door proposes there, or treat it the same way.

## Rows, and what to measure

- **A row whose bracket ends stand on two sides of the section bound.** At Interval the bracket spans its members' spread (up to about 1.2 bands on 9147's fixtures), so a spline edge crossing a leg's plane shallowly, with its root within that spread of the section's bound, can be built to refuse. At f64 the bracket is one float step: show either a fixture whose two adjacent scalars read differently, or why none can be built.
- **A mutant that reads only one end** (the old candidate-alone read) must go red on that row.
- **A row where the ends agree**: the meeting is kept or dropped as before, at f64, Interval and `Dual64`. A dual reads on its value channel (DL1): its answer is its base build's.
- **Measure what moved.** Run `geom-brep`, `topo` and `sweep`, plus the python suite if a body reaches this reader. Name each row whose answer moved, and give a count over bodies that now refuse.

## Coupled, and shared ground

- `on_surface.rs` is in the territory of the cpair, onecopy and planar programs (`work.py territory`). Open PRs 9159 (`conic/anchor`), 9139 (`conic/maps`) and 9104 (`boxfinish/two-doors`) edit the file, but none touches `keep`. Keep the change inside the closure and the refusal's plumbing, and log the territory crossing in the PR body.
- 9147 is under a concurrent pair review now. If its fix pass changes `decide_each`, `Each` or `Held::Composite`, merge it in and follow. If it changes the semantics this brief relies on, stop and report.
