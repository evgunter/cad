---
id: main-red-the-endpoint-census-reads-478-in-topo-injective-against-a-pin-of-471
kind: issue
title: main is red: the certified endpoint census reads 478/199 in topo's injective.rs against a pin of 469/193, moved by PRs 9903, 9990, 10029 and 10064, and two geom-brep files are unpinned since PR 9843
status: open
opened: 2026-12-23
priority: P1
cost: E
---


Filed by PCERT (2026-12-23), whose lane met it on PR 10026. That diff does not touch the file.

## What

`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`) is red on main at
`6c10d35b50`. Its entry for `crates/topo/src/injective.rs` is pinned at 471 reads, 193
of them behind an ask. The count at each merge to main, with that file taken from it:

| merge | reads | behind an ask |
|---|---|---|
| PR 9959 (`b0fa12b583`) | 471 | 193 |
| PR 9903 (`8de9f41200`, `embedgate/cylinder-node`) | 473 | 197 |
| PR 9990 (`d20741ea7c`, `embedgate/tied-proof-before-stuck`) | 477 | 197 |
| PR 10029 (`abfa3ec4bf`, `embedgate/graph-piece-and-heading`) | 478 | 197 |

The gate runs this row on any PR that touches geom-core, and there it is red whatever the PR does.

## What is needed

The number is not to be re-pinned alone. The census's message asks that each new read either ask
`is_certified()` by name or be argued safe at its site, with the file's note extended. Five reads behind
no ask came in with PRs 9990 and 10029 (4 and 1); PR 9903 added 4 behind one and took 2 away.

## Run on main `35e8d240a0` (2026-12-23)

PRs 10064 and 9967 have merged since the table above. The test is still red, in three files:

| file | reads | behind an ask | pinned |
|---|---|---|---|
| `crates/topo/src/injective.rs` | 478 | 199 | 469, 193 |
| `crates/geom-brep/src/offset_meters.rs` | 25 | 16 | 22, 14 |
| `crates/geom-brep/src/patch_bound.rs` | 16 | 6 | 8, 6 |

- **PR 10064** (`embedgate/held-plane-images`) added two reads to `injective.rs`, in `is_of`, both behind an
  ask. It also moved two from `plane_curve` to `derived`.
- **PR 9967** (`embedgate/one-shared-run`) took two away, in `curve_onward`, and moved the pin from 471 to
  469. It leaves nothing to disposition.
- **PR 9843** (`boxfinish/a-boxed-loft-certifies`) moved the other two files: `cell_distance` (+2) and
  `crease_points` (+1), and `quotient_weights` (+3) and `quotient_cells_where` (+5). The eight in
  `patch_bound.rs` ask nothing.

The five reads in `injective.rs` behind no ask, from PRs 9990 and 10029, are still to be argued.
