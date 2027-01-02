---
id: valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main
kind: issue
title: The verdict door reads Crosses at d below 3e-15 on valid bodies (the fillet line-arc junction boxes, row 3's six plane pairs), where main of 12-10 refused them Uncertified
status: closed
opened: 2026-12-12
priority: P1
cost: M
branch: embedcorner/line-arc-tangent
closed: 2026-12-28
pr: 11495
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

## Traced (2026-12-12, lane `embedcorner/crosses-trace`)

The full section is on `embedcorner/crosses-trace` (`a2b0a7197e`); that branch's probe commits are MEASUREMENT ONLY.

- **Counts.** Main plus the instrument reads, as Embedded / Crosses / Departure / Budget:
  - at rest: 316 / 12 / 12 / 12;
  - turned: 316 / 12 / 14 / 10;
  - inflection: 350 / 40 / 64 / 0.

  The inflection ruling's 40 `Crosses` are 20 Plane/Plane (d from 0 to 2.7e-15) and 20 Plane/Cylinder at `6v1` (d = 2.276e-10). Every `Crosses` comes from the walk probe (`Bound::pair`, reading below undecided, `probe_here`). Each is the child of a touching split at pair depth 55–62, and the door's verifier confirms it.
- **Not live, so re-banded P0 → P1.** Main's `AtRestBody::validate` does not ask the door. The only caller of `embedded` is `shell::cavity_embedded` (Interval and Sym). Boolean, sweep, fillet and finish never ask it, and all three tests pass on main. It is a wrong verdict that the first gate to ask will return.
- **The bisect.** Over the 36 crate-touching first-parent merges in `2ec87308a4..main`, PR 8930 (EMBEDCONE, `embedcone/cell-floor`, merge `c0cad4b55b`) turns it. That PR moves the depth floor from the pair to the cell (`Uncut::Floor` by the cell's own area). Before it, these touching pairs hit pair depth 40 and refused `Uncertified { Departure }`. Now they split on.
  - PRs 8991 and 8948 are not the cause.
- **The mechanism** (logged at `4v1/6v3`, depth 56):
  - `6v3`'s cell holds the shared edge and its vertex `20v1`. `4v1`'s cell is 1.8e-5 past `20v1` along its line edge.
  - `Local` decides that ball clear of `20v1` at first order, so `Near::of` is empty, and the pair leaves the touching path for the distance path.
  - Its two boundary stations evaluate to one point (d = 0), and a decided Zero reads `Crosses`.
  - The cause: the line and the tangent arc part only as s²/2r, 8.4e-10 at s = 1.8e-5. That is inside the band. A first-order "clear of the shared cell" stands in for "parted from the partner face by more than the band".
  - Plane/Cylinder is the same arm at `6v1`'s tangent junction.

## Where its fix lives

DESIGN's three distances (`docs/DESIGN.md` near line 1020, "the rest of an edge that meets what they share … is followed from each of its ends on what they share to where it first leaves the band of the other face") already prescribe what is missing here. It is ratified and unbuilt. It is EMBED's unit `the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs` (PR 8408, `embed/near-run`, open), and this row is parked on it. Once it lands, re-run the three tests with the instrument; close this row if no `Crosses` is left.

EMBED's `embed/corner-order-up` takes the 44 Plane/Plane `Crosses` to `Embedded` (designer A's measurement). That removes this route, not the cause.

## Evidence: eight of the Plane/Cylinder `Crosses` were the wedge-0 end vertex's asks (EMBEDSMOOTH lane `embedsmooth/wedge-end`, 2026-12-13)

Re-measured on main `ff5ac60ca9` with this row's instrument, locally. The inflection ruling reads 350 / 40 / 64 / 0, as above.

Eight of the 20 Plane/Cylinder `Crosses` at `6v1` are the asks that `work/embedsmooth/at-a-wedge-0-rulings-end-vertex-the-second-order-arm-reads-undecided-at-every-depth.md` named, which refused `SecondOrder` at the `End` ruling's vertex `25v1` on 12-10. Since PR 8900 the end vertex is read apart: the two-face asks `5v3`/`6v1` and `1v3`/`6v1` read `Embedded`. That row is closed.

So these eight now end only on this row's ground: `6v1` against `14v5`, `12v3` or `10v5`, d = 2.276e-10.

## A third body: `join2_r1` (2026-12-13, EMBEDCORNER lane corner-unshared)

`sweep` `join2_r1_probes::unions_through_ring_vertices_and_like_far_ends_build_sound` reads `Crosses` at d = 1.16e-13 on `9v1/10v1` (Plane/Cylinder). That is two asks, on a body the test builds SOUND.

- **Where.** EMBED's `embed/corner-order-up` (`42d8d1c18d`) and PR 9076's head stacked on it, alike. Measured locally with EMBEDWALK's gate log cherry-picked on (MEASUREMENT ONLY, default ε); the PR's review re-ran it and got the same.
- **What the walk logs at the violation.** On `embedcorner/corner-unshared-probe`, a probe note at `Bound::pair`'s violation (`probe_here` → `offer` below):
  - the pair is at depth 78, past the floor of 40, not fresh;
  - its reading below is `Indeterminate` on the predicate `self_intersection_gap`, the margin's enclosure `[0, 4.78e-6]`.
- **The mechanism.** This is the mechanism traced above: a touching pair split past depth 40 and read on the distance path, where a margin starting at 0 lets the verifier confirm a point. The inflection ruling's 20 Plane/Cylinder asks at `6v1` log the same at depths 62–64 (`self_intersection_gap`, margins `[0, 1.6e-5]` to `[0, 2.5e-5]`).
- **Not traced:** which cells, and that `Near` was empty at that pair. Re-run it with the three tests once the blocker lands.

## Re-measured on main (2026-12-14, EMBEDCORNER lane corner-unshared)

On main `0d6a635923` (EMBED's 9110 and EMBEDCORNER's 9069 and 9076 in), with EMBEDWALK's gate-log instrument (MEASUREMENT ONLY, local, default ε):
- The six Plane/Plane pairs this row was opened for read `Embedded`. Both junction box tests are 352/352.
- `a_box_along_an_inflection_ruling` still reads 20 `Crosses`, all Plane/Cylinder at the cylinder `6v1`: against `9v3`, `10v5`, `12v3` and `14v5` (4 each), `11v3` (2), and `4v3/6v1` (2). Their d moved from ≈ 2.28e-10 to ≈ 5.72e-11.

The same counts are in `a-plane-cell-where-a-line-and-an-arc-leave-a-vertex-tangent-is-presented-by-no-reading-on-the-departure-path`.

## Evidence: the same arm runs the distance walk to the depth floor beside a vertex shared alone (EMBEDWALK lane `curved-traces`, 2026-12-16)

Traced for EMBEDWALK's
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`
(its class 2), on main `3bd6ef169f` with the gate-log instrument and a
per-split tally of the distance path's cells (MEASUREMENT ONLY, probe
branches deleted). Hosted `probe.yml`, `sweep`, slow set: run
49920515548 (the inflection ruling, ε `1e-12`) and 49920484658
(`review_6020_seam_poses`, pose `cbore … t0.2 a0.001`, default ε).
Both refusals are this row's mechanism where no `Crosses` is read.

- **The inflection ruling at `1e-12`.** 454 asks: 394 `Embedded`, 44
  `Departure` at a vertex, 12 `Crosses` and 4 `Budget(Depth)`. The
  `Crosses` are on `6v1` against `4v3`, `9v3`, `10v5`, `11v3`, `12v3`
  and `14v5`, at d = 2.23e-13 to 2.24e-13. The four `Budget(Depth)` are
  on `6v1/14v5` and `6v1/10v5`, the same pairs in other asks. Those
  faces share the vertex `25v1` alone. The floor's cells are
  `5e-7`–`1.2e-6` across and `6e-7`–`1.7e-6` from `25v1`. One cell's box
  holds `25v1` and its partner's ball is clear of it, so `Near::of` is
  empty and the pair is asked by distance. Its boxes' separation reads
  `[0, …]` or `[5.8e-13, …]`, under Kε = `1e-11`, from depth 73 to
  the floor at 80. With `R = 0.2`, `s²/2R` is in band out to
  `s ≈ 2e-6`, which holds every floor cell.
- **The 6020 counterbore pose at the default ε.** 4 `Budget(Depth)`
  of 72 asks, on the counterbore floor `4v1` (the plane `y = 0.6`)
  against the bore wall `9v1` (`r = 0.3`), and the mirror `1v13/4v1`.
  The split leaves each face meeting the rim circle at the cut's point
  `P` (`9v3`) alone: the floor beyond the cut's trace, which is the
  rim's tangent line at `P`, and the wall below the cut's section,
  which touches the rim at `P`. They share `P` and no edge. At `s` from
  `P` the floor stands `s²/2r` outside the wall's radius, and the wall's
  top stands `(s²/2r)·tan 0.2` under the floor. So the gap is about
  `1.7·s²`, in band (`1e-8`) out to `s ≈ 7.7e-5`. The floor's cells are
  `1.1e-6`–`2.3e-6` across, at 6.9e-5 from `P` (gap about `8e-9`), on
  the distance path from pair depth 50 to the floor at 79. Their boxes'
  separation reads `[0, …]` at every depth.

So a pair beside a vertex shared alone, whose faces leave it tangent,
is routed to distance once its balls clear the vertex at the band, and
stays within the band far past that. The distance path then reads a
`Zero` as `Crosses` where a probe point lands inside the zero band,
and otherwise halves to the floor. This row's "where its fix lives"
covers both: the three distances follow each edge from the shared
vertex to where it leaves the band. The umbrella points here for its
class 2.

## The re-run this row asks for (2026-12-20, EMBED orchestrator)

PR 8408 landed (`a2e32723fa`). Its successor unit's lane re-ran the three tests with `embedwalk/budget-remeasure-instrument`, f64, on main `b7d49949f8` and on near-run `0989f6cd3b`, which read identically:
- `a_box_along_the_junction_at_rest`: 352/352 `Embedded`;
- `a_box_along_the_junction_turned`: 352/352 `Embedded`;
- `a_box_along_an_inflection_ruling`: 434 `Embedded` and 20 `Uncertified Departure` at `6v1`.

No `Crosses` is left at ε 1e-9 or 1e-12. By the paragraph above, that is this row's close condition; closing it is EMBEDCORNER's call. It still names the rest-of-an-edge unit.

## Open again (2026-12-24, EMBED orchestrator)

The unit this row still named has landed (PR 10220). By the re-run above its
close condition was met before that: no `Crosses` is left. It is open so that
EMBEDCORNER can close it, or say what is left of it.

## Measured on main (2026-12-26, lane `line-arc-tangent`)

Main `2c82a2e543b` with EMBEDWALK's gate-log instrument, on the MEASUREMENT ONLY branches `embedcorner/line-arc-tangent-measure` and `…-measure-least` (head `e16b2255445`), hosted `probe.yml`, f64: run 51923193800 at ε 1e-9 and run 51923195664 at the least ε. Both read the same:

| test | asks | Embedded | Crosses | Departure at an edge | Departure at a vertex | Budget | TangentContact |
|---|---:|---:|---:|---:|---:|---:|---:|
| `a_box_along_the_junction_at_rest` | 352 | 346 | 0 | 0 | 0 | 0 | 6 |
| `a_box_along_the_junction_turned` | 352 | 346 | 0 | 0 | 0 | 0 | 6 |
| `a_box_along_an_inflection_ruling` | 454 | 414 | 0 | 0 | 20 | 0 | 20 |

No `Crosses` is left at either ε, so this row's close condition holds. The 20 at a vertex are this lane's other row's forms 2 and 3. The `TangentContact { failed: NotOneSign }` refusals at shared edges are new since the 12-20 reading, and are filed as `work/embed/the-fillet-junction-boxes-refuse-tangent-contact-not-one-sign-at-shared-edges-on-main.md`.

## Closed (2026-12-28)

PR 11495 merged as `2ff978d5abe`. On main at 2c82a2e the three fillet junction box tests read no `Crosses`, so the
fillet row's close condition already held. The PR adds tier 3's `IntoCorner` fact (Ev's ruling on PR 9070) and the
departure's `into_corner` reader: the inflection ruling's 20 `Departure` asks read `Embedded` (27 s, from 335 s).
A side whose edge has a face on the corner face's own carrier keeps no fact (fitted NURBS edges read a false bend
there). Left open: the Zero-bend reading is Ev's question
(`a-zero-bend-into-a-corner-that-leaves-the-face-at-third-order-keeps-no-fact`); `bend_off` takes a fitted edge's
second derivative as exact, written in the PR body; the pinned 12 pairs against the census door's 20 asks are not
reconciled.
