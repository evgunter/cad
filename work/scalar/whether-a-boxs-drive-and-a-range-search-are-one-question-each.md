---
id: whether-a-boxs-drive-and-a-range-search-are-one-question-each
kind: issue
title: Read as written, the rule on caps makes a drive over a box, or a range search, one question, so every operation in it would share one cap
status: closed
opened: 2026-12-28
priority: P1
cost: E
closed: 2026-12-28
pr: 11998
---


(Found by reading, for `which-searches-does-no-question-hold`, main `405b44efc9`, 2026-12-28. Nothing was run.)

`docs/DESIGN.md` `[failure]`: "A loop that asks questions, and whose length the input does not
fix, is itself a search", and a question is a search that runs inside no other, with all that it
asks on the way. Two loops in `editor-core` are such, and each of their steps replays a document,
so whole operations lie inside them:

- `drive_scheduled` (`crates/editor-core/src/drive.rs`) halves a box until each part certifies or
  refuses. It stops at `DriveConfig`'s `max_leaves` (65,536 by default) and `max_depth` (24 an axis).
- `RangeSearch::step` (`crates/editor-core/src/range.rs`), by `RangeBudget`'s `max_replays` and
  `max_depth`, which the caller states.

Read to the letter, a drive is one question, no question of the kernel's inside it is outermost, and
the cap of 4 billion would be the whole drive's. That refuses a drive for having many easy leaves,
which is what the rule sets out to avoid. The bounds that stop both loops today count leaves and
replays, and the caller states them.

**Owed:** the text says which it is. The smallest change that I see: a caller's loop over whole
operations is the caller's search, stopped by the budget that it states, and each question that an
operation asks is still a question of its own. It decides what a cap covers, so it is Ev's.

**P1:** nothing is refused by the count yet, and it has to be settled before anything is, so it holds
up `a-reached-cap-has-no-typed-refusal-of-its-own`.

## Closed

`docs/DESIGN.md` `[failure]` says it: a question stands within one operation, and a loop over whole
operations is a run, bounded by a budget that its caller can set.
