---
id: main-red-the-endpoint-census-reads-382-in-topo-injective-against-a-pin-of-372
kind: issue
title: "Main red (slow set): the endpoint census reads 393/152 in topo/src/injective.rs against a pin of 372/142 (PRs 9317 and 9030), clearance.rs at 57/14 against 63/20 and separation.rs unlisted (PR 9030)"
status: closed
opened: 2026-12-15
priority: P2
cost: E
refs: [main-push-ci-dies-priming-the-build-cache-on-every-run-today]
closed: 2026-12-22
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
against a pin of 36/35, since PR 9281 (`66774d5dbb`). That row was
filed separately and is closed: PR 9403 re-pinned it at 42/41 on main.

## Fix

PR 8359's merge of `c2eeeca939` (`48e50d59cd` on
`embed/wedge-clears`) carries the corrected pins:
- `injective.rs`: 406/176, which is main's 382/152 plus the branch's own 24 reads, all asking;
- `spline_face.rs`: 42/41.

Main goes green on this row when PR 8359 merges. Close this then.

## 2026-12-15: main 745c581352

Measured while merging main `745c581352` into `embed/wedge-clears`, by
the same census run on main's tree. PR 9403 corrected `spline_face.rs`.
The `injective.rs` row is still red, and two more rows went red:

| row | main reads | main pins |
|---|---|---|
| `topo/src/injective.rs` | 393 / 152 | 372 / 142 |
| `topo/src/clearance.rs` | 57 / 14 | 63 / 20 |
| `topo/src/separation.rs` | 4 / 4 | no row |

All three moves are from PR 9030 (`oneround/chart-turns`, merged at
`c460cd0d68`, commit `02c1dd87b3`). Its first parent reads
`injective.rs` at 382 / 152, and the merge at 393 / 152; PR 9356,
merged after it, leaves the count alone.

- **`injective.rs`:** eleven more reads that do not ask. Among them are
  `wrap_by`'s turn ends (`crates/topo/src/injective.rs:2621`, `:2627`,
  `:5046`, `:22133`), `t0.lo(), t1.hi()` at `:10816`, and the `same` and
  `within_a_turn` tests at `:12016-12025`. Those line numbers are on
  main's tree. They are not yet dispositioned.
- **`clearance.rs`:** the six asking reads of `iso_bounded_domain`'s
  `meet` closure went away with it.
- **`separation.rs`:** the four reads of `image`'s brackets and hull,
  all behind its `is_certified()`, have no row.

PR 8359's merge of `745c581352` pins:
- `injective.rs` at 417 / 176: main's 393 / 152 plus the branch's 24
  reads that ask. The note says the eleven are pinned red at main's
  count, pointing here.
- `clearance.rs` at 57 / 14, with its note shortened.
- `separation.rs` at 4 / 4, with a note.

What stays open once PR 8359 merges is dispositioning PR 9030's eleven
reads in `injective.rs`.

**2026-12-15 20:1xZ: PR 8359 merged (`a9b26d2807`).** Main's pins now match its tree, so the census is no longer red on main. What stays open is dispositioning PR 9030's eleven reads in `injective.rs`.

**2026-12-16 00:2xZ: red again on main.** EMBED's near-run lane reads `injective.rs` at 421 on main alone (`ce76702ed2`), against the pin of 417 that PR 8359 set. Three merges since `a9b26d2807` touch `injective.rs`. Grepping their diffs for `.lo()`/`.hi()`/`.inf()`/`.sup()` lines (which is not the census's own count) gives:
- #9422 (`embedchart/spiric-exit`, `c4d182b58a`): +5/−1;
- #9408 (`embedchart/straight-rounding`, `11e9d78c4f`): +2;
- #9355 (`embedwalk/lune-meridian`, `6c8e8d5736`): +4/−4.

Not bisected. As before, no PR's own run reads the census unless its diff edits the census file, so each of these merged green.

## Closed 2026-12-22

The census is deleted, with the reads it counted.
