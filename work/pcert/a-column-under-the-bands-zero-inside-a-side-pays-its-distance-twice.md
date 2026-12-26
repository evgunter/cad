---
id: a-column-under-the-bands-zero-inside-a-side-pays-its-distance-twice
kind: issue
title: a column between half the band's zero and the zero inside a spline chart's side is refused, though one nearer and one farther in both certify
status: open
opened: 2026-12-25
priority: P2
---


Found by the review of PR 11028; not new with it.

`side_of` (`crates/geom-brep/src/pcurve_cache.rs`) reads a column under
the band's zero inside a side as the side, so `traversed_column` bounds
it by the side's own row. That bound pays the distance twice: once in the
hull, whose carrier is at the column and whose row is at the side, and
once as the snap.

Measured on the chart's own exact column, in zeros of the band inside a
side:

| Distance | Envelope at ε = 1e-9 | Certificate |
|---|---|---|
| 0.49 | 0.98e-9 | holds |
| 0.51 | 1.02e-9 | undecided |
| 1.00 | 2.0e-9 | undecided |
| 1.01 | 0 | holds |

It is so at both sides and at ε = 1.4e-12, 1e-10, 1e-9, 1e-7 and 1e-6.
It reaches a door: `set_face_surfaces_describing` refuses a seam stated on
its own wall at 0.55, 0.7 and 0.95 of the zero (`Escalated`, check
`StatedImage`, `EnvelopeRead::Envelope`). The mint did not meet it at 0.7
of the zero, where it took the side's column.

## What the fix has to keep

- On the domain the collapse is exact, so whether the column is the side
  matters only for the copy's sake: the collapse goes first there.
- The side's copy stays for a chart whose weights do not separate, which
  the collapse refuses and whose side is a copy at any weights, and for a
  value under the zero past a side, which has no column to collapse at.
- The bits of every row that certifies now, at both scalars: a column
  that is the side exactly keeps the copy, or the collapse is shown to
  give the same.

## Rows that come with it

On `scalar/review-column-in-band` @ `57d0112e27a`, red until then:
`a_column_certifies_at_every_distance_inside_a_side` (`geom-brep`,
`tests/a_column_in_band_of_a_side.rs`) and
`a_seam_under_the_bands_zero_inside_a_side_is_stated_on_its_chart`
(`sweep`, `tests/a_wall_a_band_wider_than_its_face.rs`).

## A second reader of the same question

`iso_boundary_row` (`crates/geom-brep/src/nurbs_iso.rs`), called from
`crates/topo/src/replace_face.rs` when a fitted face is offset, asks in
band whether a stored column is the side: in band it ends as
`IsoRow { Escalated }` and clear of the side as `Interior`. Both refuse.

## Read 2026-12-26 (nothing run)

The order is still as described: `traversed_column` asks `side_of` first
and calls `collapsed_column` only on `Ok(None)` or an in-band reading.

- One fix covers rows too: a row runs the same `seam_envelope` on
  `payload.transposed()`.
- `collapsed_column` refuses only outside the domain, but its own domain
  read ends Zero for a value just past a side as well. So trying the
  collapse first would extrapolate there, unless the fix tells inside
  from outside; `side_of` does not, by its doc.
- The refusal that has to fall back to the side's copy is the
  `IsoRowError::WeightsNotSeparable` arm of `collapsed_column`, which
  comes out as a plain `IsoUnsupported { what }`. The fallback has to be
  taken on the `interior_iso_u` error, before that mapping.
