---
id: the-viewer-jobs-libm-census-builds-the-workspace-crates-twice
kind: issue
title: The viewer job's libm census re-checks 17 workspace crates on each target, 3 min 45 s that a shared build would save
status: open
opened: 2026-12-26
---

PR 11660 gave the viewer job a forced clippy pass on each of its targets, read by
`scripts/system_libm_census.py`. Clippy's arguments are part of what cargo keys a check on, so
a pass whose arguments differ from the gating pass's checks every workspace crate again.

| step (run 51974395728) | time | checked |
|---|---|---|
| clippy, natively | 3 min 4 s | all |
| census, natively | 2 min 1 s | 17 workspace crates, and 47 others for the narrower features |
| clippy, wasm32 | 2 min 13 s | all |
| census, wasm32 | 1 min 45 s | 17 workspace crates |

**How often it runs:** on a change to `viewer`, `pncad` or `bvh`, or one the filter cannot scope.
Of main's last 400 merges to 2026-12-26 that is about 47: 26 touch the viewer, 12 a manifest or a
workflow, 9 `pncad` or `bvh` alone. The job took 26 to 30 minutes in three runs, and `test (kernel)`
21 to 32 in the same runs.

**What was looked at:**

- *One forced pass in place of the gating one*, as the lint job's census shares its every-target
  build. `--force-warn` overrides the crate's `deny(clippy::disallowed_methods)`, so an unmarked use
  of any other listed method in `app` code would no longer be red. The lint job keeps an unforced
  pass for that, and it does not check `app`.
- *Only where the diff touches the viewer*, and nightly: it spares the 9.
- The default-features question does not arise: the viewer has no `cfg(not(feature = ..))` code
  outside its tests.

**Done** when one build serves both, with an unmarked use of a listed method still red in `app` code,
or when this is judged not worth it.

