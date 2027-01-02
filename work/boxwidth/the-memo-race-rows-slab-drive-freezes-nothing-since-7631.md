---
id: the-memo-race-rows-slab-drive-freezes-nothing-since-7631
kind: issue
title: The memo race row's three slab drives freeze nothing since PR 7631, so its NEED column is vacuous; pinned, and what the row pins now is owed
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Filed by GREEN's `green/editor-pins` lane. A fix row for `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`, which GREEN closed by pinning; the bisect is BOXFINISH's, on that row's `## Bisected`.

**What turned.** `editor-core`'s `m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials` (slow set) turns at PR 7631 (`onehome/mints-g3`, circle frames minted decided; merge `56610d06aa`, green at `76bda9fb0f`). Its first drive (`race`, the slab at 8 leaves, budget 8/3) stops on its own non-vacuity: "race: the drive must freeze and the memo must hold forms: SymCounts { symbolic: 7360, registrations_refused: 0, numeric: 7744, retried: 0, frozen: 0 } MemoSize { nodes: 27938, forms: 13654, ... }". The memo holds forms; the drive freezes nothing, and every leaf's NEED reads 0. Measured on main `56795a1a91`, the same at ε default, 1e-6 and 1e-12 (probe runs 47600833124, 47600840915, 47600846478). The counts differ from those on the GREEN row (7,584 / 9,060), so something after PR 7631 moved them as well; `frozen` stayed 0.

**What the other two drives read** (main `5c0dc9ce8f`'s tree, a throwaway probe run 47606003826 that printed every drive): `race (the second reviewer's)` (12 leaves) certifies 2, refuses 10, `frozen` 0, every leaf's NEED 0; `certifying` (64 leaves) certifies 8, refuses 56, `frozen` 0, every NEED 0. Each memo holds 13,654 forms. So none of the three drives freezes; each still certifies what `RACING` says it does.

**What GREEN did.** The row lists a drive that freezes nothing and skips only its NEED-column guard (`min_distinct`); `forms > 0`, the certifies check and every lane comparison (certified, refused, serialization and content key across par@2, par@4, seq off and par@4 off) still run on all three drives, and pass on main. The row ends asserting the list is empty, and that stop is pinned with `test_utils::pinned_red::row` at every ε on `vacuous on ["race", "race (the second reviewer's)", "certifying"]` (green at ε default, 1e-6 and 1e-12: probes 47604771967, 47604775502, 47604779557). It reds the day any drive freezes again, or when a lane comparison breaks. `RACING`'s docs cite this row. What the pin gives up: the column it races is all zeros, so cross-lane agreement of NEED is trivially true.

**Owed (BOXFINISH: the row is a drive row, and its retry-rows lane holds the frozen counts).** Say whether a slab drive that freezes nothing is the right outcome of PR 7631's mint. If it is, the row needs a document that still freezes where a leaf's own freezes are not the root leaf's (else its gate is vacuous), and the pin goes; if it is not, the cause goes to ONEHOME. `a_freezing_drive_is_identical_across_schedules_and_the_dial` in the same file passes on main and needed no pin (not read further: whether its documents still freeze).

Reproduce: `cargo nextest run -p editor-core -E 'test(=m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials)'` at `76bda9fb0f` and `56610d06aa` (at this row's pinned head, drop the `pinned_red::row` wrapper to see the raw stop).

Signed: (GREEN orchestrator)

## Measured (BOXFINISH, `boxfinish/fillet-radials`)

**A slab drive that freezes nothing is the right outcome of PR 7631.**
The `race` drive (8 leaves, budget 8/3, sequential, table serving), with
the cost profile and the shape report installed, on both sides of the
merge (`d140bf195a`, its first parent, green; `56610d06aa`, red):

- before: `frozen` 204, NEED `[108, 108, 108, 60, 60, 60, 60, 60]`.
  Every freeze is a plain-walk freeze on the DEGREE bound (3) of a
  product whose operand is zero or a constant over a denominator: 192
  `Mul` nodes, each with one kid `0/den` (the zero form) or `1/den` of
  degree 3, and 12 `Powi ^2` of `0` or `1` over a degree-2 denominator;
- after: `frozen` 0, NEED all 0. Every predicate's outcome tally is
  identical on the two sides (symbolic 7584, numeric 9060, receipt 1
  certified / 7 refused); the memo holds 60 fewer forms and 4 fewer
  atoms.

The frozen nodes were products of zero and of a frame's normalising
constant, built before circle frames were minted decided; they decided
nothing, and the mint stops building them.

**The slab is the wrong fixture at any budget.** At degree 2 (8 or 4
terms) the slab freezes again, 192 with NEED `[96, 96, 96, 48, 48, 48,
48, 48]`, but the 192 are the same shape: `Mul` nodes with a `0/den` or
`1/den` factor, degree bound 2. A row whose subject is agreement of a
NEED column needs freezes a decision pays for, not products of zero.

**Documents that freeze on main** (measured 2026-12-05, before the
normal form in lowest terms; 8-leaf sequential drives, shipped budget
unless said): R2's filleted bracket at `1e3·ε` (2 leaves, `frozen` 377,
NEED `[375, 375]`; on `boxfinish/fillet-radials`, 2026-12-13, its
drive at `1e3·ε` certifies whole in one leaf, and its whole-box replay
at `1e1·ε` freezes 4, so it is no fixture for this row); R2's link at `1e4·ε` (8 certified,
NEED 670 each); the two-hole plate at budget 8/3 (NEED 18 each) or 8/2
(76 each). Each freezes forms its decisions build, but every leaf needs
the same amount, so none gives the column two distinct values. Not
searched further.

## Band (2026-12-24, tracker clean-up)

Moved from P2 to P3. This is a test that would miss a silent bug and not a known defect, and `work/README.md` puts tooling that prevents silent bugs at P3.
