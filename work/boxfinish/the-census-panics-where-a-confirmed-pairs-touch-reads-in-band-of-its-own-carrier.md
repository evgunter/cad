---
id: the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier
kind: issue
title: The census panics where a point held on a confirmed pair's touch reads its own carrier a hair past the band's zero (census::placed, Held::check)
status: closed
opened: 2026-12-21
priority: P1
cost: M
refs: [a-station-far-from-the-origin-reads-indeterminate-on-its-own-carrier-and-panics, 9693]
pr: 9742
branch: boxfinish/census-held-panic
closed: 2026-12-21
---


Found by the delta review of PR 9693 (BOXFINISH,
`boxfinish/same-side-overlap-undecided` at `187089470e`), in its posed
family; run on main `a4cb1733f8` by PR 9693's lane: **red on main**, so
not that PR's.

**What happens.** `census::placed` (`crates/topo/src/census.rs`, the
`held.check` of a point constructed as the touch of a confirmed pair's
cells, `crate::held`) panics:

```
a point held on its face's carrier (constructed as the touch of a confirmed
pair's cells) reads Err(Indeterminate { margin: MarginDiag(Value(1.0000000614513328e-9,
None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-9, escalate: 1e-8 },
predicate: Some("held_on_carrier") }) against it
```

(case 1056: margin `1.0000000089062057e-9`). An input that panics is a
loud-failure defect, hence P1: the reading's margin sits a hair past the
band's zero, which a construction reading should refuse typed or absorb,
never panic on.

**Reproducers** (three `#[ignore]`d rows,
`crates/topo/src/census/held_on_carrier_panic_rows.rs` on
`boxfinish/review-ssov-d5-panic` @ `309165cb16`, one commit off
`187089470e`; they apply to main as they stand, with the file's `mod`
line in `census.rs`, and are red there, 48 s for the three locally):

- `a_posed_brick_a_zero_width_under_a_prisms_top_panics_the_census_108`:
  an L-prism (profile (0,0),(2,0),(2,1),(1,1),(1,2),(0,2), z 0..1) and a
  brick ((-0.50000003, 0.999999999), (-1, 3), (0.5000000055,
  0.999999999)), both turned about y by 0.81 then about x by 0.6.
- `a_posed_brick_a_zero_width_short_of_a_prisms_wall_panics_the_census_1056`:
  brick ((0.50000003, 0.999999999), (1, 3), (-0.999999999, 3e-8)),
  turned (0.37, 0.74).
- `posed_bodies_never_panic_the_census`: the search (seed `0xfeed`,
  1200 bodies, an LCG `state·6364136223846793005 + 1442695040888963407`
  taking `>>33`), which finds exactly cases 108 and 1056.

The offsets are spelled as the search spelled them (`eps`,
`0.5·(1+k)·eps`, `3·k·eps` off `Tol::witness()`): the panics hang on
their last bits, so keep that spelling.

**Sibling.** CHARTTAIL's closed
`a-station-far-from-the-origin-reads-indeterminate-on-its-own-carrier-and-panics`
was the same `held_on_carrier` panic in `cell_region::place`; this is
the census's own site.

**What closes it.** The census's `placed` reads a held point's
indeterminate carrier reading as a refusal (or reads the touch within
the band), and the three rows are un-ignored and green.

## Closed

PR 9742. Two edits close the panic.
- `census::in_overlap_closure` places the touch of a confirmed pair without
  holding it on either carrier, since the touch was itself read only in band.
  It does this through `census::placement`.
- `census::placed` takes the point and states the held premise once, for
  points that a reading decided on the carrier.

A sweep found a second panic of the same cause, a tangent pair's touch at the
escalate edge, where the residual reads `g²/2r` past the distance. It closed
here, under
`a-tangent-pairs-touch-in-band-can-read-definitely-off-the-other-carrier-and-panic`.

Rows:
- `census::touch_beside_its_carrier_rows`
- `census::held_tangent_touch_rows`
- `held::a_point_definitely_off_its_carrier_fails_the_in_band_premise`

Residue, on ONECOPY:
`the-boolean-holds-another-cells-point-on-a-carrier-by-construction`
(eight sites, with `census::placement` and `contain::placement_unheld`
named as near-copies).
