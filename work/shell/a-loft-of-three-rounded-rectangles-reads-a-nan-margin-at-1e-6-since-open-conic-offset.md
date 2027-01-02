---
id: a-loft-of-three-rounded-rectangles-reads-a-nan-margin-at-1e-6-since-open-conic-offset
kind: issue
title: A loft of three rounded rectangles stops on an invalid margin at 1e-6, since PR 12078
status: open
opened: 2026-12-30
priority: P2
cost: M
---


`crates/step-import/tests/a_lofts_cap_rim_is_its_walls_row.rs`,
`a_loft_whose_walls_overshoot_their_sections_round_trips`, has been red at 1e-6
since **SHELL PR 12078** (an open conic's offset, merge `56f1beb5163`). It was
bisected over main's first-parent merges between the 12-29 and 12-30 nightlies:
the merge before it (`7cb36224c6b`) passes, and the merge fails. Main `286141ec3fb`
(2026-12-30) reads the same:

```
three rounded rectangles builds: whether two walls between loft sections 1 and 2 lie flat where the corner between them turns from convex to concave is undecided: margin is invalid (NaN or a refused enclosure) against the ambiguity band (1e-6, 9.999999999999999e-6). Recourse: check the operation's inputs upstream, then move the geometry; an unreadable margin may indicate a kernel bug worth reporting
```

At 1e-6 the row lets this loft stop as `LoftError::NotFinished`, since that run
cannot tell its shallowest creases from tangencies. It now stops on an invalid
margin instead, which the message itself says may be a bug. It passes at 1e-9 and
the least ε. What in that PR reaches a loft's wall pair is not read.

GREEN (lane C, round 17) pinned the row at 1e-6 on those words.

## Done when

The loft builds or stops as not finished at 1e-6, with no invalid margin, and the
pin comes off.
