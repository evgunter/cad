# EMBEDCHART: design problem: a torus band's v extent where the face wraps u

**You are a designer.** Read `docs/prompts/designer.md` in full first. It binds you, including its report format (`## For Ev`, `## For the orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model);
- `work/embedchart/program.md`;
- the row `work/embedchart/a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator.md`, whole body. Its id is historical; the title states the finding.

Read the tree at main `2abdd9c7fa5e64d94e0ec11edbcb5c245b36b4cd`. The lane's probes are on `embedchart/plane-curve-past-reflex-measure` (never merge).

## What needs deciding

The bar rows' torus face is a band. Its outer loop wraps u, so `face_extent` returns `Extent::Wraps` with `within = None` on both axes, and the sheet is Free/Free. The rectangle is never clipped to the band's own v ≤ π/2. A floor cell past the parallel by 1.42e-13 holds none of the face, but `vacuous()` needs one touching edge to cover the whole cell side, and the meridian run on reaches only π/2 + 1.1e-14. It refuses at every depth. The row names two readings:

- **F1, face_extent** (injective.rs ~4298, "a line held on the periodic axis of an extent that wraps is not read"): for an extent that wraps one periodic axis but not the other, keep the boundary's hull on the non-wrapping axis as a Sheet. Then decide the face's side of it from the lines' face sides. The open question: the complement band has the same hull, so how is the side decided soundly at Interval, and what does a band that touches both v-ends, or none, do?
- **F2, vacuous** (~4910, "the edge, not its end, is what the cell is beside"): accept a touching edge that covers part of a side where the cell's interior holds no near boundary. Its hazard: a face coming round an edge's end at a reflex vertex on that side.

Both texts are code docs of EMBEDCHART's, not README or DESIGN clauses. Changing one is ours to decide, unless your answer would change a ratified README/DESIGN clause (check with `git log -S`). Then say so under "For Ev".

## Answer
1. Which reading (F1, F2, both, or another), and its soundness argument at Interval.
2. For F1: the side rule, and every other caller of `face_extent` / `Extent::Wraps` whose behaviour changes (file:line). Is any of them EMBEDWALK's or another program's?
3. For F2: the precise premise that excludes the reflex-vertex hazard, and whether it is decidable from what `vacuous` has.
4. The rows: the 10 bar witnesses must hold at Interval. Add a crossing negative (a band whose complement is the face, or a cell past the parallel that does hold face) and the mutants.
5. Interaction with the notched 4 (EMBEDSMOOTH's joint-enclosure row): does either reading help or hurt them?

Write nothing to main. Push notes only to `embedchart/design-band-extent-<1|2>` if you need to. Report via send_message to "@parent".
