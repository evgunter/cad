---
id: the-aligned-arms-separation-fallback-has-no-row-it-alone-decides
kind: issue
title: The aligned arm's separation fallback (faces_stand_apart after the faces' own reading) decides no pair that any row holds, so removing it turns nothing red
status: open
opened: 2026-12-21
priority: P3
cost: E
---


Found by PR 9693's second fix pass (head `1199238c00`). Signed: BOXFINISH orchestrator.

`census.rs` `aligned_area` reads an aligned pair's shared area through `same_side_overlap`. Where the region door reads the area only less the holes of either face (`AreaUnread::Deduced`), the faces' own reading (`face_interiors_meet`) answers at the band. Only after both does `faces_stand_apart` run: the separation reading, a cover reading, at the band and both faces' own error, and in the plane at the band and both pads (`sweep_pad`).

Since the faces' reading took over the brick-in-a-hole case, the lane's mutant that removes this fallback turns no row red. Every body where "apart" mattered is now answered before it. So the fallback is code that decides output and that no row holds.

Two coherent ends:
- Build a pair that only the separation decides, which means a cause other than `Deduced` whose faces lie clear by more than band + 2 pads, and pin it. That keeps the fallback, with a reason.
- Show that no such pair exists (the region door does not escalate on faces that far apart for any other cause), and delete the fallback and its doc paragraph.

Either way, `aligned_area`'s doc ("What 'apart' is here") says which.
