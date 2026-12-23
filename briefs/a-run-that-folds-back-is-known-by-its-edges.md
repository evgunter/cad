# Unit: a run that folds back on itself is known by its edges, not by a zero area

Common brief: `briefs/implementer-common.md`. Branch `scalar/a-run-that-folds-back-is-known-by-its-edges` from `origin/main` as you find it. File the unit's row on your branch, from "What is wrong" below, as a child of `a-mean-width-or-thickness-is-not-a-distance-margin`: id `a-run-that-folds-back-is-known-by-its-zero-area-and-an-errors-text`, P1, M.

**What is wrong.** When the Boolean's joiner closes a ring run with a chord (`boolean::join::ring_run_ccw`), the run may enclose nothing: it goes out along one edge and back along the same place. Which face goes on which side is then a fact that the operation already holds, a tie (`PierceRingRecord::ties`) or a glued slit. Today the joiner finds this out by measuring:

- it divides the run's area by its perimeter, and asks the tie only where that reads Zero. A mean width decides nothing against ε (DESIGN `[intrinsic.epsilon]`), and a tie holds only two germs' order at one vertex, so it says nothing of where the run goes next;
- with no tie it raises a desync, and `pinch_ray_refusal` and `glued_slit_roles` then compare that error's *text* to choose the slit's order.

**What to build.** Ask the structure first, before any area. Walk the run once, and leave out

1. null edges;
2. each edge that the run goes along both ways;
3. two chords that one join minted along one segment, where both are on the run (the joiner has that list in hand, `minted`, and drops it).

If what is left is one edge that lies in the same place as the chord about to be minted, the run encloses nothing, and its order is the record's: the tie's, or the glued slit's. Otherwise `2·A/P` decides, as today. *Same place* is decided from keys: two straight edges with the same two end point keys are one segment. A curved edge also needs the same section curve; where you cannot show that from what is stored, the run is not "folded back", and takes today's path.

A type, not a text, then carries "this run encloses nothing" from where it is found to where the slit's order is read, and a Zero area with no such structure is a refusal of its own.

## What is known

Three designers weighed this, and one ran the test in the kernel on part of `topo`'s integration tests (`briefs/fork-loops-direction/round-3-reports/A.md`, question 5; read B's and C's question 5 as well). On planar runs: all 170 that read Zero (102 with a tie, 68 without) come down to exactly one edge, which is straight, with the new chord's two end point keys. None of 36 definite runs with a tie does. Without step 3, 33 of the first 77 tied runs kept two extra edges. It did not check a curved edge left over, nor every slit run, nor the wall and quadric closings.

## Done when

- no verdict moves, on `topo` and `sweep`, at the three ε. If one does, stop and show me the pose;
- you have counted, over those suites, the runs that read Zero and do *not* pass the structural test. I expect none on a plane. For each one say what it is;
- the comparison of an error's text is gone;
- a row builds a run that folds back, for a tie and for a slit, and reddens if any of the three steps is dropped; another holds a run that leaves a tied germ and encloses a region, and reddens if the tie answers for it;
- the module docs of `join.rs` and `loop_winding.rs` say how it works now.

Leave the other readers of `loop_winding` alone. What replaces `2·A/P` is an open question to Ev (the PR titled `[ev] scalar: which way a loop turns`), and this unit stands whatever the answer. Coupled lane: `scalar/a-mean-width-is-not-a-distance-margin` (the `profile` crate and one door of `topo`).

Review: letter M, one reviewer, in full. A wrong order here puts the material on the wrong side.
