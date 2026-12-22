---
id: a-split-sides-refused-finding-set-leaves-out-its-carried-records
kind: issue
title: A split side whose completion refuses answers its finding set before its carry runs, so a record the carry would refuse is not in the list
status: open
opened: 2026-11-30
priority: P2
cost: M
---


`[topology.tiers]` keeps every finding of a body. A door that feeds a
reader inside its pipeline the body's completed rows
(`crate::finish::fed`, `crates/topo/src/finish.rs`) answers, where
completion refuses, the finish's finding set of that body
(`refused_finding_set`). The set is the finish's of the body WITH the
records the door holds for it, so the list is the one a finish would
give.

Two doors feed with records in hand or with none to hold:

- the Boolean's gate (`crates/topo/src/boolean/ops.rs`, `gate`) hands
  `held.contacts`: its set holds the records' findings (row:
  `boolean::ops::…::the_gates_refused_set_is_the_finishs_with_the_records_it_holds`);
- the shell's cavity questions (`crates/topo/src/shell.rs`) read
  construction state, which holds no record.

One does not have them yet:

- **`split`** (`crates/topo/src/splitting/mod.rs`, the `sorted` closure):
  each side is fed and sorted first, and the operand's records are
  carried to the sides only after both are sorted
  (`finish::Sides::carried_across`). A side whose completion refuses
  answers there with no record handed, so a record the carry would
  have refused on that side (`SplitFinishError::Carry`, e.g.
  `CarryRefusal::Parted` or `Stale`), or one its gate would have read
  stale, is not in the list. The door refuses in every case; only the
  list is short.

Passing them means carrying before the sort, on bodies the sort has not
yet divided into pieces, or carrying on a side that is already refused.
Either reorders the split's carry, which was left alone in PR 7124 (by
ruling). Whether the carry reads the same on an unsorted side is the
first thing to establish.
