---
id: the-endpoint-census-reads-seven-undispositioned-reads-in-germs-files
kind: issue
title: The certified-endpoint census reads seven new undispositioned endpoint reads in GERM's files (pcurve_cache.rs +2, ssi/certify.rs +4, topo props.rs +1)
status: closed
opened: 2026-12-03
priority: P1
cost: E
closed: 2026-12-15
---

Filed by GREEN (lane `green-p1-batch-a`, PR 8086) from
`work/green/main-red-the-endpoint-census-misses-ssi-certify-and-spline-compose-reads`.

`geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) measured on
GREEN's probe run 47051226843 (main `d3109c20d6`). The census asks that each new
read either ask `is_certified()` by name, or be argued safe at its site with
the file's remainder note extended.

## Measured

- `crates/geom-brep/src/pcurve_cache.rs`: 9 reads, 2 asking, against 7 and 2. The pcurve cache moved with PRs 8014, 8015 and 8043 (`germ/sizes-s4`, `-s3b`, `-s3c`) and EMBEDCHART's 8050; GERM's merges are the likelier source.
- `crates/geom-brep/src/ssi/certify.rs`: 27 and 4, against 23 and 4 (PRs 7998, 8014, 8015, and ONEHOME's 8010).
- `crates/topo/src/props.rs`: 12 and 3, against 11 and 3 (PRs 8015 and 8019, and SPLICE's 7923).

Not bisected per read. Where a read is another program's, hand it on.

## Held by

The roster line is pinned at main's count, with a "pinned red" note citing
this row. The census goes red again on the next move in either direction.

## Done when

Each read is dispositioned and the line's note says how, without the pin.

## Closed

2026-12-15, by PICKUP (PR body). The seven reads are found with the census's own walk, each read named with its enclosing `fn`, and each is argued in its file's roster note. The "pinned red" prefixes are gone.
- **`pcurve_cache.rs` (9, 2):** `limb2_twin`'s 2, the midpoints of the squared axis's components, which only pick the reference basis (a NaN picks `z`). The note's `limb2_offset_sup` reads now live in `Limb2Net::of`, and the note says so.
- **`ssi/certify.rs` (30, 4):**
  - `hull_limb`'s 1: the upper end of `sup + reach` over exact points, an upper bound decided at the band.
  - `chart_domain_limb`'s 3: the `stretch_sup` arms' upper ends, and the metered escape's upper end, the reach decided at the band and added to the hull bound.
  
  The asking function is now `span_hulls`, and the note's "other 19" is corrected to 26: 18 `T: Bounds` reads and 8 argued.
- **`topo/props.rs` (12, 3):** `whole_width_len`'s 1, the upper end of `3·volume_pad` over exact points, the half-width of a flux bracket `mean_boundary_displacement` refuses unless finite. "The other 8" is now 9.
