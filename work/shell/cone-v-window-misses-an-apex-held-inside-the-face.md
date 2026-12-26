---
id: cone-v-window-misses-an-apex-held-inside-the-face
kind: issue
title: replace_face's cone v-window is its boundary's alone, so a cone face holding its apex inside, off its boundary, reads a window that misses the apex
status: closed
opened: 2026-10-31
closed: 2026-12-24
priority: P3
cost: E
---

Found by FRUSTUM's sweep (the shape: a cone face's `v` window and
whether it reaches the apex).

`crates/topo/src/replace_face.rs`, `group_cone_v_window`: the window
is the hull of the boundary edges' `v` ranges, read by the offset's
apex decision (`offset_apex_window`). A cone face can hold its apex
inside with none of its boundary on it: a cap bounded by one circle,
no seam, whose loop winds once about the axis. Then the window's near
end is the rim, not the apex, and the apex decision reads the wrong
end.

No row builds such a face through a kernel door (a revolve keeps an
apex vertex on a cone face that reaches its apex, and merging its
halves keeps the vertex and a seam, where the boundary's range takes
the apex's `0`; booleans were not checked), but the
construction API does: `clearance::cone_window`'s `cone_cap` fixture
is one. `clearance::winds_nowhere` is the reading that tells the two
apart (the joint elements of all the face's loops compose in total to
the identity with no reset; the argument is at `window_of`'s cone
arm); the fix is that reading here, widening to the apex where it
fails, plus a row offsetting the cap. Moving that reading out of
`clearance` to a shared home is
`work/splitdoor/cone-axial-window-widens-a-seamed-frustum-to-its-apex.md`.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).

## Closed (2026-12-24, tracker clean-up): merged into `cone-v-window-reads-a-boundary-arc-as-its-whole-conic`

Both are about the window that `group_cone_v_window` reads, one time too
wide and one time short of the apex, and one lane would do both.
