---
id: two-doc-links-in-the-viewer-do-not-resolve
kind: issue
title: two doc links in the viewer name items that do not resolve, so the nightly's doc gate refuses the workspace
status: closed
opened: 2026-12-25
priority: P3
cost: E
closed: 2026-12-25
pr: 11194
---

`scripts/doc-gate.sh` over the workspace refuses two links in the viewer.
Both are on main, at c39d9e4881c and at d02f0ce8fd5:

- `crates/viewer/src/evalseam.rs:1764`: `PickMemo`, which the file imports
  at its top and the module that the comment sits in does not.
- `crates/viewer/src/pane/captions.rs:12`: `held_said`, a name that nothing
  in the crate has.

A pull request's lint job skips the viewer's app half
(`--skip-viewer-toolkit`), so only the nightly reads them.
`five-doc-links-in-the-viewers-app-half-do-not-resolve` (closed) says what a
check on each pull request would cost.

**Done when** both links resolve and the gate's workspace pass is clean.

## Closed (2026-12-25)

`held_said` is `waited_said` by now, and the link says so. The other one names
its path, and the sentence around it no longer speaks of an evaluation worker's
memo, which went with PR 10950.
