---
id: a-sliver-disc-less-a-tangent-bore-leaves-its-two-seam-lines-unrecorded
kind: issue
title: A thin disc less a bore tangent inside its rim leaves the two seam edges on one line at the tangent point unrecorded, so the at-rest gate refuses it
status: open
opened: 2026-12-12
priority: P2
cost: M
---


Found by EMBEDCORNER's `embedcorner/coincident-tie-to-gate` (PR 8844).

**Witness:** `crates/sweep/tests/review_4831_probes.rs`
`p10_the_sliver_family`, at `h = 3e-5`, `A ∖ B`, default ε. A is the disc
of radius 2 extruded `[0, h]`, and B is the cylinder of radius 1 about
`(1, 0)` through it, tangent inside A's rim at `(2, 0)`. Both seams lie
on the vertical line through `(2, 0)`. The difference refuses
`ResultInvalid { UnrecordedContact { EdgeEdgeOverlap } }`: "two edges
overlapping along a length at (2.0, 0.0, 0.0)". The row pins no refusal
at this `h`. Measured with the row reporting every `h` (2026-12-12), `A ∖ B` refuses
this way at these `h`; every other op, and `A ∖ B` at every other `h`
outside the sliver windows, builds:
- default ε (1e-9): 3e-5, 1e-5, 3e-6, 1e-6;
- ε 1e-6: 1e-3, 1e-4, 3e-5;
- ε 1e-12: 1e-6.

No window in `h/ε` separates them. The row now admits this refusal for
`A ∖ B` alone and cites this row there.

**Why now.** Tier 3 now hands two edges that leave a vertex along one
line to the at-rest gate, which refuses any such pair no record backs
(DESIGN `[topology.tiers]` item 3, PR 8208). Before that, tier 3 passed
the pair silently (`Settled::StraightPair`) and no gate read it. So the
difference shipped two coincident seam edges with no edge–edge record.
PR 5967 rules that a record and nothing else backs them.

**Owed:** the Boolean records the two seam edges it leaves on one line
here. Or, if they should be one edge, it joins them. Which of the two
it is has not been read.
