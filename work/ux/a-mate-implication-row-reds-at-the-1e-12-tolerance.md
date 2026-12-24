---
id: a-mate-implication-row-reds-at-the-1e-12-tolerance
kind: issue
title: the row over random pairs of mates is red at a tolerance of 1e-12: 1651 of its judgements
status: closed
priority: P2
cost: E
refs: [9796, 9810]
opened: 2026-12-23
branch: ux/mate-implies-tight
closed: 2026-12-23
pr: 9981
---

`rv_random_pairs_are_implied_only_where_every_pose_holds`
(`crates/editor-core/tests/one_mate_implies_another.rs:314`) passes at the
default tolerance and at 1e-6 and is red under `CAD_TOLERANCE_EPS=1e-12`:

```
1651 wrong: [
  "3: Direction ... implies Direction ... None, off by 1.5e-15",
  "67: holds Some(false) off by 7.7e-14",
```

The PR that brought the row in (9796) and the code it reads
(`editor_core::mate`) are the same on main as where this was run, so the
nightly's 1e-12 lane is red with it.

The row calls a pair wrong where an answer is `None` or `Some(false)` and the
worst miss it measured is under a fixed 1e-13. At 1e-12 the band's own floor is
near that, and the row draws bodies as far as 50 from the origin, where the
rounding of a composed pose is of the same size, so `None` may be the honest
answer there. Some of the listed pairs are off by 0 or 1e-15 with nothing far
away, though, and are answered `None` all the same.

## Fix

Find whether those near pairs should be decided at this tolerance
(`mate_implies`, `mate_holds`); if they cannot be, state the row's floor off
the band and the size of the poses, and not as a number.

## Closed (2026-12-23)

PR 9981. Both were wrong. The doors read a mate through frames built, inverted
and composed, whose rounding passes the tolerance at 1e-12; they now carry the
pose once and compare. And the row's floor was a fixed length, which is now the
band's own edge. The two viewer rows that are red at 1e-12 are
`two-offers-of-one-mate-are-red-at-the-1e-12-tolerance`.
