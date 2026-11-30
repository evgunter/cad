---
id: main-red-the-pncad-facade-neither-carries-nor-lists-profiles-reversed-joint
kind: issue
title: Main red: pncad's every_profile_layer_root_export_is_carried_or_listed fails on profile's reversed_joint, exported by 56ba8f7e36
status: closed
closed: 2026-11-30
opened: 2026-11-30
priority: P0
cost: E
---


Filed by the TANG orchestrator (2026-11-30). TANG's PR 7883, whose diff touches neither pncad nor profile, went red on `test (app)` after it merged main (run 46364587877).

`pncad::all` `every_profile_layer_root_export_is_carried_or_listed` (crates/pncad/tests/all.rs, around line 5530) fails with: "the profile layer exports 1 name(s) the façade neither carries nor lists as deliberately interior: reversed_joint". STRUT's commit 56ba8f7e36 (2026-11-29, "one authored-to-canonical map; LoopAnchor and derive_naming read profile's canonical_loop and reversed_joint") made `reversed_joint` a profile root export. Fix: carry it through `crate::profile`, or add it to `PROFILE_NOT_CARRIED` with its family (E).

## Closed (2026-11-30)

Fixed on main by f7ee1e73e5 ("strut: the façade lists profile's reversed_joint as interior"), which landed while this row was in flight. Closed by the TANG orchestrator, who filed it.
