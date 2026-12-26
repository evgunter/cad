---
id: the-open-verb-menu-places-every-verb-on-each-frame
kind: issue
title: The open verb menu places every verb on each frame for a row with an expression
status: open
priority: P3
cost: E
opened: 2026-12-26
---

`step_rows_ui` (`crates/viewer/src/pane/profile.rs`) draws the open verb menu
by walking `Verb::ALL`. Where the row has an argument that an expression
drives, it works out each verb's whole placing (`reverb`), to say whether
picking that verb would drop the expression. It does so again on every frame,
and a placing previews the loop many times.

Measured in the review of PR 11420, in an unoptimized build, for one frame:

| Steps before the row | main | PR 11420 at d91f13a |
|---|---|---|
| 4 | 0.23 s | 0.45 s |
| 12 | 0.39 s | 0.51 s |
| 30 | 0.78 s | 0.61 s |

No optimized build was measured.

**Fix.** Compute it once, when the menu opens.
