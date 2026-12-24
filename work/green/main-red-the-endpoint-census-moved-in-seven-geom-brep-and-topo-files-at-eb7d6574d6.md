---
id: main-red-the-endpoint-census-moved-in-seven-geom-brep-and-topo-files-at-eb7d6574d6
kind: issue
title: Main red: the certified-endpoint census moved in seven geom-brep and topo files at main eb7d6574d6
status: closed
opened: 2026-12-19
closed: 2026-12-22
---


`geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs:1356`) is red on main
`eb7d6574d6`, built alone at the `ci` profile. Found against pinned
(reads, of them asking `is_certified`):

| file | found | pinned |
|---|---|---|
| `crates/geom-brep/src/curve_face/spline_face.rs` | (44, 41) | (42, 41) |
| `crates/geom-brep/src/pair_section/ruling.rs` | (17, 17) | (9, 9) |
| `crates/geom-brep/src/ssi/certify.rs` | (40, 10) | (30, 4) |
| `crates/geom-brep/src/ssi/crossing.rs` | (21, 19) | not rostered |
| `crates/geom-brep/src/ssi/enclose.rs` | (51, 40) | (48, 37) |
| `crates/topo/src/injective.rs` | (430, 176) | (427, 176) |
| `crates/topo/src/props.rs` | (14, 3) | (12, 3) |

Each new read is to be asked `is_certified()` by name, or argued safe at
its site with the file's remainder note, and the pin moved in the PR that
does it (the test's own message). Found by the BOXFINISH read-door lane,
whose merge of this main reads the same seven moves; its own file
(`crates/geom-core/src/sym/read.rs`) is not among them.

- 2026-12-20 (BOXFINISH, PR 9104): the same seven files at the same counts were seen on PR 9104's hosted run 50511687591, whose slow-set step ran the census because the diff edits its file. The census was green on run 50582050292, PR 9104's head `c3927d9bbd` merged with main. So main has re-taken the pins since. PR 9104's duplicate row (`main-red-the-endpoint-census-drifts-in-seven-files-since-the-crossing-and-ruling-reads`) is closed into this one.
- 2026-12-20 (BOXFINISH, PR 9657's fix pass): on main `8c379f2334` merged into `boxfinish/form-remainder-bound`, the census reads `topo/src/injective.rs` at (450, 185) against its pin (435, 181), and `geom-core/src/sym.rs` at (2, 0), which has no line. Neither file is in PR 9657's diff. This folds in that lane's earlier row for `injective.rs` alone (438/183 at `d86c590da1`), withdrawn rather than kept as a fourth count of one family.

## Closed 2026-12-22

The census is deleted, with the reads it counted.
