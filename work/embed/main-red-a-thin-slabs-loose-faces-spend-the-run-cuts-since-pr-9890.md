---
id: main-red-a-thin-slabs-loose-faces-spend-the-run-cuts-since-pr-9890
kind: issue
title: Main red (slow set): a mirrored thin slab's loose pair spends its run cuts where a bracket is pinned, in both slab tests, since PR 9890
status: open
opened: 2026-12-23
priority: P2
---

## Finding

Two rows of `sweep::all`, both in the slow set, are red on main:
- `a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose`
- `a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose_at_interval`

Both fail in `the_loose_pairs`
(`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`), at the
default `ε`, on the same pair:

```
assertion `left == right` failed: loose pair 1 of the slab 1.002 wide reads
Refused(Budget { stop: RunCuts { max_run_cuts: 4096 }, a: FaceKey(2v1), b: FaceKey(4v1) })
```

The row pins that pair as `Loose` (refused with a bracket whose high end is
the pair's true distance). It now reads `Spent` (stopped on its cuts, with no
bracket). The pair is refused either way, so this is a lost reading, not a
wrong verdict.

## The merge

Built and run at opt level 1, on Linux x86-64, with only this file's rows:

| commit | | both rows |
|---|---|---|
| `68b1458c85` | PR 9896's merge | pass |
| `53596a168e` | PR 9890's merge, "a moved body's trim is placed at its own error" | fail |
| `c1f5d9078f` | main, 2026-12-23 | fail |

Other pull requests merged between the first two, but in the sources of the
kernel crates (`geom*`, `topo`, `profile`, `sweep`) they change one line each
in three files: two doc comments and a test module. The nightly on
`d35fffba5b` (2026-12-23), which holds neither merge, passed both rows at the
default `ε`. They were not run here at the other `ε`.

The pair is a mirrored slab's, so PR 9890 changes how its trims are placed:
they were read at the band and are now read at their own error. Why that
costs this pair its bracket is not traced.

A pull request's hosted checks run only the slow rows it adds or edits, so
none showed this. Found by EMBEDGATE's lane on PR 9990.

## What a fix needs

Find why the pair spends its cuts now. `Row::spent` already pins three pairs
that spend theirs, so re-pinning this one is possible, but only
once it is known that the finer placement is right to cost it. Then run both
rows at the three `ε`.

## The bracket is back; the cuts are not (PR 9959)

A part's spent budget now carries its bracket
(`EngineRefusal::BracketBudget`), and this pair's is `[9.9999993e-9,
1.00404e-8]`: its high end is the pair's true distance. So both tests judge the
bracket, whichever refusal shows it, and no pair is pinned as spent.

What is left here is the cost: the pair takes 4,096 cuts where it stalled
sooner before PR 9890, and why is still not traced.
