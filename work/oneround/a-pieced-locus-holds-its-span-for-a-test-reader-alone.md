---
id: a-pieced-locus-holds-its-span-for-a-test-reader-alone
kind: issue
title: extent::Locus::Pieces holds its span over for run_from_edge_by_covers alone, so a default-features build warns it is never read
status: open
opened: 2026-12-06
---

Found by EMBED's lane `embed/cover-gauge` (2026-12-06), running
`scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`, which
builds `geom-brep`'s library at default features:

```
warning: field `over` is never read
    --> crates/geom-brep/src/extent.rs:2165:14
```

`geom_brep::extent::Locus::Pieces { over, pieces }` (landed by PR 8395,
`embed/spline-locus`) stores the span its pieces were cut over, and its
one reader is `BoundaryStations::run_from_edge_by_covers`, which is
`#[cfg(any(test, feature = "test-support"))]`. The gate's clippy runs at
`--all-features`, so it never sees the warning; a default-features
build does. On `origin/main` at `1dca32a300` the field is read the same
way, so the warning is main's, not the lane's.

## Owed

Either the reference reader rebuilds the span from the carrier
(`Locus::of`'s match already knows it), so the production variant holds
only what production reads, or the field is read in production.
