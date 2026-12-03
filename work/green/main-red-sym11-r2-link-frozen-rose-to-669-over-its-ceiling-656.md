---
id: main-red-sym11-r2-link-frozen-rose-to-669-over-its-ceiling-656
kind: issue
title: Main red: sym11's exact-channel ceiling row reads r2_link frozen 669 over its pin of 656 at c4a838e7e
status: closed
opened: 2026-11-30
priority: P0
cost: E
refs: [a-whole-kernel-ledger-pin-is-moved-by-any-pr-and-seen-only-nightly]
closed: 2026-12-03
pr: 8109
---


Filed by the TANG orchestrator (2026-11-30), from TANG's capped-tube lane, which found the red on PR 7865's sym-instrument job.

`editor-core` `sym11_exact_channel_rows::sym11_the_exact_channel_never_contradicts_past_the_ceiling` reads `r2_link` frozen 669 against its ceiling 656. The red reproduces identically on a clean origin/main worktree at c4a838e7e. It passes on that branch's older base, so a commit in the 106 merged on main between them moved it. Bisect the 106 commits, then either re-cut the pin from measurement with the commit that moved it named, or fix what that commit moved. The ciw row in `refs` holds the class: a whole-kernel ledger pin moved by any PR and seen only by the sym job or the nightly.

## Done (2026-12-03, GREEN U24, PR 8109)

**The commit is TANG's PR 7880 (`dc6604a106`, `tang/tangent-witness-limb2`).** Bisected over main's first parents in hosted CI, with `r2_link`'s ceiling set to 0 so each probe printed its counts. `20dc54cd70` and `a034a29df3` (7880's first parent) read frozen 656. `dc6604a106` reads 669, and at ε = 1e-9 symbolic 805 and numeric 929 are unchanged on both sides.

**Judged an expected consequence, not a regression.** 7880 reads the tangent certificate's witness through C2's limb 2 and its touch as one signed separation. The forms those reads build add thirteen nodes that freeze into indeterminates. No decision moved: no theorem went numeric, and no symbolic answer was lost.

Main was already green on the row. PR 7923 (`0d7d0166be`) raised the ceiling to 670 for its own within-band reader, and said only that this "covers main's 668 too". PR 8109 keeps 670 and rewrites the pin's doc so it names 7880 for 656 → 669. The duplicate `main-red-sym11s-link-freezes-669-forms-against-a-ceiling-of-656` is closed into this row.
