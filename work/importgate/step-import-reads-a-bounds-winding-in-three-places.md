---
id: step-import-reads-a-bounds-winding-in-three-places
kind: issue
title: step-import reads how a bound winds its surface's axis in three places, and nothing makes them agree
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by the review of PR 10265 (`importgate/curved-rings`).

How a bound winds its surface's axis is read by:

- `chart::image` (`crates/step-import/src/chart.rs`), off samples of the
  bound, for `entities::curved_bounds` and `singularity::spoke_azimuth`;
- `normalize::chart_direction` (`crates/step-import/src/normalize.rs`), off
  two samples of a rim;
- `normalize::mint_band`, off the rim's own axis against the surface's.

`topo::pcurves` reads it again on a built body, and needs a `Body`, so import
cannot call it as it stands. `curved_bounds` decides that a face is a band by
the first, and `mint_band` decides the rims' directions again by the third,
so the two can disagree. No file is known where they do.

## Done when

One reading in step-import decides how a bound winds, and every reader above
uses it.
