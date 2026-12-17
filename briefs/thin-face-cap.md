# EMBEDCORNER: thin-face-cap (implementer brief, trace first)

- **Branch:** `embedcorner/thin-face-cap`, from `origin/main` (`8bb750d9d5` or later).
- **Common terms:** `briefs/duet-common.md` is binding.
- **Review tier: DUAL, letter M.** A strip presentation certifies.

**Unit:** `work/embedcorner/a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget.md` (P1, M). Read it whole, including "Decided (2026-12-13)" and "The slab's caps no longer stand first (2026-12-15)".
- The 12-13 design fork found the tight rim's witness is a slab exactly K·ε thick, on the band's edge; the strip arm already reads any width the band can decide. Decided there: a strip middle's rise is read as a sign; two faces that share nothing are one bracket in the distance walk (now landed by EMBEDWALK's slab-caps); witnesses built exactly on K·ε move off the edge or assert the typed refusal.
- The 12-15 measure, with the slab bracket carried onto `embedgate/gate` `9cc11090d2`: `review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner` (f = 1.002, K = 10) and `fillet_h6_cap_rim::the_cap_rim_arm_is_unreachable_on_both_sides_of_the_crossover` (K = 3) still refuse `Budget(Pairs)` on `1v1`/`6v1`, which share an edge: a cap and a thin face along one edge.

**Trace first.** On main merged with `origin/embedgate/gate` (the slab bracket is on main now), trace `1v1`/`6v1` to the exit and the width that decides it. Then:
- If the thin face is wider than the band at that cell and is unread, fix the presentation.
- If its width there is in band by construction (K·ε exactly, as the fork found for the slab), the decided answer is that the witnesses move off the edge or assert a typed refusal, not a new reading. Do that (test-only), and report.
- If neither fits, stop and report: that is a design question.

**Guards to pin**: every guard your soundness argument rests on, each with a mutant and a red row.
