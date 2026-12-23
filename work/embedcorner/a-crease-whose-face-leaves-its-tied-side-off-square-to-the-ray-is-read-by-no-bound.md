---
id: a-crease-whose-face-leaves-its-tied-side-off-square-to-the-ray-is-read-by-no-bound
kind: issue
title: "A crease whose face's lines run along the ray past the band over its reach is refused by a narrowing the bridge does not need: drop it once the bridge has witnesses past it"
status: open
opened: 2026-12-06
priority: P3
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

**Measured (PR 9990): valid bodies reach it.** Two equal bosses on a plate,
their rims tangent at one vertex, leaning apart by 0.05 across the rims'
common tangent and both by 0.2 along it, are refused; so are two holes, and
two pockets. They come from plain unions and subtractions. The same bodies
without the lean along the tangent are `Embedded`.
`sweep`'s `two_curved_rims_tangent_at_a_vertex_alone` holds the refusal
(`two_rods_leaning_along_the_rims_tangent_are_refused_at_once`): re-pin it
`Embedded` with the fix.

The refusal is at the root. The pair is asked of the arm only where the arm
reads it at the vertex (`injective::tied_at_a_limit`), and there the lean along
the ray is levered at the tie's arm. Asked at every cell instead, the pair
took 9,769 splits and 158 s to refuse. So the fix changes that guard with
`opening`'s: both read the lean through `opening`, and the guard goes with the
narrowing.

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
