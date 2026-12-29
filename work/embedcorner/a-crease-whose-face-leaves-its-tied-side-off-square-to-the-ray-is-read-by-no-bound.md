---
id: a-crease-whose-face-leaves-its-tied-side-off-square-to-the-ray-is-read-by-no-bound
kind: issue
title: Two faces tied at a vertex are refused where a face's lines lean along the ray past the band, though the reading is sound there
status: closed
opened: 2026-12-06
closed: 2026-12-24
branch: embed/contact-depth
pr: 8634
priority: P2
cost: M
---


## Finding

PR 8191's tie reading reads a crease, two faces on one side of the tie's
plane, by its same-side case (`opening`,
`crates/topo/src/injective.rs:1868`; the argument at `tied_parted`,
`:1812`). Its soundness rests on the bridge in `tied_parted`'s doc:
- the excess is decided less `steep·(|offₓ|/σₓ + |off_y|/σ_y)`,
  with `steep` the larger of the two tied sides' slopes over their arms;
- that holds whatever each face's lines run along the ray (`TiedSide::off`,
  `steep`, `reach`, set in `tied_read`, `:2044`).

On top of that the case is **narrowed**. It reads only where each face's
lines run along the ray by no more than the band over the face's reach
(`off·reach` decided zero). That narrowing is not a premise: it was kept
after the fold's argument had been found wrong twice in the PR (review A's
round-1 MAJOR-1, review B's round-2 MAJOR-1). It keeps the fold at the
band's size and the soundness on two layers (the orchestrator's ruling,
2026-12-06).

What it refuses is sound to read under the bridge:
- `crease_rows::a_crossing_on_a_chart_skewed_along_the_ray_is_not_read_apart`'s
  control, skewed `10` along the ray, with no crossing;
- `crease_rows::a_face_leaning_along_the_ray_over_a_long_reach_is_not_read`.

**Reach (likely)**: creases on cone generators, on oblique cylinders, and
on charts skewed along the ray. The census door and the 16 bore-rim pairs
asked alone have `off·reach ≤ 4e-15`.

**Measured (PR 9990, PR 10363): bodies whose rims lean this way are read by
another arm.** Two equal bosses on a plate, their rims tangent at one vertex,
leaning apart by 0.05 across the rims' common tangent and both by 0.2 along
it, reach the narrowing at that vertex, and so do two holes. They come from
plain unions and subtractions. This arm refuses them still, at the root: the
pair is asked of it only where it reads the vertex
(`injective::tied_at_a_limit`), and there the lean along the ray is levered at
the tie's arm. Asked at every cell instead, the pair took 9,769 splits and
158 s to refuse. They are `Embedded` since PR 10363, which asks a pair stuck
together in a cell the band's width before it refuses
(`injective::parted_in_a_smaller`), and `sweep`'s
`two_rods_leaning_along_the_rims_tangent_are_embedded` holds that. So no body
known here is refused for the narrowing alone. Two pockets were refused in
PR 9990 as the bosses were, and are not asked since.

**Measured (PR 10274): at a very small lean the guard alone refuses.** The same
two bosses and two holes, leaning by `ly` along the tangent, asked on main with
the guard and with every tied pair admitted, at an ε of 1e-9:

| `ly` | with the guard | with every tied pair admitted |
|---|---|---|
| 0 | `Embedded` | not asked |
| 1e-6 | refused | `Embedded`, in 257 and 337 splits |
| 1e-4 | refused | refused, in 1,391 and 1,849 splits |
| 0.002 to 0.05 | refused | refused, in 7,300 to 12,400 splits and 25 to 47 s |

No split past the walk's depth floor is needed for the 1e-6 rows, and allowing
them changes no verdict in the others. So a guard that read a lean this small
as the cells do would free those bodies before the narrowing goes.

## What a fix needs

Drop the narrowing once the bridge has witnesses past it: cone
generators, oblique cylinders and skewed charts that a body presents at a
tied vertex, read apart by the fold alone, with no crossing the fold
admits. Then the guard goes, and its row's control reads.

Dropping it carries three things a cold lane must take with it:

- **The projection becomes load-bearing at every cell size.** Without the
  guard, reading the lean off the raw leaving direction (`mraw`) is a
  crossing mutant, not a band-edge one: under `mnoguard` with `mraw`,
  `crease_rows::a_crossing_on_a_chart_skewed_along_the_ray_is_not_read_apart`'s
  skew-10 crossing reads (PR 8191's round-3 review A). `lean`'s doc
  (`crates/topo/src/injective.rs`) bounds the gap; the guard is what
  keeps it to cells shorter than `√(zero·arm/K)`.
- **The bridge's own witness past the guard.**
  `crease_rows::a_crossing_bridged_by_the_steeper_side_is_not_read_apart`
  (round-3 review B's random-search draw) crosses, is refused by the
  bridge with the guard dropped, and reads under `mnoguard` with `mS`
  (each face's own slope). It is the row that shows the bridge, not the
  guard, carries the case.
- **The module concession** (`injective.rs`'s module doc) says the case
  "is narrowed, not premised, to faces whose lines run along the ray by
  no more than the band over their reach". That sentence goes with the
  guard.

Re-banded P3 to P2 (2026-12-24): PR 9990 measured valid bodies from plain unions and subtractions that are refused here.

## 2026-12-14: the narrowing is dropped (`embed/contact-depth`, PR 8634)

The second-order unit's fix pass removes `opening`'s guard
(`is_zero(off · reach, band)`, a rate multiplied by a length and
decided at the band), as both its reviewers asked: the contract reads
no rate multiplied by a length. The one-sided opening is now its
excess's sign over the bridge alone. The two rows listed above as what
it refused are restated to read:
`crease_rows::a_crossing_on_a_chart_skewed_along_the_ray_is_not_read_apart`'s
skewed control, and the long-reach row, renamed
`crease_rows::a_face_leaning_along_the_ray_over_a_long_reach_is_read_by_its_bridge`.
`crease_rows::a_crossing_bridged_by_the_steeper_side_is_not_read_apart`
is the bridge's witness past where the guard stood. The fix this row
asks for is that change.

## 2026-12-24: closed with PR 8634, on main's bodies

With main `54d6d501f9a` merged, PR 9990's bodies read `Embedded` within 256
pairs of cells at the ε rows 1e-6, 1e-9 and the least: two bosses and two
holes, leaning by 0.05 across the rims' common tangent and by 1e-4, 0.05 and
0.2 along it. `two_rods_leaning_along_the_rims_tangent_are_refused_at_once` is
re-pinned as `two_rods_leaning_along_the_rims_tangent_are_embedded`. The
bosses that cross from the vertex at leans of 0.05 and 0.25 are still not
`Embedded` (`two_bosses_crossing_from_a_common_vertex_are_not_embedded`). The
guard `injective::tied_at_a_limit` stays: it reads the lean through `opening`,
so it admits these pairs with nothing changed in it.
