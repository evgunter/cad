---
id: a-germs-place-on-its-section-is-kept-twice
kind: issue
title: Where a germ stands on its section is kept on the germ and in the table's cache, under two keys
status: open
opened: 2026-12-28
priority: P2
cost: M
---

From the review of PR 11972 (style, sure). In `crates/topo/src/boolean/`:

- `HalfGerm::place` is the germ's own place, from its mint to the join: its foot,
  and at a joint or a pole the way it leaves;
- `SectionTable::germ_foot` keeps, by operand, half-edge and pair, that foot again
  with the way the germ leaves along its carrier, and reads both for a germ whose
  mint read none.

**What to build.** One home for the place: the germ holds its foot and its heading
from its mint, and the join's cache goes, or keeps only what a mint cannot read.

**Done** when a germ's place is stored once.
