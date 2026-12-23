# `ux/mate-implies-tight`: two rows that are red every night

**Rows, one PR each if they turn out unrelated, which I expect:**
1. `work/ux/a-mate-implication-row-reds-at-the-1e-12-tolerance.md`
2. `work/green/main-red-the-viewers-display-budget-table-answers-differently-on-the-nightly.md`

**Row 1.** The answers feed a live feature: a doubly fixed freedom is dropped where one mate implies another (9796). So first say which it is, for the listed pairs that are off by 0 or 1e-15 with nothing far away: does `mate_implies` or `mate_holds` answer `None` where the band could decide, or is `None` honest at 1e-12? If the code is short, fix it there. If the test's floor is wrong, derive it from the band and the size of the poses. Do not loosen a number until it passes. Try to make the fixed test fail by breaking the implication by a little more than the band, at each of the three tolerances. Never answer `Some(true)` for a pair that a pose tells apart.

**Row 2.** It has been red since 12-17 and every viewer PR has carried it since. It belongs to GREEN's track, and nobody is on it: say on the row that you have it. Follow the row's own next steps: print the table on main, diff it with the pinned one, bisect the merges between the nightlies of 12-16 and 12-17, and read what that merge did to the die's tessellation. The nightly's k-lint also reads `diecomposed` at 4154 triangles where it had 3650, which may be the same change. A pinned table is a report and no target. If the new answer is right, re-bless it with that merge's reason in the PR body. If it is worse for no reason, file it on that merge's owner with your evidence and tell me.
