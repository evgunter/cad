---
id: main-red-rustdoc-redundant-evidence-links-in-ray-walk
kind: issue
title: Main red: the gate's rustdoc pass rejects two redundant explicit Evidence links in topo's ray_walk.rs, since the reader door's merge
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: C
refs: [10032]
---


Filed by TESSLIE's cross-program sitting (2026-12-23) from PR 10032's gate.

## What

The PR gate's lint job fails its `rustdoc (the doc gate's workspace pass)`
step on any diff whose rustdoc pass documents `topo` (PR 10032, run
51310838680, which touches `geom-brep` and `sweep`):

```
error: redundant explicit link target
   --> crates/topo/src/ray_walk.rs:143:41
    /// reading (the order [`Evidence`](geom_core::ladder::Evidence) ranks a run's readings by). The
error: redundant explicit link target
   --> crates/topo/src/ray_walk.rs:220:18
/// [`Evidence`](geom_core::ladder::Evidence)'s ranking of what the rays
error: could not document `topo`
```

`ray_walk.rs` imports `Evidence` (`use geom_core::ladder::{…, Evidence, …}`),
so the explicit targets are redundant and `-D warnings` rejects them. Both
links and the import are on `origin/main` as fetched at 11:05 UTC on
2026-12-23. The import came with `de16e3ed6d` ("topo: the ray walk
reads its rays through the reader door"), merged through BOXFINISH's PR 9878.
The 12-23 nightly's rustdoc job stopped on `viewer` first, so it does not
show this one.

## Fix

Drop the two explicit targets (`[`Evidence`]` alone), then run
`scripts/doc-gate.sh` to confirm that the bare form resolves in every pass.
Not fixed on PR 10032 because BOXFINISH is active on that ground.

## Closed

Closed 2026-12-23, the day it was filed: main fixed it in `cd90c4aa7e6` ("topo: ray_walk's two links to Evidence name no target rustdoc already has") before this row's PR merged. Filed and closed by TESSLIE's cross-program sitting (PR 10032).
