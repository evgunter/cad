---
id: the-chart-lane-costs-a-doubly-curved-face-more-than-the-retired-lane
kind: issue
title: The chart lane takes 1.1-1.8x the retired lane's time on a sphere, spindle or torus face at equal triangles: the fold read and hashing
status: open
priority: P3
cost: E
opened: 2026-12-07
---


## What

Unit 6 (PR 8613) moved every non-planar face to the chart lane. On
revolved bodies of one face kind each, meshed to the **same triangle
count** on both sides, the best of 20 runs (release, one box, base
`5aa54eaf2d` against `tesslane/rectangle-faces` at `1b4433d267`), head
over base:

| body | δ 1e-2 | δ 1e-3 |
|---|---|---|
| cylinder (walked) | 0.70 | 0.81 |
| cone (walked) | 0.98 | 0.91 |
| frustum (walked) | 0.74 | 0.73 |
| ball (one sphere face) | 1.18 | 1.23 |
| ball wedge π + 0.5 | 1.33 | 1.59 |
| torus (two faces) | 1.38 | 1.13 |
| lemon, bulge 0.3 (spindle) | 1.75 | 1.64 |

Callgrind on the lemon at both δ (one run each): head 214.1M
instructions against base 153.5M, +60.6M. The CDT costs less on head
(spade's bulk load). The excess is three places:

- **The fold read**, 22.1M (10.3%): `chart_table::AnalyticRow::folded`
  → `validate::folded` once per emitted triangle (10,308 calls, every
  triangle of both meshes). The retired lane read no fold; this is the
  fold read's cost arriving with the faces, not a new defect.
- **`TrimmedFace::emit`'s first pass** (`crates/mesh/src/trimmed.rs:1409`),
  ~25M self (quicksort, `swap_if_less`, insertion sort under
  `sort_unstable_by`): `used` holds each grid point once per kept
  triangle it is a corner of (about six) and is sorted by coordinates
  before `dedup`. Deduplicating by index first (a seen mask over the
  candidates) sorts a sixth as many entries and keeps the same order.
- **Hashing**, ~10M more `DefaultHasher::write` than base (`grid_ids`,
  `region::classify_faces`'s maps).

`mesh::cert::coordinate_scale` runs 278k times against 93k and
`validate::resolved_normal` 247k against 124k: the fold read's calls,
plus the certificate's.

The measuring harness was an untracked example (each body meshed
`REPS` times at δ 1e-2 and 1e-3, printing the best wall time and
triangle count); it is not committed.

## Where it stands (2026-12-24)

`TrimmedFace::emit` gives each grid point one place before it sorts, and
`grid_ids` is a table by candidate. A torus at δ 1e-3 went from 72.0M to
62.1M instructions a call. Two of the three costs are left: the fold read's
per-triangle cost, and `region::classify_faces`, which asks its hashed
`crossings` map about every CDT edge (about 1.3M a call on that torus), where
only a constraint edge can be in it.

## Done when

The fold read's per-triangle cost is stated where it is paid or shrunk,
`classify_faces` asks its map only about constraint edges, and the table is
re-measured.
