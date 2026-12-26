---
id: main-red-two-turned-torus-rows-also-find-pinch-corners-crossed
kind: issue
title: Main red (slow set): a donut whose torus faces are turned is also told that its pinch corners cross
status: open
opened: 2026-12-26
---

`sweep::all a_torus_is_claimed_once::a_cut_donut_whose_torus_faces_are_turned_is_refused`
and `a_drilled_donut_whose_torus_faces_are_turned_is_refused`
(`crates/sweep/tests/a_torus_is_claimed_once.rs:136`) are red on clean main `520274d0ec5` (hosted, slow set, ε 1e-9; run 51973129117). The bodies are
refused as the rows want (`SeamRegionOvercovered`, times 2), and are told
`PinchCornerCrossed` at their pinch vertices as well, which the rows do not
expect.
