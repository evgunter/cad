---
id: main-red-the-endpoint-census-pins-injective-rs-at-292-99-and-the-tree-reads-294-95
kind: issue
title: Main red (slow set): the certified-endpoint census pins topo/src/injective.rs at (292, 99) and the tree reads (294, 95); and flagged_census finds a non-literal citation in cone_pair_search.rs
status: open
opened: 2026-12-06
priority: P2
cost: E
---


Found by EMBED's conic-run lane (PR 8394), 2026-12-06, on main at
`b3785813d9`, with `crates/topo/src/injective.rs` byte for byte
main's. Reported to the EMBED orchestrator and filed from that report;
the orchestrator did not re-run the rows.

1. `geom-core`, slow set,
   `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`:
   `topo/src/injective.rs` counts (294, 95) against the pinned
   (292, 99). The last merges on main that touch that file are PR 8348
   (`embedchart/curve-ulp-past-v`) and PR 8328
   (`embedchart/clip-end-k`), which is why the row is on this slate;
   which of them moved the count was not traced.
2. `geom-core`, slow set,
   `flagged_census::every_shipped_site_cites_a_ledger_row_that_exists`:
   a non-literal citation at
   `crates/topo/src/boolean/section_cert/cone_pair_search.rs:1102`.
   That file's last change on main is not this program's (commit
   `bba9820f9c`, the exact half-angle type); it is listed here so the
   two reds of one run have one home, and belongs to whoever takes
   the census pass.

Reproduce: `cargo nextest run -p geom-core --test all -E 'test(/^certified_endpoint_census::/) | test(/^flagged_census::/)'`
(the slow profile).

Why it was not caught: these censuses read the whole tree and run on
no PR that moves a site
(`work/ciw/tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site.md`).
