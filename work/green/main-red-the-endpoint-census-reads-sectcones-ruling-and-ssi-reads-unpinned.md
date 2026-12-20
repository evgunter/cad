---
id: main-red-the-endpoint-census-reads-sectcones-ruling-and-ssi-reads-unpinned
kind: issue
title: Main red (slow set): the endpoint census reads pair_section/ruling.rs at 17/17, ssi/certify.rs at 40/10 and ssi/enclose.rs at 51/40 against pins of 9/9, 30/4 and 48/37, and ssi/crossing.rs (21/19) unlisted, since SECTCONE's PRs 9527 and 9559
status: closed
opened: 2026-12-18
priority: P2
cost: E
closed: 2026-12-20
---


Filed by SECTCONE's `sectcone/mirrored-bar` lane, 2026-12-18, while
re-pinning `topo/src/injective.rs` for its own four new reads.

## Measured

The test is `geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`), run locally at
the default ε on `757137dc6e` (main `d555e3a875` with SECTCONE's tracker
merged). None of the files below, nor the census, differ between that
tree and main `3b6d3b6b3d`.

| file | read | pinned |
|---|---|---|
| `geom-brep/src/pair_section/ruling.rs` | 17 / 17 | 9 / 9 |
| `geom-brep/src/ssi/certify.rs` | 40 / 10 | 30 / 4 |
| `geom-brep/src/ssi/enclose.rs` | 51 / 40 | 48 / 37 |
| `geom-brep/src/ssi/crossing.rs` | 21 / 19 | not listed |

Every other file of the roster reads as pinned (the lane's PR moves
`topo/src/injective.rs` from 427 to 431 itself, with its disposition).

**Where it came from.** The last merges to touch the four files are
PR 9527 (`sectcone/r3-node-exit`, `d990453b51`) and PR 9559
(`sectcone/crossing-tangency`, `747ba88b9c`); `ssi/crossing.rs` is new
in PR 9559. Which of the two moved each count was not bisected. The
census is in the slow set, so a PR's run reads it only when the slow
set's selection picks it.

## To do

Disposition the new reads per file and pin the counts, naming the
merges. Of the new reads, the ones in no function that asks are 0 of 8
in `ruling.rs`, 4 of 10 in `certify.rs`, 0 of 3 in `enclose.rs` and 2
of 21 in `crossing.rs`. The `ssi/*` files
are SSIARITH's and SSIEDGE's ground; `pair_section/ruling.rs` is
SECTCONE's lanes'.

## 2026-12-20 — closed: main re-took these pins (PR 9577's fix pass)

On main `553da751c4` merged into `sectcone/mirrored-bar`, the census
reads `pair_section/ruling.rs`, `ssi/certify.rs` and `ssi/enclose.rs` at
their pins, and `ssi/crossing.rs` has its line. What it still reads off
its pins there is main's open
`main-red-the-endpoint-census-moved-in-seven-geom-brep-and-topo-files-at-eb7d6574d6`'s
latest note: `topo/src/injective.rs` at (450, 185) against (435, 181),
and `geom-core/src/sym.rs` (2, 0) with no line. PR 9577's own six
`injective.rs` reads are pinned on top of main's pin.
