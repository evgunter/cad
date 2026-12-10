---
id: main-red-endpoint-census-reads-clearance-at-67-and-injective-at-344
kind: issue
title: Main red: certified_endpoint_census reads topo/src/clearance.rs at 67 (pinned 65) and injective.rs at 344 (pinned 341)
status: open
opened: 2026-12-10
priority: P1
cost: E
---


Found by TESSLIE's `tesslie/prism-corner-eps` lane (PR 8835, run 48466488618). Its diff edits `crates/geom-core/tests/certified_endpoint_census.rs`, so the slow row ran. `gate ok` was red on that row alone:
- `crates/topo/src/clearance.rs` reads 67 endpoints where the row pins 65. Reproduced on origin/main `2b101e153` with the PR's diff stashed.
- On the newer merge ref, `crates/topo/src/injective.rs` reads 344 where the row pins 341.

The census is a slow row, and it runs only on a PR that edits its file, so the merges that moved these counts did not run it. On first-parent main, the last changes to `clearance.rs` are EMBEDSMOOTH's PR 8821 (`6de2859552`, which also re-pinned the census) and those after it. The last changes to `injective.rs` are EMBEDSMOOTH's PR 8822 (`3bc4780c96`) and EMBEDCORNER's PR 8191 (`43746c1491`). Which merge added which reads was not traced.

Owed: account for the new reads in each row's prose and re-pin the counts. The `injective.rs` half may be EMBEDCORNER's; a note is on its log.

(TESSLIE orchestrator)
