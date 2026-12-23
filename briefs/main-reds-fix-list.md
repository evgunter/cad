# PR 9825: the fix list, from its review

The review is `review/PR-9825/report.md` at `386c9e88ab` (`oneround/review-main-reds-aeff7ab9`), on the frozen head `9752c4817d`. Read it in full. It found no wrong answer: no false `On`, no false `Off`, no body lost, and every newly answered arc passes the exact oracle.

**M1, taken; already yours at `b906976722`.** The far-root row is restated and its 60 arcs pass the oracle. Nothing more, but the body says that the frozen head was red on it.

**m1, taken: the README's sentence is made to say what it can only mean.** C5 (PR 9733, approved today) says "A run with a point in the gap, an end included, or whose certificate did not finish, joins neither way". Read to the letter no root is ever clear of an end: a run from a root, which is on the surface, to a point decided off it passes through the gap on the way, by continuity. So the sentence speaks of runs with no point decided off. Write that, in `crates/geom-brep/README.md`:
> A run with a point decided off the other object is not joined. One with no such point, and with a point in the gap, an end included, or whose certificate did not finish, joins neither way, and a root whose place turns on such a run escalates over it.

Put the continuity argument in the PR body, under a heading of its own, and say that it decides nothing PR 9733 left open. I tell Ev.

**m2, taken: read the run widest piece first.** Your walk is depth first, so one half in the gap can spend all 64 pieces while the other half is 41ε off, and the answer depends on which way the carrier runs. Read it level by level: each level's pieces go through `bisect_within` on the ONE shared budget, and what a visit would halve goes to the next level. No change to `geom_core::bisect`. Then:
- the kept diagnosis is the widest gap piece's, which names the same point from either direction;
- lift the review's row `a_run_off_past_a_stretch_in_the_gap_reads_alike_from_either_end`;
- rerun the review's count (runs truly off, still `Uncertified`; runs that differ when the carrier is reversed), at three ε, and give before and after. If some remain, the doc says so in the words "found within the budget", never "anywhere";
- the torus counts may move again. Say why, or say that they do not.
If the level order loses an answer the depth order gave, stop and send me the run.

**m3, taken.** One row pins which diagnosis is quoted. The mutant that keeps the last one goes red.

**m4, taken.** Retitle and rewrite the PR 9017 item: the reading is data-independent still, and a pinned tail list is stale. If the list is the only fault, re-pin it here and close the item.

**n1, n2, taken.** Two ulps, not one. `cut_cylinder`'s sum: find the 6, or write that they are unattributed.

**n5: SPLICE's PR 9793 rewrites the same function.** It deletes the fold of a gap end to `Off`, which is right and stays out of your diff. It keeps the stop at the first gap, which yours removes. I tell its orchestrator. Whoever lands second merges both rules: a gap point, end or middle, is kept and the walk goes on; `Off` is a point decided off and nothing else.

**Style.** S2, S6: the enum's variants say what the walk found within its budget, once, and the function doc points at them. S7: rewrite the list so that each item reads aloud. S5: if the level walk leaves the fourth arm unreachable, let its shape say so. S4: one line at the caller that the order is a cost and not an answer. S3 goes with PR 9793. S8, S1, S9, S10: nothing further.

**n3, n4, n6, n7: no change.** n6 is answered by m2's figures.

**Before the fix pass: the PR 9446 item.** The review could not settle whether a union whose answer depends on operand order is a moved count or a wrong answer. Settle it first, by hand or by tier 3 on both results. A wrong answer is P0 or P1: tell me at once, and do not bury it in this PR.

**Owed from my last message:** `priority` and `points` or `cost` on each filed item; the body's line that lane commits carry a co-author trailer.

**Runs.** geom-brep's default set, the slow rows the diff names, the torus rows, the revalue rows and the sweep row, at three ε; clippy, fmt, `run-gates.sh`, `work.py lint`. Merge main first. Push once; send me the head and at most 40 lines. The same reviewer reads the delta.
