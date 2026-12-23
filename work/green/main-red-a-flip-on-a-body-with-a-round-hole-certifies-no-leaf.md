---
id: main-red-a-flip-on-a-body-with-a-round-hole-certifies-no-leaf
kind: issue
title: main red: the flip row on a body with a round hole certifies no leaf short of the crossing
status: open
priority: P2
cost: M
opened: 2026-12-23
---

`witness_premises_rows::a_flip_on_a_body_with_a_round_hole_is_refused_named`
fails at `crates/editor-core/tests/witness_premises_rows.rs:415`, "no leaf
short of the crossing certifies". It is in the slow set, so no PR's fast jobs
run it.

## Evidence

- Red on main at `53d7acffb3` (2026-12-23), probe run 51316921739, at the
  default tolerance.
- Red at the same assertion on PR 9530's branch at `0ea74a8cfd`, which has that
  main merged in, probe run 51314618871.
- Green on PR 9530's branch at `574ec731a2`, whose main is `9a65ba042d`, in the slow
  set of run 51280850259.
- PR 9850, which edits this row, reports every slow row it edits green at its
  final source `2d39265bc5` except the two rosters.

So a merge between `9a65ba042d` and `53d7acffb3` moved it. It is not bisected.
The merges in that range that change library source, in order: 9890, 9771,
9978, 9970, 9969, 9957, 9987, 9853, 9889, 9951, 9832, 9774, 9949, 9878, 9981,
10019, 9966, 9962, 9989, 9850, 9880, 9985, 9799, 9912. PR 9850 is among them
because its passing run was on its branch, before it met the rest.

`a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners`
(closed) is about the same row, refused then on the pair budget. Whether this is
the same cause is not established: the failing run prints no leaf's reason.

## Next

Print `verdict.refused()`'s reasons in the assertion's message, so the next red
says why no leaf certifies, and bisect the merges above with a named probe.
