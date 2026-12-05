---
id: a-given-glues-checks-run-through-the-actor-in-no-row
kind: issue
title: Four checks on a glued pair's path are pinned by no row: the second operand's moved faces through the actor, a given glue's two checks, and a dead turn in fan::meeting
status: dispatched
opened: 2026-12-05
priority: P3
cost: E
rides_with: one-record-per-set-of-faces-is-built
---


Found by the confirming read of PR 8242's second fix pass (ONEROUND, `oneround/verdict-use`, frozen head `c911ee93cd`). Each mutant below, planted alone, leaves topo's whole `ci` profile green (4707 passed). The patches are `review/confirm-mutants-*.patch` on `oneround/verdict-use-review-2` at `35c7adb886`, with `confirm-mutants-apply.py` and `confirm-mutants-results.txt` beside them.

## What

- **The second operand's moved faces, through the actor.** `boolean::ops`' `of_result` making the moved-face check only where the first operand moves. The unit's row reaches the actor's own call in one direction; the second operand moving onto the first-written record, the direction a Boolean takes by default, is checked in a row on the helper and in none through the actor.
- **A given glue, on every moved face.** `used_on_every_moved_face` returning at once for a given glue (one whose orientation was handed over, not read). Settled: stage 1 of the one-record unit (PR 8330) deleted `used_on_every_moved_face` with the code that called it, so there is nothing to row.
- **A given glue's failed check, never a skip.** `boolean::mod`'s `glued_use` answering `None` where a given glue's check fails. The never-a-skip rows re-key a face under a read glue only.
- **A dead turn.** `fan::meeting` never turning a B-first pair: its one production caller and every row pass A first.

## Fix

Three rows, each through the actor that makes the check and each red under its mutant alone; for the turn in `fan::meeting`, either the arm goes (the signature takes the pair in the one order its caller has) or a row reaches it, and the PR says which and why.

## Not this row

One `match` on `glue.verdict()` is written at three sites that the unread-use register counts (`boolean::mod` twice, `boolean::ops` once). The confirming read raised it as one act written three times; it stays three, because the register counts the sites that act on an unread record and a shared helper would take two of them out of the count.

## Rides with the one-record unit (2026-12-05)

A lane of its own was dispatched for this row and withdrawn within minutes: under the act at the Boolean's door (`one-record-per-set-of-faces-is-built`) a fold step has no given one-carrier decision, so the given glue's two checks go with that code, and `of_result` goes or becomes a key-only identification. Rows written now would be deleted by that unit, so each check is settled in the stage that deletes or keeps its code.

**What the withdrawn lane read before it stopped (2026-12-05; nothing run):**

- The second operand's moved faces is reachable by a real input: in `of_result` the census with the first operand's record kept (the second operand moving) is the first-written default. A row would mirror `the_result_lowering_takes_no_verdict_read_over_fewer_faces_than_it_moves` with the brick as A and the wall as B. A test gap, not a defect.
- The given glue's two checks look unreachable by a real input: a given glue's check fails only where a face does not resolve, `of_result` takes its faces from the body its census was built on, and `glued_use` and `settled` are called with the operands the glue was built on. Covering them would take a hand-broken census or an empty body.
- `fan::meeting`'s B-first turn: its one caller (`sectors.rs`) passes A first; the lane leaned to removing the arm and did not get to decide.

The branch `oneround/given-glue-rows` (`08bdb647b7`) holds one header commit and is abandoned.
