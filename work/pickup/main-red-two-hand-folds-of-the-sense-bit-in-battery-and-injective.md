---
id: main-red-two-hand-folds-of-the-sense-bit-in-battery-and-injective
kind: issue
title: face_normal's no_source_file_folds_the_bit_by_hand is red on main: an unnamed fold of the sense bit in sweep/src/blend/battery.rs (axis) and in topo/src/injective.rs (1.0)
status: closed
opened: 2026-12-03
pr: 9305
closed: 2026-12-14
---



Filed by the `a-pierces-normal-is-read-on-the-value-channel` lane,
2026-12-03.

## What

`topo`'s `face_normal::tests::no_source_file_folds_the_bit_by_hand` is
in the slow set, so the fast gate on main does not run it; hosted CI ran
it on PR 8165 (run 47272886739, the slow rows of the files a PR edits)
because that PR edits `crates/topo/src/face_normal.rs`. It reds on two
files the PR does not touch:

```
hand folds under a face's sense bit that are not sanctioned scalars: [
    (("crates/sweep/src/blend/battery.rs", "axis"), 1),
    (("crates/topo/src/injective.rs", "1.0"), 1),
]
```

Both files were last changed on main on 2026-12-03 and 2026-12-04 by
other lanes (`git log -2 -- <file>`); the row's own body and
`test_utils::source` are unchanged by PR 8165.

## What it asks

Each hit is either a normal folded by hand, which goes through
`OutwardNormal::from_chart` or a `face_normal` door, or a genuinely
signed scalar, which joins the row's sanctioned list with what it
negates. Not decided here: the lane that wrote each fold knows which.

## Closed (2026-12-14, PR 9305)

Both sites fold through their doors: `battery.rs`'s `plane_normal` via `geom_brep::OutwardNormal::from_chart`, and `injective.rs`'s `turn_read` via `face_normal::chart_outward_normal`. Duplicate of GREEN's `main-red-two-topo-source-gates-name-files-again-after-their-rows-closed`, closed with it.
