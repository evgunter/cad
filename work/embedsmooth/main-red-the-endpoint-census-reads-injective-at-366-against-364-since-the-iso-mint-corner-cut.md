---
id: main-red-the-endpoint-census-reads-injective-at-366-against-364-since-the-iso-mint-corner-cut
kind: issue
title: main red: the endpoint census reads injective.rs at 366 against its pin of 364 since PR 8898's corner_cut
status: closed
opened: 2026-12-12
priority: P1
cost: E
closed: 2026-12-13
pr: 8900
---


## Finding

Found by EMBEDSMOOTH's lane `embedsmooth/tangent-seam` (PR 8900) on a
merge with main `d41e615dc5^2`, release:
`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
reads `crates/topo/src/injective.rs` at (366, 141) against its roster's
(364, 141) (`crates/geom-core/tests/certified_endpoint_census.rs:858`).
PR 8900's diff against main adds endpoint reads only in its test rows,
which the census does not count, and the census was green on PR 8900's
previous merge with main.

The two are PR 8898's (`embedsmooth/iso-mint`, `38502a0886`),
`corner_cut` in `injective.rs`. Its new `within` closure reads
`at.lo()` and `at.hi()`, a cut line's enclosure held within the closed
cell up to `few_ulps`. Its `cut` moves the existing pair of reads
(`if above { at.hi() } else { at.lo() }`) and keeps their count. Neither
read asks `is_certified()` (the second column did not move).

Owed: write the roster's disposition for `within`, or ask the enclosure
behind it, and move the row to 366. PR 8900 leaves the pin to its owner.

## Closed (2026-12-13, orchestrator, on PR 8900)

`within` reads the same corner lines as the cut itself, which
`chart_corners` admits only where they certify: disposition (1)'s
`corner_cut` clause covers it, now naming `within`. The pin moves to
366.
