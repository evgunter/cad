---
id: two-walls-tangent-at-a-vertex-alone-read-crosses-by-distance-beside-the-vertex
kind: issue
title: Two faces tangent at a vertex they share alone are read by distance in cells beside the vertex, so a valid body reads Crosses(Coincidence) within the band of the vertex
status: closed
closed: 2026-12-17
pr: 9557
branch: embedchart/vertex-alone
opened: 2026-12-17
priority: P1
cost: M
refs: [two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order]
---

## Finding

Found by `embedchart/p2-triage` (2026-12-17) while re-measuring
`two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order`.

`sweep::all sheets_part_on_slanted_rims::rims_crossing_on_tangent_walls_build_every_op`
(`crates/sweep/tests/sheets_part_on_slanted_rims.rs:179`) builds each op on
an inner rod (radius 1 about `(1, 0)`) and an outer rod (radius 2 about the
origin). The two walls are tangent inside one another along the ruling
`x = 2, y = 0`, and the cut rims cross at `V = (2, 0, 0)`. For each
`(t_a, t_b)` the test holds `B − A` to tiers 1–3′ and to its closed volume
(`builds_at_its_closed_form`, `:120`).

Asked through the census door, `B − A` reads `Crosses(Coincidence)` at
every one of the 9 tilts (`f64`, ε at `Tol::witness`). That is a wrong
verdict on a valid body.

| tilts | faces | station distance from `V` | reported distance |
|---|---|---|---|
| (0, 0.3) | `2v3` (A's cap) × `4v1` (B's wall) | 3.05e-5 | 1.9e-15 |
| (0, 1) | `3v1` (B's wall) × `8v15` (A's wall) | 4.79e-5 | 5.74e-10 |
| (0.2, 0.5) | `4v1` × `6v7` (B's wall × A's wall) | 4.93e-5 | 5.74e-10 |
| (−0.3, 0.6) | `2v3` × `4v1` | 3.19e-5 | 1.8e-15 |
| (0.45, 0.5) | `2v3` × `4v1` | 6.56e-5 | 1.8e-15 |
| (0, −0.5), (0.3, −0.4), (0.5, 0.2), (0.5, 0.45) | `4v1` (B's wall) × `9v1` (A's cap) | 3.05e-5 to 3.8e-5 | 1.8e-15 to 2.1e-15 |

In every case:

- **The two faces share exactly one vertex, `V`.** They share no edge,
  and the op records no contact (`ContactRecords { rows: [] }`).
- **The two stations are 3.0e-5 to 6.6e-5 from `V`**, and they do not
  hold it.
- **They are apart.** The two walls are tangent along the ruling and
  coexist only beside `V`. There their gap is `y²/4` at offset `y` from
  the ruling: at `y = 4.79e-5` that is 5.74e-10, which is the reported
  distance. A wall-against-cap station lies on the cap's carrier just
  past the cap's trim. At `y = 3.05e-5`, A's inner arc is at
  `x = 2 − 4.66e-10` and B's wall at `x = 2 − 2.33e-10`.

So the faces are within the band of each other from `V` out to about
`√(4ε)` ≈ 6e-5, and apart past it.

**Why the verdict is false.** DESIGN's injectivity text says that beside
what two faces share, they are within the band of each other whatever
their angle, so the question cannot ask for distance there
(`docs/DESIGN.md:1030`, `[topology.census]`). Its census clause says the
same: "That neighbourhood is not a coincidence" (`docs/DESIGN.md:1239`).
The question asks instead that an unshared edge meeting what they share
leave the band of the other face. Here every such edge does, about 6e-5
from `V`.

## Where it is read

`Sweep`'s touching rule (`crates/topo/src/clearance.rs:2803`–`2848`) routes
a cell pair that distance has not cleared to the local certificate in two
cases only:

- its cells hold the shared cell (`Near::of`, `:2823`);
- the faces share an edge (`sh.shares_edge()`, `:2827`, "Distance only
  clears beside a shared edge").

Two faces that share a vertex alone take neither route. A pair of cells
beside `V` that do not hold it is read by distance. Where the faces meet
at an angle, the band beside `V` is about `ε / sin θ` wide and the walk
rarely sees it. Where they are tangent, the band reaches out `√(Kε·r)`.
The verifier then finds two stations within ε and answers
`Crossing::Coincidence` (`:7951`).

The `A ∪ B` bodies at the same tilts refuse instead: `Budget(Depth 40)` on
8 tilts, and `Departure` at `10v1` on one. That is the second-order
refusal of the sibling row
`two-rims-tangent-at-a-vertex-alone-are-split-to-the-depth-floor-not-refused-second-order`.
`B − A` reaches a distance-read cell pair first.

## When it started

Not this week's corner work. The same test through the same door on main
`ef40c0e3a2` (the parent of PR 9408's merge, branch
`embedchart/p2-triage-crosses-before` `fc33a6a6fe`) gives the same 9
`Crosses`, with the same faces and stations. The sibling row's account on
2026-12-07 (main `55ffcb561e`) reported 18 refused and no `Crosses`.
Whether that door differed or the tree did was not bisected.

## Evidence

- The probe `sheets_part_on_slanted_rims::p2triage_probe_slanted_rims_crossings`
  on `embedchart/p2-triage-measure` `6e163d9860`. It prints every op's
  verdict and, for each coincidence, the 3D points, both faces'
  vertices, the shared vertices and the contact records. Dev
  opt-level 1.
- The census door: `TMP_GATE` from `embedchart/run-junction-measure-final`
  `a9195069a8` (clearance.rs and validate.rs only).
- The test passes today. It asserts nothing about the injectivity verdict,
  so no row is red.

## What a fix needs

These are candidates, not weighed. The site is EMBEDWALK's
(`clearance.rs`).

- Route a pair of faces that share a vertex alone, and that distance has
  not cleared beside it, to the certificate. That is what the shared-edge
  case does, and it would refuse there rather than answer a coincidence.
- Or decline a coincidence whose stations lie within the band of a cell
  the two faces share.

Either way the verdict becomes a refusal, the sibling row's
second-order one, until a reading parts tangent walls at a vertex
alone. A red row first: `B − A` at one tilt, asserting that the door does
not answer `Crosses`.

## Closed (2026-12-17, lane `embedchart/vertex-alone`, PR 9557)

The touching rule now routes a pair of two faces that share a vertex
alone, which distance has not cleared, to the certificate, as it routes
a pair of two faces that share an edge
(`crates/topo/src/clearance.rs:2803`–`2850`). Such a pair is read near
the faces' shared vertices (`Shared::as_near`,
`crates/topo/src/injective.rs:1163`). No strip is grown to a vertex, so
the pair is asked on its own cells. That is the candidate "route a
pair … to the certificate", and it is the ratified reading: between
cells of two faces that meet, distance only clears
(`docs/DESIGN.md:1063`–`1064`).

Measured through the census door of `a9195069a8` on
`embedchart/vertex-alone-measure`, dev opt-level 1, `f64`, with
`TMP_NOROUTE` restoring main's route in the same binary. The route
switched off reproduces main's probe output line for line.

- `rims_crossing_on_tangent_walls_build_every_op`: every `B − A` reads
  `Refused(Uncertified { Vertex(V), Departure })` at all 9 tilts, where
  it read `Crosses(Coincidence)`. `A ∪ B` moves from `Budget(Depth 40)`
  to the same typed refusal at `V` on 8 tilts, and is unchanged on the
  ninth. `A − B` and `A ∩ B` stay `Embedded`. No tilt reads `Crosses`.
- Rows: `clearance::vertex_alone_rows` (the verifier is never offered a
  pair of cells beside a vertex two faces share alone, red before; the
  slotted pyramid stays certified at half-widths down to `1e-7`) and
  `sweep::all sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses`
  (red before at all 9 tilts).

Re-pinned: three flaps through a face at a vertex they share alone
(`sweep::all self_intersection_proves_injectivity::a_flap_through_*`)
were `Violated`, found by distance beside the vertex. Routed, they are
`Crossed(SideChange)`, shown by the certificate's split. Both are a
crossing, and the rows now hold either.

The cost: a pinch between two faces that share vertices alone also
moves from `Crosses` to a spent pair budget. That is 42 asks of the
cylinder through a tangent hole, 2 of the brick holdings rows and the
slit keel's solid. The keel's row went from 0.2 s to 36.9 s and joined
the slow set. Filed
P2 `two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget`.
