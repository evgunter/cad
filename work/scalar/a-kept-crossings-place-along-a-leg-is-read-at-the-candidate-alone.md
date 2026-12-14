---
id: a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone
kind: issue
title: A kept spline crossing's place along a region leg is read at its candidate alone, and its candidates can straddle the leg's end
status: open
opened: 2026-12-14
priority: P1
parent: a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone
---


Found by PR 9176's review (its finding 5), a reader the unit's sweep missed. MEASURED 2026-12-14 on PR 9147's F1 head `ad27299cd`, merged into PR 9176.

`crates/topo/src/region.rs`: `landings` hands each kept meeting on at its candidate's point (`CoMeeting::point`, the value channel). Then:
- `offer` places it along the leg with `values.place(y, D::AT, band)`;
- `Leg::place` reads `Leg::short_of_end` against a bounded leg's end;
- `off_leg` drops an unsided meeting past the leg's end.

Each reads the candidate's point alone. `OnSurface::meet` now keeps a searched crossing only where every candidate reads the same section side, but whether every candidate stands short of the leg's end is not asked. The crossings of a path are also ordered by these places (`Crossings::push`).

**The measurement.** A steep straight spline over `[10⁹, 10⁹ + 1]` crosses a cylinder ruling's plane with its root `3e-10` past a scalar of the parameter. So the door proposes that scalar and brackets the crossing with the next one, `2⁻²³` on, which is `2.4e-7` along `x` and `z`. Both scalars stand on the ruling's own half, so the meeting is kept sided. The ruling leg from `z = 0.3` was given a closed end at `1.2e-7` past the candidate's place along it:
- `landings` returned one landing, at the candidate;
- the leg placed the candidate at `0.5`, short of the end;
- it placed the bracket's other scalar `None`, past the end.

So whether the path crosses the edge before its corner differs between two candidates the door could store, and the reader answers the candidate's. A ruling with no end (a cylinder's own rulings) has only its start, which the review argued the boundary pre-pass protects; an aimed path's first leg ends at its corner (`read_path`), and a cone's ruling back toward its apex ends there.

**Why it was not fixed in PR 9176.** The fix is a design fork, so it is reported to the orchestrator:
- Reading the leg's place at every candidate needs the candidates' points, and `Place::decide_each` hands out only a `Selection` (DL5.3), so `CoMeeting` cannot carry them.
- One shape is a second decision handed into `meet` and read inside the same `decide_each`, for example a leg-place closure answering `Result<Option<bool>, Indeterminate>`. That puts a topo leg's question into geom-brep's reader.
- The other is to hand the `Place` itself on through `CoMeeting`, against `keep`'s rule that what leaves is a selection or the value channel.
- The order of two crossings along a leg is a pairwise question that neither shape answers.
