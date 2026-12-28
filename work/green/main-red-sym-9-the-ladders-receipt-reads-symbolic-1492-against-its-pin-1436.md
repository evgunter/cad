---
id: main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436
kind: issue
title: sym_9's receipts are re-pinned, and the merges that moved them are unnamed; `frozen` is not pinned
status: open
opened: 2026-12-05
priority: P3
cost: M
---


**Reported, not re-measured here.** The `oneround/box-certify-ask` lane (PR 7272), reading its own reds against main, built `origin/main` at `139954ba57` in a worktree and ran the row there (2026-12-05, default ε):

- `sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt` (editor-core, slow set) is red on main's tip: symbolic **1492** against the pin **1436**. The same reading on the lane's head with its change on and with it off, so the move is main's.
- Main's nightly on `2d018a06` had the row green, so the count moved in a merge after that commit and before `139954ba57`. Which merge is not known: the nightly's own report names it when it next runs.
- No PR's change filter selected the row (it is in the slow set and its file was not edited), which is why no PR run shows it.

Beside it and already rowed: `work/sym/the-ladders-receipt-row-has-no-drive-that-retries.md` (the same test's `retried=` column; closed as fixed) and `main-red-the-numeric-column-moved-on-three-sym-pins.md`.

**Owed:** the merge that moved it named (the nightly, or a bisect over `2d018a06..139954ba57` on the one row), then the pin re-taken with what moved said, or the cause fixed if the move is wrong.

**2026-12-10 (SYM's valuation lane): still red, now at 1489.** Hosted
probe run 48625051151 at `7f164d8698` (default ε) reads
`SymCounts { symbolic: 1489, registrations_refused: 0, numeric: 1864,
retried: 18, frozen: 70 }` against the pin 1436. `sym/valuation`
(probe run 48616203179) reads the same five columns exactly, so the
valuation change (quotient nodes, reading nodes) moves none of them.

**2026-12-10 (SYM valuation review r2): the `frozen` column has no
gate.** A mutant that let every walk meet a reading's operand group
(`Reading` at arity 2) reads `SymCounts { symbolic: 1489, numeric:
1864, retried: 18, frozen: 428 }` (run 48655273924) against 70 at the
branch head: symbolic unchanged, so the row stays red only on its
1489-vs-1436 pin (`sym_9_retry_interval.rs:467`), and no assertion
reads `frozen`. A pin re-taken here wants `frozen` pinned beside
`symbolic`.

**2026-12-19 (BOXFINISH line-pair, PR 9083): re-pinned at main's
reading, the moving merge still unnamed.** Main had re-pinned the row
at 1542 by then, and moved again: `origin/main` at `eb7d6574d6`, built
in a worktree, reads `SymCounts { symbolic: 1566, numeric: 1863,
retried: 5, frozen: 46 }` against that pin, and main's nightly
50448586029 is red on it. The bracket's leaf beside it
(`sym_9_the_brackets_leaf_needs_no_rung`, `BRACKET_LEAF`) is red on
main the same way: `[1419, 1623, 0, 4]` against `[1399, 1557, 0, 4]` at
the default budget, `[1417, 1625, 0, 20]` against `[1397, 1559, 0, 20]`
at `LADDER_TERMS`. PR 9083 re-takes all three at main's readings; its
change (a line records its director and signed length, `profile::Stride`)
moves none of them, and moves `frozen` 46 → 104, which no column pins.
The bisect owed above stands: which merge after `3220734c95` moved them
is not known.

**2026-12-20 (BOXFINISH fillet-seam, PR 9656): main moved again; re-pinned at main's reading plus the PR's own.**
- **Main's reading.** `origin/main` at `8c379f2334` (hosted probe run 50657843061, default ε) reads `SymCounts { symbolic: 1630, numeric: 2455, retried: 5, frozen: 104 }` against the pin 1566. The bracket's leaf reads `[1435, 2166, 0, 4]` against `[1419, 1623, 0, 4]` at the default budget. The row stops there, so the `LADDER_TERMS` entry is unread on main.
- **PR 9656's own delta**, measured against main at `cc6194288e`, where the pins held: +8 `symbolic` on the ladder and +2 on the bracket's leaf at both budgets, plus `frozen` +1 at 64 terms. These are the fillet seams' touches, decided at `Sym` and proved `Zero` instead of being decided at `Interval` outside the tally. No verdict moved.
- **The pins PR 9656 takes:** 1638; `[1437, 2166, 0, 4]`; `[1435, 2168, 0, 21]`.
- **Still open:** which merge between `cc6194288e` and `8c379f2334` moved main is not known.

**2026-12-23 (BOXFINISH, off the nightly's attribution, run 51255719130):
the next move's range is named.** At ε 1e-12 both rows pass at
`7f9639f55c` and fail at `6b695d2796`, 41 first-parent commits later. The
kernel merges in that range that could move a count are PR 9839 (a chart's
arm read outward), PR 9695 (a cone's arm per piece), PR 9775 (an extent
gate's straddle) and PR 9827 (a section run through a junction). Which of
them is not known. The deletion lane reads both rows as red on main at
`7c533224af` too.

2026-12-24 (tracker clean-up): retitled. What is left is naming the merges in the ranges above, and pinning `frozen` beside `symbolic`.

**2026-12-24 (ONEROUND, `oneround/least-eps-rows`): the bracket's leaf
re-pinned.** On that branch with main `9fb01da604`'s merge in it, the leaf
reads `[1457, 2280, 0, 4]` at the default budget and `[1455, 2282, 0, 20]`
at `LADDER_TERMS`, the same at ε 1.37e-12, 1e-9 and 1e-6 and under all four
settings of the ladder, against `[1437, 2166, 0, 4]` and
`[1435, 2168, 0, 21]`.
- **Named:** 86 of `numeric` are `SessionBoxRead::StoredReach`, which
  PR 9580 asks once for each edge certified. Counted by predicate.
- **Not named:** the other +20 `symbolic` and +28 `numeric`, and `frozen`
  21 → 20. Main `05e52453b8`, without PR 9580, read `[1445, 2170, 0, 4]`,
  so +8 and +4 came before it, and +12 and +24 between it and
  `9fb01da604`.
- **The ladder's receipt is still red, and is not re-pinned**
  (`sym_9_the_drive_writes_the_ladders_receipt`): on the same tree it reads
  `SymCounts { symbolic: 1598, numeric: 2637, retried: 5, frozen: 42 }`
  at each of the three ε, against the pin 1638. That is 40 theorems fewer,
  while the bracket's leaf proves more. The cause is not known.

Seen again on 2026-12-24 with main's `crates/topo/src` in the tree (PR
10591's lane): the row now reads `symbolic: 1598` against a pin of 1638.

**2026-12-26 (BOXFINISH, PR 11677's lane), on main at d08eb4fd771, the default
ε: both rows are red.** The bracket's leaf reads `[1464, 2270, 0, 4]` at the
default budget against `[1462, 2272, 0, 4]`, and the row stops there. The
ladder's receipt reads `SymCounts { symbolic: 1597, numeric: 2592, retried: 4,
frozen: 38 }` against a pin of 1593. The PR's branch reads the same. Not
bisected. PR 11768's lane read the same numbers the same day, with its change in
the tree and with it switched off.

**2026-12-27, main `6526a75adc`, both red again, upward** (release, ε 1e-9, `boxfinish/the-sine-and-cosine-of-an-arcsine`'s
measuring run; the branch reads the same figures, so its folds are not the cause):

- `sym_9_the_drive_writes_the_ladders_receipt`: symbolic **1598** against the pin 1593 (numeric 2587, retried 4, frozen 38);
- `sym_9_the_brackets_leaf_needs_no_rung`: `[1464, 2270, 0, 4]` against `[1462, 2272, 0, 4]`.

Both passed on the nightly of 2026-12-26 (`8ac85a28f1`), and both read these figures on main `bc19e36a7b`. Not re-pinned: the
merge that moved them is not named.

## 2026-12-28 — two rows red on main again (LATHE)

Seen on main at 143a3f8b82d and the same on PR 10976 merged onto it, ε 1e-9, at
opt level 1:

- `sym_9_the_drive_writes_the_ladders_receipt` proves 1610 theorems where the pin
  is 1591 (numeric 2621, retried 4, frozen 31);
- `sym_9_the_brackets_leaf_needs_no_rung` reads `[1464, 2282, 0, 4]` at 4096 terms
  where the pin is `[1459, 2272, 0, 4]`.

More is proved and as many are frozen. What moved them is not looked for.
