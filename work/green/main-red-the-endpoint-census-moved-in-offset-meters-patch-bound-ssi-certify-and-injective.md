---
id: main-red-the-endpoint-census-moved-in-offset-meters-patch-bound-ssi-certify-and-injective
kind: issue
title: Main red (slow set): the certified endpoint census moved in offset_meters, patch_bound, ssi/certify and injective
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P4
cost: E
---

`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, slow set) is red on
main at `2615128899f`, run there on 2026-12-23 in PR 10148's fix pass. That PR
touches none of the four files. Every other file reads at its pin.

| file | read | pinned |
|---|---|---|
| `crates/geom-brep/src/offset_meters.rs` | (25, 16) | (22, 14) |
| `crates/geom-brep/src/patch_bound.rs` | (16, 6) | (8, 6) |
| `crates/geom-brep/src/ssi/certify.rs` | (39, 10) | (38, 10) |
| `crates/topo/src/injective.rs` | (478, 199) | (469, 193) |

The PRs that added the reads are not traced. Each new read owes what the
row's message asks: `is_certified()` by name, or an argument at the site and
in its file's note, and only then a new pin.
`work/green/main-red-the-endpoint-census-reads-injective-at-477-and-197-against-471-and-193.md`
holds an earlier drift of the last file.

## Closed (2026-12-24, tracker clean-up): moot

PR 9946 deleted the census (`crates/geom-core/tests/certified_endpoint_census.rs` is gone), so no count is pinned that a merge could move.
