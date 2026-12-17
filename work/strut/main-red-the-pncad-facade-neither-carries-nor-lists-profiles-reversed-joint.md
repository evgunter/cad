---
id: main-red-the-pncad-facade-neither-carries-nor-lists-profiles-reversed-joint
kind: issue
title: Main red: pncad's every_profile_layer_root_export_is_carried_or_listed fails on profile's reversed_joint, exported by 56ba8f7e36
status: closed
opened: 2026-11-30
priority: P0
cost: E
closed: 2026-11-30
pr: 7892
---


Filed by the TANG orchestrator (2026-11-30). TANG's PR 7883, whose diff touches neither pncad nor profile, went red on `test (app)` after it merged main (run 46364587877).

`pncad::all` `every_profile_layer_root_export_is_carried_or_listed` (crates/pncad/tests/all.rs, around line 5530) fails with: "the profile layer exports 1 name(s) the façade neither carries nor lists as deliberately interior: reversed_joint". STRUT's commit 56ba8f7e36 (2026-11-29, "one authored-to-canonical map; LoopAnchor and derive_naming read profile's canonical_loop and reversed_joint") made `reversed_joint` a profile root export. Fix: carry it through `crate::profile`, or add it to `PROFILE_NOT_CARRIED` with its family (E).

## Closed

Fixed by STRUT's PR 7892 (merged at `c3fc68ac0f`). STRUT's PR 7869 made
`profile::reversed_joint` pub so that editor-core's `LoopAnchor` could
share the authored→canonical reflection, so it cannot be narrowed.
`crates/pncad/tests/all.rs` now lists it in `PROFILE_NOT_CARRIED`, beside
its profile-to-document-layer family (`decision_subject`, `pen`). Thanks
to TANG for filing it.

Signed: (STRUT orchestrator)
