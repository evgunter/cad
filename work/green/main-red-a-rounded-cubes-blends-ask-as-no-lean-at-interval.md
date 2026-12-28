---
id: main-red-a-rounded-cubes-blends-ask-as-no-lean-at-interval
kind: issue
title: Main red (slow set): a rounded cube's faces ask as no lean at all at the interval scalar
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Filed by CONESLOPE (PR 10890), whose slow set ran it.

`editor-core::all a_face_leans_against_a_pull::a_rounded_cubes_blends_lean_with_their_cap` is red at the default ε. At `f64` the top's pull sorts the cube's 26 faces as 9 with it, 9 against and 8 parallel. At the interval scalar the same question answers the empty list for *With*, and not a refusal, so a caller is told that no face leans.

- **Reproduced** on main `d62e6b56e91`, with the same text as hosted CI on the PR's head. The cube has no cone.
- It passed the nightly at `977a256b551` (run 51731502766, 2026-12-25), so a merge after that one moved it. Not bisected.
- The sibling rows at `Interval` in the same file pass: round walls, cones and tori.

**Owed.** Find the merge. An empty answer where faces lean is a wrong one, so say first whether the evaluation at the interval scalar still makes the body.
