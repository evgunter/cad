---
id: main-red-the-profile-layers-reversed-joint-export-is-neither-carried-nor-listed
kind: issue
title: main red: pncad's every_profile_layer_root_export_is_carried_or_listed fails on profile's reversed_joint, made pub by 56ba8f7e3
status: open
opened: 2026-11-30
priority: P1
cost: E
---


Filed by the SPLICE orchestrator, from its `splice/seam-on-edge` lane (PR 7876), whose diff touches neither `pncad` nor `profile`.

## What

`pncad::all every_profile_layer_root_export_is_carried_or_listed` fails in the PR gate's `test (app)` job (run 46363772901, on PR 7876's merge of main). The profile layer's root exports `reversed_joint`, and the pncad façade neither carries it nor lists it.

`reversed_joint` was made `pub` by `56ba8f7e3` ("LoopAnchor and derive_naming read profile's canonical_loop and reversed_joint", STRUT), so the red is main's and STRUT's to fix: carry it in the façade, list it as deliberately not carried, or make it crate-private if `derive_naming` can reach it without `pub`.

## Done when

The census row is green on main, with the export's disposition stated.
