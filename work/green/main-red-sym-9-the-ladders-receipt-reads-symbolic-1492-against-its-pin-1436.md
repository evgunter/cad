---
id: main-red-sym-9-the-ladders-receipt-reads-symbolic-1492-against-its-pin-1436
kind: issue
title: Main red (slow set, not in a PR's selection): sym_9_the_drive_writes_the_ladders_receipt reads symbolic 1492 against its pin 1436 on main's tip
status: open
opened: 2026-12-05
---


**Reported, not re-measured here.** The `oneround/box-certify-ask` lane (PR 7272), reading its own reds against main, built `origin/main` at `139954ba57` in a worktree and ran the row there (2026-12-05, default ε):

- `sym_9_retry_interval::sym_9_the_drive_writes_the_ladders_receipt` (editor-core, slow set) is red on main's tip: symbolic **1492** against the pin **1436**. The same reading on the lane's head with its change on and with it off, so the move is main's.
- Main's nightly on `2d018a06` had the row green, so the count moved in a merge after that commit and before `139954ba57`. Which merge is not known: the nightly's own report names it when it next runs.
- No PR's change filter selected the row (it is in the slow set and its file was not edited), which is why no PR run shows it.

Beside it and already rowed: `work/sym/the-ladders-receipt-row-has-no-drive-that-retries.md` (the same test's `retried=` column) and `main-red-the-numeric-column-moved-on-three-sym-pins.md`.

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
