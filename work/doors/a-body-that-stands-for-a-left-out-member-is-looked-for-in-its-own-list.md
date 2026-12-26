---
id: a-body-that-stands-for-a-left-out-member-is-looked-for-in-its-own-list
kind: issue
title: A body that stands for a left-out member is looked for in the same list only, so a group around it changes what a pattern brings in
status: open
opened: 2026-12-25
priority: P2
cost: E
---

Found by the review of PR 10938 (its probes `c1` to `c5`). `[…P less P1, sh1]`, `sh1` the shell of `P1`, gets the grid less `G[1,0]` alone when `P` is patterned, since the shell stands for `P1`. Where the family's entry stands in a group beside the shell, `[[…P less P1], sh1]`, the grid leaves out every copy of `P1`: 18.46 cm³ against 22.46.

**Cause.** `Planning::left_out` (`crates/viewer/src/lists.rs`) looks among the other entries of the same list. What stands in the lists that show this one, with no placement between, stands there too.

**Closes when** both spellings give one product, with a row for each.
