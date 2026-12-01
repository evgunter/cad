---
id: main-red-sym11-r2-link-frozen-rose-to-669-over-its-ceiling-656
kind: issue
title: Main red: sym11's exact-channel ceiling row reads r2_link frozen 669 over its pin of 656 at c4a838e7e
status: open
opened: 2026-11-30
priority: P0
cost: E
refs: [a-whole-kernel-ledger-pin-is-moved-by-any-pr-and-seen-only-nightly]
---


Filed by the TANG orchestrator (2026-11-30), from TANG's capped-tube lane, which found the red on PR 7865's sym-instrument job.

`editor-core` `sym11_exact_channel_rows::sym11_the_exact_channel_never_contradicts_past_the_ceiling` reads `r2_link` frozen 669 against its ceiling 656. The red reproduces identically on a clean origin/main worktree at c4a838e7e. It passes on that branch's older base, so a commit in the 106 merged on main between them moved it. Bisect the 106 commits, then either re-cut the pin from measurement with the commit that moved it named, or fix what that commit moved. The ciw row in `refs` holds the class: a whole-kernel ledger pin moved by any PR and seen only by the sym job or the nightly.
