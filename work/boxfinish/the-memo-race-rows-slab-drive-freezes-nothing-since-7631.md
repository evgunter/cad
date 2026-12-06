---
id: the-memo-race-rows-slab-drive-freezes-nothing-since-7631
kind: issue
title: The memo race row's slab drive freezes nothing since PR 7631, so its non-vacuity stops it; pinned red, and what the row pins now is owed
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Filed by GREEN's `green/editor-pins` lane. A fix row for `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`, which GREEN closed by pinning; the bisect is BOXFINISH's, on that row's `## Bisected`.

**What turned.** `editor-core`'s `m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials` (slow set) turns at PR 7631 (`onehome/mints-g3`, circle frames minted decided; merge `56610d06aa`, green at `76bda9fb0f`). Its first drive (`race`, the slab at 8 leaves, budget 8/3) stops on its own non-vacuity: "race: the drive must freeze and the memo must hold forms: SymCounts { symbolic: 7360, registrations_refused: 0, numeric: 7744, retried: 0, frozen: 0 } MemoSize { nodes: 27938, forms: 13654, ... }". The memo holds forms; the drive freezes nothing, and every leaf's NEED reads 0. Measured on main `56795a1a91`, the same at ε default, 1e-6 and 1e-12 (probe runs 47600833124, 47600840915, 47600846478). The counts differ from those on the GREEN row (7,584 / 9,060), so something after PR 7631 moved them as well; `frozen` stayed 0.

**What GREEN did.** The row is pinned red with `test_utils::pinned_red::row` at every ε row, on the two texts "race: the drive must freeze and the memo must hold forms" and "frozen: 0 }". So it reds the day the race drive freezes again or stops some other way. While pinned, the row's other two drives ("race (the second reviewer's)", "certifying") and every lane comparison do not run: the row gates nothing on agreement across lanes.

**Owed (BOXFINISH: the row is a drive row, and its retry-rows lane holds the frozen counts).** Say whether a slab drive that freezes nothing is the right outcome of PR 7631's mint. If it is, the row needs a document that still freezes where a leaf's own freezes are not the root leaf's (else its gate is vacuous), and the pin goes; if it is not, the cause goes to ONEHOME. `a_freezing_drive_is_identical_across_schedules_and_the_dial` in the same file passes on main and needed no pin (not read further: whether its documents still freeze).

Reproduce: `cargo nextest run -p editor-core -E 'test(=m10_sym_drive_memo_interval::every_leaf_reports_one_column_under_every_schedule_and_both_dials)'` at `76bda9fb0f` and `56610d06aa` (at this row's pinned head, drop the `pinned_red::row` wrapper to see the raw stop).

Signed: (GREEN orchestrator)
