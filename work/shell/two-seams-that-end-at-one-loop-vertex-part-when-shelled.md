---
id: two-seams-that-end-at-one-loop-vertex-part-when-shelled
kind: issue
title: "a tee cut across its loop and glued back does not shell: two seams that end at one vertex of the loop land apart"
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by the review of `shell/marched-moved-edge` (PR 10381).

A tee (run of radius 10 mm, branch of 6 mm, its seam turned 0.3 rad) cut by the
plane `z = 1.3` mm and united again. The cut leaves a vertex on the loop where a
line of each wall ends, one on the run and one on the branch. Shelled by 1 mm it
refuses `VertexDisagreement` with a gap of 0.226 mm: each line keeps its own angle
on its own wall, and the two cross the inset walls' loop at two places. Nothing
of the solid says they should meet.

A fix lets the vertex part in two, an edge of the loop between them. It is the
converse of two corners that pass each other
(`a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses`).
