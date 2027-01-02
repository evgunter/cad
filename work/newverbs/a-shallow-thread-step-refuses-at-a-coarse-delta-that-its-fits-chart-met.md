---
id: a-shallow-thread-step-refuses-at-a-coarse-delta-that-its-fits-chart-met
kind: issue
title: A shallow step of a thread refuses at a coarse tolerance at which it meshed before threads were laid along their flanks
status: open
opened: 2026-12-27
priority: P2
cost: M
---

A rod of radius 3 mm and pitch 1 mm, 1.2 turns, with a square step of depth
`d`, refuses `TessellateError::PinchWedge` where δ is much coarser than `d`:

| δ | refused | meshed |
|---|---|---|
| 1 mm | `d` = 30 µm, 50 µm | 100 µm |
| 0.3 mm | 10 µm | |
| 0.1 mm | 3 µm | |

Each of the refused ones meshed while a wall was laid on its fit's chart (4,998
triangles at 1 mm). The refusal is typed and a finer δ clears it.

**The likely cause, not proved**: an edge is chorded to what its two faces ask,
and a leaning wall asks for far fewer chords
(`crates/mesh/src/chords.rs`, `FaceLattice::speeds`). The two helices of a
shallow step then lie nearer to one another than their chords do to them, which
is the defect of
`work/tesslane/a-thin-arc-bounded-face-refuses-as-corrupt-geometry-at-a-coarse-delta.md`:
nothing sizes a face's boundary by the face's own width. The over-fine edges hid
it. A mend belongs with that row, and not in the leaning chart.

Found by the review of PR 11924. The probes are on
`newverbs/review-thread-mesh-kqwzdp-probes`.
