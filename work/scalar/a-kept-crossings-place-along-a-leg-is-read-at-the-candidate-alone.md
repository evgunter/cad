---
id: a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone
kind: unit
title: A kept spline crossing's place along a region leg is read at its candidate alone, and its candidates can straddle the leg's end
status: closed
opened: 2026-12-14
priority: P1
parent: a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone
closed: 2026-12-14
cost: H
pr: 9241
branch: scalar/a-kept-crossing-is-placed-with-its-reach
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

*2026-12-14, the measurement corrected.* Re-measured on PR 9176's head `7a3fd5cd` (`far_spline(7, 1e-3)` on the ruling from `z = 0.3`, `crates/topo/src/ruled_region_rows.rs`). The composite's bracket is `(1000000000.3499999, 1000000000.35)`, its arc `3.37e-7` m. At the candidate the edge stands `−6.0e-10` off the ruling's plane `y = 0`, in the band's zero; at the bracket's other scalar `+2.38e-7`, 238 zero bands off. So the storing door's check (`NurbsLane::admit_stored` → `decide_admit`, its `on_residual`, `crates/geom-brep/src/certify.rs`) refuses the other scalar, and "two candidates the door could store" above is false on this fixture: the door could store the candidate alone. The model's root stands `3e-10` of parameter past the candidate, about `8.5e-10` m along the edge, so "short of the end" at a corner `1.2e-7` on is the model's answer, not a wrong one. The edge also moves across the ruling (in `x` and `y`), not along it (`z`), so neither scalar's place along the leg differs from the other's.

What stands is the type: `CoMeeting` carried the candidate's point alone, so every reader after `OnSurface::meet` read the candidate by construction, and a shallow `f64` bracket (`2.0e-5` m at a sine of `10⁻³`, measured on `straight_spline(7, 0.0, 0.3, 1e-3)`) reaches far along a leg once the section side reads it with its reach. The unit carrying this row makes the point and its reach one value and reads every leg question at both bounds of it.

## Closed

Closed 2026-12-14 by PR 9241 (`scalar/a-kept-crossing-is-placed-with-its-reach`). A dual review (concurrent pair) and a delta re-read by both reviewers, then a second fix pass that the orchestrator read.

- `CoMeeting` holds the point and its reach as one value. Every leg question (the start, a closed corner, an open apex, `off_leg`, the in-band window) reads both bounds through one signed door. A place along a circle leg is an interval, and a whole turn's place spreads both ways round its start.
- The section side reads with the reach. A straddle is `RayFault::InBand`, and crossings are ordered on spans by the larger side of each.
- An end meeting carries the run and the arc it stands for, set at one site per arm of the walk's `near_end` (`Meeting::End(t, run, arc)`). A joined end's reach is the carrier's length over its run.

Left, each on its own row:
- `CrossingUnread`'s class, where a band moves it but it is filed blocked: `a-kept-crossings-reach-leaves-crossing-unread-blocked` (P2).
- The walk's unclosed-steep and stretch end arms, and a joined end over several roots, which no row reaches: `the-walks-unclosed-and-stretch-end-arms-have-no-row` (P3).
- The recorded end's reading, which this row's close unparks: `a-recorded-ends-shallow-meeting-refuses-since-its-window-became-a-run` (P1, dispatched).
