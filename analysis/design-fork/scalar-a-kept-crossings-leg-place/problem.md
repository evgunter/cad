# Problem: where a kept crossing stands along a region path's leg (SCALAR design fork)

Read `docs/prompts/designer.md` in full first; it binds you. Your deliverable is a recommendation with its argument, in that prompt's two sections (`## For Ev`, `## For the orchestrator`), at most 150 lines.

## The code
A read-only checkout is at `/root/.local/share/cad-work/scalar-fork-leg-code` (detached at `7a3fd5cdae8`, PR 9176's head). PR 9176 is stacked on PR 9147 (merged in at `ad27299cd`); neither is on main yet. Do not edit, commit or push there. If you must build or run a probe, copy what you need elsewhere or use your own `CARGO_TARGET_DIR` under `/root/.local/share/cad-work/scalar-fork-leg-<your label>-target`, and wrap cargo in `local-scripts/with-build-slot.sh`.

## What is happening
A region path (`crates/topo/src/region.rs`) is walked along legs: a cylinder's ruling, an aimed path's first leg that ends at its corner (`read_path`), a cone's ruling back toward its apex. Spline edges cross those legs. Where the crossing is searched, the ring composite door (`crates/geom-brep/src/curve_face/composite/`, PR 9147) states it as a `Place`: a proposal and the enclosure its search proved.
- At `f64` the enclosure is one of two things. A steep crossing gets a bracket of two adjacent scalars. A shallow one gets a bracket whose ends are residual signs decided past the band, about `2Kε ÷ sine` long.
- At `Interval` it is a few-ulp point enclosure.
- DL5.2 and DL5.3 (`crates/geom-core/README.md`) govern what a reader may do with it. A question about the crossing is decided over the place (`Place::decide_each`, `Each`), and what comes back is a selection, never a `T`.

PR 9176 made `OnSurface::meet` (`crates/geom-brep/src/curve_pair/on_surface.rs`, `keep`, `every_candidates_side`) read a searched crossing's section side at every scalar its place holds. It keeps the meeting only where every scalar agrees.

Downstream, in `region.rs`:
- `landings` hands each kept meeting on at its candidate's point (`CoMeeting::point`, the value channel).
- `offer` places it along the leg (`values.place(y, D::AT, band)`).
- `Leg::place` reads `Leg::short_of_end` against a bounded leg's end, and `off_leg` drops an unsided meeting past the end.
- `Crossings::push` orders a path's crossings by these places.

Each of these reads the candidate alone.

**Measured** (2026-12-14, at this checkout). A steep straight spline over the parameter range `[10⁹, 10⁹ + 1]` crosses a cylinder ruling's plane. Its root is `3e-10` past a scalar, so the door proposes that scalar and brackets the crossing with the next one, `2⁻²³` on, which is `2.4e-7` along `x` and `z`. Both scalars stand on the ruling's own half, so the meeting is kept with its side.

The ruling leg from `z = 0.3` was given a closed end `1.2e-7` past the candidate's place along it:
- `landings` returned one landing, at the candidate;
- the leg placed the candidate at `0.5`, short of the end;
- it placed the bracket's other scalar `None`, past the end.

So two scalars the door could equally have stored disagree about whether the path crosses the edge before its corner, and the reader answers the candidate's.

A ruling with no end (a cylinder's own rulings) has only its start, which the boundary pre-pass is argued to protect.

## What needs deciding
How a region path decides a kept crossing's place along a leg, so that its answer holds for the crossing the door enclosed and not only for the candidate. That covers whether the crossing stands short of the leg's end or past it, and the order of two crossings along one leg. Decide, too:
- at which layer that question is asked and answered;
- what the place along a leg, and the order of two crossings, mean when a crossing's enclosure is long (shallow) or straddles an end;
- what the reader does where the enclosure does not decide.

Question the framing (designer.md §1) before you design: the issue is evidence about a part of the code, not the edge of what may change.

## Where else to look
- PR 9176's body (`gh api repos/evgunter/cad/pulls/9176 --jq .body`).
- Its unit row, `work/scalar/a-legs-section-side-of-a-searched-crossing-is-read-at-the-candidate-alone.md`, at the checkout.
- PR 9147's body: the composite, and the steep and shallow brackets.
- `[ev]` PR 9181: the pose, and DL5.2 at `f64`.
- Other readers of a crossing's place, for the class: `face_reading.rs`, `carrier_distance.rs` `departure`, and `joined_on_face`.

Do not read:
- other designers' directories under `/root/.local/share/cad-work/scalar-fork-leg-r1/`;
- any branch under `analysis/`;
- the item file `work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`, which carries a lane's sketch of fixes; this statement gives you its facts.

## Deliver
Write your report to `/root/.local/share/cad-work/scalar-fork-leg-r1/<your label>/report.md`. Then reply with its `## For Ev` section's first paragraph. Do not name your model in the report.
