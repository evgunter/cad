---
id: main-red-an-undecided-axis-signs-leaf-is-a-sliver-at-1e-6
kind: issue
title: Main red at 1e-6: the leaf at an undecided axis sign stops as a sliver, and the row pins the budget
status: open
opened: 2026-12-27
priority: P2
cost: E
---


`m10_3_driver_interval::an_undecided_axis_sign_reaches_the_driver_as_a_cue_to_bisect` (`editor-core`) is red on main at
ε = 1e-6, in the nightly of 2026-12-27 (run 52062352842, `654cfd53fa`), and on main `4c95acf205e` alone (run
52064943523). It passes there at the default ε.

```
assertion `left == right` failed: below the certified floor a leaf is a flip or spends the budget:
SliverTerminal { predicate: "profile::Gate::PathJunctionTurn" }
  left: SliverTerminal
 right: Budget
```

The row takes two endings for a leaf below the certified floor, a flip or the budget. At 1e-6 one leaf ends as a sliver.
Not bisected, and whether a sliver is a right ending there is not judged. What the row pins is
`a-hop-whose-axis-changes-sign-inside-the-box-gets-no-flip-verdict`'s.

**Done when** the row passes at 1e-6, or says why a sliver ends such a leaf.
