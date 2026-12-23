# PR 9827's fix pass (two shared edges read as one run)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/section-run-through-junction`, PR 9827. Its head is `cd63dfa40c` (the reviewed head `d95f16bf8d` with main merged in). Merge `origin/main` first.

**The two reviews**, both approve-with-fixes with no MAJOR, on `origin/analysis/reviewer-compare/embed-1222`: `analysis/reviewer-compare/embed/PR-9827-R1.md` and `PR-9827-R2.md` (`git show`). Read both in full; read no other file there. Their probes: `embed/section-run-review-028ffa` (R1) and `embed/section-run-review-090de0` (R2). Their rows are yours to take, adapted. Neither branch merges.

No sampled point was found on the wrong side, by two oracles that share no code with the reading. One finding is code. The rest are conditions nothing pins, and sentences that say too much.

## Code

1. **A spindle sheet reads the run with no guard at its apexes** (R2 M1). `chart_regular` names a cone and a sphere and answers `true` for the rest, and a spindle's chart collapses at both apexes. Give it a spindle arm: `R` strictly inside every latitude either apex may take, as the poles are read. Take the apexes from their one home (`geom_brep::chart_singularity`). Make the match exhaustive, with no `_ => true`, so a new surface kind has to answer. Splines keep their reason. Rows: R2's lemon fixture, up to the apex and past the chart's end, both unread, and one off the apex that is read. Say in the unit's row that the scope reaches a spindle.
2. **A both-shared corner read off one edge alone does not ask `chart_regular`** (R2 N2). Decide it: either the doc's reason covers it, and you say so where that path is, or ask it there as well.
3. **`runs_on` admits every `OnShared::Both` corner because "the corner's reading asked"** (both). The premise is held by convention between two distant functions. Make it hold by type if that is small: the corner carries the fact that its two edges are a run, minted only where `shared_run` said so. If it is not small, assert it at `runs_on`, and say what you left.

## Conditions nothing pins

Each needs a row that goes red with the condition dropped. State the mutant and the row in the PR's table.

4. The **later pieces' advance** in `curve_onward` (R1 MINOR 1): 12 wrong presentations in two fuzz seeds with it gone, and every committed row green.
5. **`R` as grown** (R1 MINOR 2, R2 M2): `chart_regular` asked before the growth turns nothing red. Build a cell clear of the pole whose `R`, grown to the other edge, reaches it. If none can exist, give the argument and say so in the doc.
6. **`apart`'s copies on a torus's `v`** at the two call sites (R1 MINOR 3; R2 N3): R1's `review_a_strand_whose_copy_a_turn_on_is_in_r` does it. For the `u` copies, find a row or say what makes them redundant.
7. **The other edge's other runs held apart, with both edges shared** (R1 MINOR 4, R2's mutant 7): the only red row is the one-shared torus wedge.
8. **The sphere's cusp clause** (R2 M2): the row says "Red if `curve_onward` does not ask the advance", and it stays green, because the far end refuses first. Fix the fixture or the sentence.
9. **"An edge through the pole is refused by its reach"** (R1 NOTE 1, R2 M2): something earlier refuses it. Say what does, or pin the reach.
10. **One committed sampled row** in place of several narrow ones, if it earns it: random runs on a sphere, a torus on both axes and a cylinder, against an oracle that shares nothing with the reading. It must go red on items 4 and 7 and on a flipped side, at a few seconds. Both reviewers have one. Slow set if it is over the bar.
11. **The near-tangent sphere and rod sharing two section splines** (R1 MINOR 5): the pair is refused, correctly, with a second crossing inside the presented cells. Commit it as a negative row, and correct "No row crosses near the junction, since none can be built".
12. **A real body for a cylinder** (R1's new body, R2 M3): the ball and a rod **revolved** about `y` (radius 0.2, turned 0.7 about `z`, moved 0.1 in `x`). Main refuses its sphere/cylinder pair, and here it is `Embedded` in 31 s. Commit it. An extruded rod does not reach the case: say so wherever "ball ∪ rod" is named.

Where a row this unit adds matches `"Local"` or `"Structural"` in a debug string, make it say which guard refused, or show with the mutant that no other guard does.

## Sentences

13. **Both whole solids are `Embedded` on this head**, measured by both reviewers (5,538 and 5,530 splits, about 11 minutes each). Drop the caveat in the row; I do the PR body.
14. `ruled_run` is gone and still cited: `crates/sweep/tests/self_intersection_proves_injectivity.rs:11025, 12028, 12243`, and open rows under `work/`. Sweep `crates/` and `work/`, logs excepted.
15. `shared_run`'s doc: it argues for about 38 lines over one line of code, about guards that live in `graph_read`. Keep there what `shared_run` decides, and move each guard's argument to the guard. Correct "not which surface or curve it is": a read edge continued past its span is bounded by its row's kind (R2 N1).
16. `embedchart/a-spheres-corner-of-two-shared-circle-arcs-…`: its title says "is read by no run" and its new section says otherwise. Close or retitle it.
17. The ragged re-wraps R1 lists.

## Filed, not built

- `walls_run`, `alone_run` and `conic_arc` still take "under a turn" from the edge's kind (both reviews). Add it to EMBEDCHART's row for the one-shared half, which will meet it.
- `reaches_under_a_turn` is a fact of the edge and the chart, computed afresh in every cell (R2 Q7): add it to `embedwalk/every-cell-…`, with a priority on that row.

## Checks

`topo::all` `injective::` at ε 1e-9, 1e-6 and 1e-12, the fast sets of topo and sweep, clippy, fmt, `scripts/run-gates.sh`, `work.py lint`. The rows that ask real bodies, once, at the end. The unit's own lane is still comparing the slow set with main and will send me that; do not run the slow set whole.

Both-reviewer mutants already red stay red: re-run R2's 1 to 10 and your new ones.

Marker: `SECTION RUN FIXED <head>`, at most 90 lines, with each numbered item answered. Then hold the head still.
