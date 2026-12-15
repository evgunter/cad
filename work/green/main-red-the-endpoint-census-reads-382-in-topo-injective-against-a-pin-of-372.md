---
id: main-red-the-endpoint-census-reads-382-in-topo-injective-against-a-pin-of-372
kind: issue
title: "Main red (slow set): the endpoint census reads 382/152 in topo/src/injective.rs against a pin of 372/142 since PR 9317"
status: open
opened: 2026-12-15
priority: P2
cost: E
refs: [the-certified-endpoint-census-is-red-on-main-at-spline-face-after-pr-9281, main-push-ci-dies-priming-the-build-cache-on-every-run-today]
---

Filed by EMBED's implementer, 2026-12-15, while merging main
`c2eeeca939` into `embed/wedge-clears` (PR 8359).

## Measured

The test is `geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs:1291`), run at
CI's default ε. Each tree below was read with that tree's
`injective.rs` and `spline_face.rs` swapped in.

| tree | `topo/src/injective.rs` read | pinned on that tree |
|---|---|---|
| main `c2eeeca939` | 382 / 152 | 372 / 142 (`certified_endpoint_census.rs:870-872`) |
| PR 9027's merge `596fc43878` | 372 / 142 | 372 / 142 |
| PR 9317's head `dba0fd3fad` | 376 / 152 | 366 / 142 |

**Where it came from.** PR 9317 (`embedchart/collinear-chain`, merged
at `75cd9f889d`) added ten endpoint reads to `injective.rs`, and all
ten ask `is_certified()`: both counts move by ten. Its head was
already red against its own pin, 376/152 against 366/142. PR 9027
(`embedwalk/split-cuts`, `596fc43878`, merged 22 minutes earlier)
re-pinned the row at 372/142 for its own six reads, which do not ask.
PR 9317's merge carried that pin and no row for its own ten.

**Why no gate saw it.** The census is a slow-set row
(`.config/nextest.toml:1632`), so the kernel shard never runs it. A
PR's slow-set job runs only the tests its diff adds or edits, and PR
9317 did not edit the census file. Main's own push CI has not reached
its tests on `c2eeeca939` or after it
(`main-push-ci-dies-priming-the-build-cache-on-every-run-today`). The
last nightly (`659e1a5898`) predates both merges.

The same test is also red on main at
`crates/geom-brep/src/curve_face/spline_face.rs`: it reads 42/41
against a pin of 36/35, since PR 9281 (`66774d5dbb`). That row is
already filed as
`the-certified-endpoint-census-is-red-on-main-at-spline-face-after-pr-9281`.

## Fix

PR 8359's merge of `c2eeeca939` (`48e50d59cd` on
`embed/wedge-clears`) carries the corrected pins:
- `injective.rs`: 406/176, which is main's 382/152 plus the branch's own 24 reads, all asking;
- `spline_face.rs`: 42/41.

Main goes green on this row when PR 8359 merges. Close this then.
