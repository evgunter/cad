---
id: a-face-presented-in-no-cell-of-its-window-passes-silently
kind: issue
title: A face presented in no cell of its own window passes silently
status: open
opened: 2026-12-19
priority: P3
cost: M
---


## Finding

The pair walk on main (`crates/topo/src/injective.rs`, `sheets` and `certify_pair_in`) reads a face through its extent (`face_extent`). A cell that `sheets` reads as `Missed` is presented as `Vacuous`, holding none of the face. So the extent holding the face is a premise of every cell reading, and nothing downstream checks it.

This was measured on the corner-readings prototype (`86914329a` with no gates, which is main's walk) with the revolved ball's two lunes. The lane's report is `lane/round14-pin-1334.md` on `analysis/design-fork/oneround-corner-readings` (17c48b9af95).
- Shift one lune's extent by half a turn, onto the other lune's half: the verdict still reads "holds". `certify_pair_in` certifies at depth 1, in 1 split instead of 61.
- Make one lune's extent empty: the verdict still reads "holds". `certify_pair_in` certifies at the root, with 0 splits.

On the revolved ball the answer "holds" is true, so the verdict is not wrong there. Both designers of the corner fork read it so (round-17/{A,B}.md). But a face that no cell ever presents passes silently, where fail-loud would refuse it.

## What would close it

- **The fail-loud form**, the designers' proposal and not yet weighed: refuse a face as structural when its extent and lines leave it presented in no cell of its own window. Under that form both mutants above read as refusals, not "holds".
- **The extent-trust check:** run the two mutants on the three ball guards, which are crossing bodies. If any guard then reads embedded, a corrupted extent certifies a crossing. That would make this a soundness issue rather than a fail-loud one.
- **A coverage check:** `one_sphere` ("two faces of one sphere meet only on what they share") now certifies the lune pair at the root without reading extents. Confirm that the suite has a body whose two faces of one sphere overlap and must not read embedded. If none does, add one.

## Pins

Two rows from the corner unit guard the extent itself: row 2's extent clause (each lune's mid-meridian lies in its own extent on some turn copy and in the other's on none) and the `sheets` row 3. They land with that unit.
