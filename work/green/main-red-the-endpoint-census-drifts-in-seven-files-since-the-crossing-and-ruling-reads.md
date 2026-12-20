---
id: main-red-the-endpoint-census-drifts-in-seven-files-since-the-crossing-and-ruling-reads
kind: issue
title: Main red (slow set): the certified endpoint census reads seven files off their pins (spline_face 44, ruling 17, ssi certify 40, ssi crossing unlisted, enclose 51, injective 430, props 14)
status: closed
opened: 2026-12-19
closed: 2026-12-20
priority: P2
---


Filed by BOXFINISH's two-doors lane (PR 9104's fix pass).

`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` (slow set) reads seven files off their pins. Each entry is a file's (reads, dispositioned) count:

| file | reads now | pinned |
|---|---|---|
| `geom-brep/src/curve_face/spline_face.rs` | (44, 41) | (42, 41) |
| `geom-brep/src/pair_section/ruling.rs` | (17, 17) | (9, 9) |
| `geom-brep/src/ssi/certify.rs` | (40, 10) | (30, 4) |
| `geom-brep/src/ssi/crossing.rs` | (21, 19) | no line |
| `geom-brep/src/ssi/enclose.rs` | (51, 40) | (48, 37) |
| `topo/src/injective.rs` | (430, 176) | (427, 176) |
| `topo/src/props.rs` | (14, 3) | (12, 3) |

- **Seen** on PR 9104's hosted run 50511687591 (its slow-set step, which ran the census because the diff edits its file). The diff adds no endpoint read in any of the seven.
- **The same drift on main**: PR 9104's two reviewers ran the census on the merge base `eb7d6574d6` and on the head, and found the same seven files moved alike.
- The two open injective rows (`main-red-the-endpoint-census-reads-366-…`, `…-382-…`) hold older counts of one of the seven. This row is the census as it stands.

**Owed.** For each file, the new reads asked `is_certified()` by name, or argued safe with the file's remainder note extended. Then the pins re-taken, and `ssi/crossing.rs` given its line.

2026-12-20: closed as a duplicate of `main-red-the-endpoint-census-moved-in-seven-geom-brep-and-topo-files-at-eb7d6574d6`, main's open row for the same seven files at the same counts, which this row missed when filed. It was stale at birth: main had re-taken the pins, and the census is green on PR 9104's merged head (run 50582050292). The hosted sighting it held is now on that row.
