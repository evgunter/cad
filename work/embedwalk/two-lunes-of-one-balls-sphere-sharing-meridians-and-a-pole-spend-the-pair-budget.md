---
id: two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget
kind: issue
title: Two lunes of one ball's sphere, sharing meridians and a pole, spend the pair budget: their cells overlap on the one carrier, distance reads zero, and no separator parts the two presented sides
status: open
opened: 2026-12-10
priority: P1
---


## Finding

From EMBEDWALK's second residue trace of
`budget-refusals-on-valid-bodies-at-the-merged-gate` (2026-12-11). The
harness is `embedwalk/umbrella-trace-2-probe` (MEASUREMENT ONLY): the
gate's ask logged and passed on main `7a8a776386`, each refused pair
traced (both cells, their regions, the shared set and `Local`s, what
`parted_on_faces` read, the carriers sampled 9 × 9 over the cells, the
support gap of the cells' carrier hulls along the walk's five directions
and along the samples' nearest-points direction), and each departure
split's presentation states. Hosted `probe.yml` runs 48704418242 and
48707744177 (`sweep`, slow set, default ε).

**The bodies.** `sweep` `the_door_reads_seam_regions_as_tier_3_does`:
the union of `lunes_poled(1.0, origin, z)` and
`lunes_poled(0.8, (0.9, 0.3, 0.2), (0, 0.6, 0.8))`, finished, and its
difference. Both tests ask the gate of these valid bodies before they
make the corrupt or over-covered copies they test:
- `a_corrupt_body_does_not_finish_and_the_raw_door_panics_only_where_it_did`:
  `Budget(Pairs)` on Sphere `3v5` / Sphere `6v5` (68 s);
- `an_over_cover_whose_region_encodes_its_side_is_refused_by_the_census`:
  the same, twice, and `Uncertified { Departure }` at a vertex on Sphere
  `1v3` / Sphere `2v1`, twice.

**The pair.** `3v5` and `6v5` are two lunes of one ball's sphere: both
windows are the whole chart, and the carriers sampled over the refused
cells coincide (the same point at the same `(u, v)`, normals 0° apart).
They share three meridian edges and four vertices, the poles among
them. The refusing ask's receipt: 65,526 splits, 48,597 discharged,
18,428 outside, 10,686 certified. Its splits on `3v5` / `6v5`, by
reason:

| exit | splits |
|---|---:|
| departure, both sides presented by a side (`P-side`), no certificate | 18,848 |
| departure, a side at `present_chart`'s `beside_line` fallback (`Local(None)`) | 10,894 |
| distance, lower bound at or below zero, the cells sharing a cell of the carrier | 10,075 |

and the other ball's lunes `1v3` / `2v1` add 9,885 departure and 6,804
distance splits of the same kinds.

**The cell pair at the budget** (depth 39): `3v5`'s cell
`u ∈ [2.63845, 2.64458]`, `v ∈ [−1.56773, −1.56466]`, `Inside`, holding
nothing shared; `6v5`'s cell the same `u` and `v ∈ [−π/2, −1.56466]`,
`Undecided`, holding two of the shared meridians and the pole `7v3`.
The cells overlap on the one carrier, so the box distance is `0` and the
best of the five support directions reads `−9.4e-7`. The faces meet
only at the pole: `6v5`'s part of its cell is the pole and its two
meridians there, which `3v5`'s cell, `3.1e-3` rad off the pole, does
not hold. `parted_on_faces` reads no part of either (both are curved).

On `1v3` / `2v1` the refused cells are the pole's own, both
`Undecided`, both holding the pole `2v1` and two meridians, presented
`P-corner` and `P-side`; the departure arm certifies neither at the
depth floor (`Budget(Depth)` in run 48704418242, `Uncertified` at the
vertex in run 48707744177's other ask).

## Reading

Two faces of one carrier that share a meridian are read as two
carriers. Neither path reads that they are one sphere's disjoint
regions: the distance test cannot part two cells of one carrier that
overlap in its chart, and the departure arm finds no separator between
two sides that continue each other with no fold. A cell that holds its
face only at the pole is read whole.

## Not determined

- Whether reading the pole cell's face part (the pole and its meridians)
  parts the pair on the distance path, as
  `curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`
  would read it.
- Why the union refuses where each ball does not: each finished ball
  (two lunes) is `Embedded` in 0.14 s in the same run, and the union's
  four faces are those lunes cut. Not traced.
