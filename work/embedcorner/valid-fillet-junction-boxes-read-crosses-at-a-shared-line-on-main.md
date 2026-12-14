---
id: valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main
kind: issue
title: The verdict door reads Crosses at d below 3e-15 on valid bodies (the fillet line-arc junction boxes, row 3's six plane pairs), where main of 12-10 refused them Uncertified
status: parked
opened: 2026-12-12
priority: P1
cost: M
branch: embedcorner/crosses-trace
blocked_on: [the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs, the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band]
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
