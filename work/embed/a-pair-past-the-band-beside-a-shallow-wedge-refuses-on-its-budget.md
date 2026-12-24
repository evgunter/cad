---
id: a-pair-past-the-band-beside-a-shallow-wedge-refuses-on-its-budget
kind: issue
title: a pair that parts past the band beside a shallow wedge refuses on its budget
status: open
opened: 2026-11-24
priority: P2
cost: M
---

Two valid shapes whose faces part by more than the band at their far
side are refused by the embedding question with
`Refused(Budget { Depth 40 })`, at PR 7666's head (`273f765de5`,
ε = 1e-9, K = 10). Tier 3 and the census pass both.

- **Two faces sharing only a vertex.** A probe body (branch
  `embed/run-probe`, `crates/topo/src/run_probe_embed.rs`, the taper
  body at a = 1e-3, commit `76c60cd198`): a face T whose edge leaves the
  plate P at their one shared vertex at about 5e-8 rad, so the two stay
  within ε of each other for about 20 mm and stand five bands apart at
  the far end. `embedded` on {T, P}: `Refused(Budget{Depth 40, a: T,
  b: P})`; the whole body refuses the same way. It is the vertex-shared
  analogue of the nine-contact body's sector sliver, which shares an
  EDGE and is certified.
- **Two faces sharing an edge.** A reviewer's neighbour of the sector
  sliver (PR 7666's first review, probe `review_probe_sliver_neighbours`):
  10 m long with 20ε between the faces at the far end, where the
  reading is about two bands: `Refused(Budget Depth 40)` at faces 8v7
  and 9v3. The same sliver at 500ε is certified.

In both the reading that would certify is past the band, and the walk
runs out of depth before it is taken: a cell clear of the shared cell
is read by distance, and beside a shallow wedge those cells stay inside
the band for a long way. Not measured: which cells the walk spends its
depth on in each, and whether one cause covers both (a vertex shared
alone keeps its own run; the edge case may be the walk's order alone).

P2: no kernel verb builds either shape today (both were assembled by
hand), and the verdict is a refusal, not a wrong `Embedded`; it matters
as soon as the lever beside a shared cell changes (`[ev]` PR 7673),
since both designers there expect the 20ε sliver to certify.

## Measured (embed/wedge-clears, 2026-12-05)

**The edge case is fixed by that unit.** Its cause: the walk halves the
narrower face at its chart middle; the half off the shared edge was
read by distance, which never clears it (the faces are within the
band there), so the walk ran to the depth floor. Between faces that
share an edge distance now only clears, and a pair it does not clear
is asked on the strip to the edge (`injective::strip`). The sliver's
`∩` 19.9ε, 20ε and 25ε deep is `Embedded` in every pose that builds at
both scalars
(`contact9_side_codes::a_sector_sliver_two_bands_deep_is_certified_in_every_pose_that_builds`).

**The vertex case: routing vertex-only pairs is measured to certify the
pair, and is held back.** The taper B1t (a = 1e-3, probe of
`76c60cd198`, made generic and posed in nine poses; all build), at
`f64` and `Interval`:

| | {T, P} | whole body |
|---|---|---|
| main | `Budget { Depth 40 }` on T × P, 18 of 18 (41 splits) | refused 18 of 18 |
| vertex-only pairs routed | `Embedded`, 18 of 18 (3 splits) | `Embedded` in 4 poses (z 0, z 0.3, y 2.0, (2,−3,1) 2.5), both scalars; `Uncertified { Departure }` on S × end0 at P0 in the other 5 |
| routed, and the strip grown to the vertex | identical receipts in all 18 rows | identical |

T × P is certified by routing alone: T's routed far cells read the
plane P by value past the band. The strip to a vertex adds nothing and
is not built. Routing is held back because it takes the witness from
the three `a_flap_through_…` rows (they read `Uncertified` where main
reads `Crosses`) while the body still refuses in five poses, on
another pair: S × end0, a 1e-3 rad corner of S presented `Err(Local)`
to the depth floor, refused on main in every pose
(`work/embedcorner/an-acute-plane-corner-beside-a-face-sharing-only-its-vertex-is-read-local-to-the-depth-floor.md`).
This row stays open for the vertex case: it closes when the taper is
`Embedded` in every pose, which needs that corner read and then the
vertex routing.

## 2026-12-23: an edge case with no length in the certificate (fix pass on PRs 8537 and 8634)

Evidence for the edge case, which is not closed for every shape. The
body is `no_lever::the_lid`
(`crates/topo/src/near_run_bodies/no_lever.rs`) at `phi` of five bands,
clear by 2.2 bands: `S` leaves the plate `P` about an edge one long and
turns 175° at each of its ends. As built, `f64`, default ε, the pair
`S`, `P` alone:

| `P`'s corner at each end of the edge | pair budget | read |
|---|---|---|
| 176° (the row's) | 4,096 | `Embedded`, 64 splits |
| 177.5° | 4,096 | `Embedded`, 57 splits |
| 180°, the two edges in line | 8,192 | `Budget(Pairs)`, 8,189 splits |
| 190° | 8,192 | `Budget(Pairs)`, 8,189 splits |

The last two bodies are as valid as the first two. Main refuses all four.
So a length is not all that stops such a pair: at a straight or a reflex
corner of the wider face something else leaves the cells at the edge's
ends undecided. Not traced, and not read at the full budget of 65,536.

It is sensitive to the charts too. With the first body's two charts
started along another edge of each face, the same pair spent a budget of
1,024 pairs in four of the five poses (as built, one of 8,192 too), where it takes 64 to 223 splits
with both started along the shared edge.
