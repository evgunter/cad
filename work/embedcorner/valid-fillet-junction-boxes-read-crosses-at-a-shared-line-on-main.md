---
id: valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main
kind: issue
title: The verdict door reads Crosses at d below 3e-15 on valid bodies (the fillet line-arc junction boxes, row 3's six plane pairs), where main of 12-10 refused them Uncertified
status: dispatched
opened: 2026-12-12
priority: P0
cost: M
branch: embedcorner/crosses-trace
---


## Finding

Measured by designer A of the line–arc junction design fork (2026-12-12), read-only. Nothing was pushed, and the logs were in A's scratchpad.

- **Instrument:** main `61a3c92f1` with EMBEDWALK's gate-log instrument cherry-picked on top (`embedwalk/budget-remeasure-instrument`: `c35a079c5`, `e8fce50e3`, `d134adc17`).
- **What it reads:** `clearance::embedded` reports **`Crosses`** at a distance between 0 and 2.7e-15 on valid bodies:
  - `sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_the_junction_at_rest`: 12 asks;
  - `…::a_box_along_the_junction_turned`: 12 asks;
  - `…::a_box_along_an_inflection_ruling`: 20 asks.
- **Which pairs:** all Plane/Plane, on the six face pairs of `an-arc-leaving-a-shared-lines-end-tangent-into-the-partner-planes-corner-is-parted-by-no-separator` (`6v3/12v5`, `5v1/12v5`, `4v1/12v5`, `3v3/10v3`, `5v3/12v5`, `4v1/6v3`). On main `2ec87308a4` (12-10) the same asks refused `Uncertified { Departure }`.
- **A distance inside the band is reported as a crossing:** a wrong finding about a valid body.
- **A second set:** on the inflection ruling, 20 more asks read `Crosses` at d ≈ 2.28e-10, Plane/Cylinder at the cylinder `6v1`. These are forms 2 and 3 of `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`. They are not traced.
- **Unverified suspects:** PR 8991 (`embedwalk/loft-crosses`, "the verdict door passes over a self pair its face joins within the band", merged 12-12 01:26Z) and PR 8948 (`embedwalk/radial-depth`, merged 12-11).
- **Not yet confirmed:**
  - whether the instrument's hook still asks what main's gate asks;
  - whether any finishing verb on main returns this `Crosses` to a caller (that decides whether it is a live wrong answer, and so P0).

A's stand-in for the second-order line reading (fix 1 of the design fork) turns all 44 Plane/Plane asks `Embedded`. The fix for the wrong verdict itself is the door's, and that comes first.

## Next

A trace lane: bisect between `2ec87308a4` and `61a3c92f1`, find the mechanism, and say who owns the fix.

## Trace (2026-12-12, `embedcorner/crosses-trace`)

Probe branch `embedcorner/crosses-trace`: main `80921d2b7f` + the gate-log instrument (`c35a079c5`, `e8fce50e3`, `d134adc17`) + three MEASUREMENT ONLY commits (a `ROW` label and `CT_ROW` filter in the test file; `ARM`, `LOCAL` and `WITNESS` lines at the walk's violation sites and in `embedded`'s verifier). Not for merge.

**The hook.** On main no finishing verb asks `clearance::embedded`. `AtRestBody::validate` does not ask it, and the instrument adds the ask. Its call is `embedded(&at.geometric(), faces_of_solid, linear_band(tol), Budgets { DEFAULT_MAX_CELL_DEPTH, 65_536 })`. The door, the band and the depth dial are the ones `shell::cavity_embedded` passes; only the pair budget is the instrument's own. So the instrument asks what a gate would ask; it does not replay a gate that main runs.

**Verdict counts** (main + instrument, every ask, debug build):

| test | Embedded | Crosses | Uncertified Departure | Budget Depth |
|---|---|---|---|---|
| `a_box_along_the_junction_at_rest` | 316 | 12 (Plane/Plane) | 12 | 12 |
| `a_box_along_the_junction_turned` | 316 | 12 (Plane/Plane) | 14 | 10 |
| `a_box_along_an_inflection_ruling` | 350 | 40 (20 Plane/Plane, 20 Plane/Cylinder at `6v1`) | 64 | 0 |

Every `Crosses` comes from the same arm, the **walk probe**: `Bound::pair`'s branch where the reading below is undecided and `probe_here` holds. The enclosure is about `[0, 1e-4]`, which the band cannot classify. The pair is `fresh` (the child of a touching split) at pair depth 55–62, and the verifier `embedded` passes it to `Ask::confirms` returns `Ok`. None comes from `settle`. Rows and distances:

- At rest: `(−0.5,1)` y: `6v3/12v5` 1.1e-16; `(−0.5,1)` x: `4v1/12v5` 0; `(0,1.5)` y: `5v1/12v5` 2.5e-16; `(0,1.5)` x: `3v3/10v3` 2.2e-16; `(−0.5,1.5)` y: `5v3/12v5` 1.1e-16; `(−0.5,1.5)` x: `4v1/6v3` 0.
- Turned: the same six pairs, at 4.9e-16 to 2.7e-15.
- Inflection (by row, at rest / turned):
  - Plane/Plane: `11v7/12v3` at `(−0.5,1)`; `5v3/12v3` at `(−0.5,1.5)`; `5v1/8v5` at `(0,1.5)`; `5v1/10v5` at `(0.5,1.5)`; `9v3/10v3` at `(−0.5,0.5)`.
  - Plane/Cylinder at 2.276e-10: `6v1` against `14v5` at `(0,0.5)`, `11v3` or `4v3` at `(0.25,0.75)`, `12v3` at `(0.5,1.5)`, `9v3` at `(0.5,1)`, and `10v5` at `(−0.5,0.5)`.

**Liveness: not live.** Nothing on main returns this `Crosses`:

- The only verb that asks the door is `shell`'s `cavity_embedded`, and only at `Interval` and `Sym` (`CavityGate`).
- `AtRestBody::validate` and the Boolean, sweep and fillet finishes do not ask it.
- `editor-core` reads `topo::clearance`, but never `embedded`.

All three tests pass on main. Each asserts `OK SOUND` on every op in both orders (`holds`), and `a_box_along_an_inflection_ruling` pins no refusal (`|_, _| None`). It is a wrong verdict waiting for the first gate that asks, not a wrong answer returned today.

**Bisect.** It ran over the 36 first-parent merges in `2ec87308a4..main` that touch `crates/{topo,geom,geom-core,sweep,profile}`. The probe rows were at-rest `(−0.5,1.5) x = 1` and inflection `at rest (0.5,1.5)`.

| merge | Plane/Plane | Plane/Cylinder |
|---|---|---|
| `2ec87308a4` | `4v1/6v3`: Uncertified Departure; `5v1/10v5`: Budget Depth | `6v1/12v3`: Uncertified Departure |
| `7a4a2f3e38` (#8913) | as `2ec87308a4` | as `2ec87308a4` |
| `2ff36e5fe9` (#8935) | as `2ec87308a4` | as `2ec87308a4` |
| **`c0cad4b55b` (#8930, `embedcone/cell-floor`)** | `4v1/6v3` Crosses 0; `5v1/10v5` Crosses 0 | `6v1/12v3` Crosses 2.276e-10 |
| `17cbe570a6` (#8959) | Crosses, as main | Crosses, as main |

No first-parent merge lies between `2ff36e5fe9` and `c0cad4b55b` that touches `crates/`. **PR 8991 and PR 8948 are cleared**: both merged after the flip. PR 8991's `Enclosure::joins` reads only one face against its own whole patch (`one_patch`), so it never reaches a pair of two faces.

**The line.** PR 8930 moves the depth floor from the pair to the cell:

- `Walk::split`'s `task.pair.depth >= self.budgets.max_cell_depth` becomes `cut(self.budgets.max_cell_depth)`, which returns `Uncut::Floor` only where a cell is `at_floor` by its own area.
- `probe_here` gains `|| at_floor(..)` for either cell.

Each cell may now be halved 40 times, so a pair's split chain reaches about 80. Before, the touching pairs at these junctions hit pair depth 40 inside the certificate path, and `walk.split`'s `CellBudget::Depth` refused them `Uncertified { arm: Departure }`, the verdict 12-10 read. Now they split on, to pair depth 55–62.

**Mechanism** (logged at `4v1/6v3`, at rest `(−0.5,1.5) x = 1`, depth 56):

- `Shared` is edge `(7, 1)`, `20v1–23v1`, with vertices `20v1` and `23v1`.
- `6v3`'s cell holds the shared edge and `20v1` (`Local { edges: [1, 3], vertices: [20v1] }`).
- `4v1`'s cell is `u ∈ (−0.19998, −0.19995)`, about 1.8e-5 past `20v1` along `4v1`'s edge 5 (`20v1–16v1`). Its ball is decided clear of `20v1` and of the shared edge: `Local { edges: [5] }`.
- So `Near::of` is empty. The pair leaves the touching path, which decides by certificate only, for the distance path, as if the two cells held no common point of M.
- There the enclosure is undecided and the pair is fresh, so the probe offers it.
- The verifier's best stations are `4v1 (−0.1999817, 0.5)` and `6v3 (1.0, −0.8000183)`. Each is the last, boundary-added station of its cell, and the two evaluate to the same point: separation exactly 0.

A separation decided `Zero` answers `Ask::Below { strict: true }` (`Ask::reading`), so it reads as a crossing.

**Why the stations coincide** (inferred from the geometry, not logged): at `20v1` one face's boundary goes on as a line and the other's leaves it as the tangent arc, `r = 0.2`. At `s` past the vertex the two part by `s²/2r`, which is 8.4e-10 at `s = 1.8e-5`. That is below the band's lower end of 1e-9, so a point on the line there counts as on both faces. The faces are within the band of each other there, and the band cannot tell that from the shared vertex.

`Local` decides a ball clear of a vertex at first order: the ball is 1.8e-5 off it, far outside the band. The faces depart at second order, so they are still within the band. The touching test therefore lets go of the pair before the distance can part it. A pair inside the band is reported as a crossing because the door's only guard against a contact at a shared cell is `Near`, and `Near` has already let go. Plane/Cylinder at 2.28e-10 is the same arm and the same merge, at `6v1`'s tangent junction, where the cells are 60–62 deep.

**Owner.** The merge that exposes it is EMBEDCONE's (#8930). The wrong reading is the touching classification: `injective.rs`'s `Local`/`Near`, read by `Bound::pair` in `clearance.rs`. That is a first-order "clear of the shared cell" standing in for "parted from the partner face by more than the band". It is the second-order departure question the line–arc design fork is weighing (fix 1).

The fix is not local and moves verdicts outside these tests: any tangent junction the walk now reaches past pair depth 40. So this lane does not fix it. Two directions are open:

- the door refuses, or keeps on the touching path, a pair whose two faces a `Shared` cell joins, wherever the distance reads `Zero` within the band;
- `Near` reads the departure at second order.

Both are design-shaped. The first is EMBEDWALK's walk, the second EMBEDCORNER's `injective.rs`.
