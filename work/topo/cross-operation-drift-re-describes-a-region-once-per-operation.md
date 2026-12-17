---
id: cross-operation-drift-re-describes-a-region-once-per-operation
kind: issue
title: Separate operations can each move a region by up to ε, so k operations drift kε
status: open
opened: 2026-12-10
priority: P3
cost: H
design: true
---


PR 8544 ruled the coincidence bound **per operation** (Ev, 2026-12-10, option (a)). Inside one operation, every cell of its operands lies within ε of the description that holds it in the result, read through the operation's lineage. Across separate operations there is no bound.

- `C ∪ (A∪B)` keeps C's record (`FIRST_WRITTEN = Operand::A`). The AB face, already moved by up to ε onto A's plane, can then move again by up to ε onto C's.
- `kept_of`'s worn-outside rule does the same whenever C's record is worn outside the class.
- A region that k operations re-describe can drift kε. Edge joins and vertex fusion have the same shape.
- Left-nested chains, which is what a feature list desugars to, keep the accumulation's record, so only the new member moves, once.

Ev on the remedies (8544, 2026-12-10): "i don't think we need to tackle the whole problem now, but i think neither (b) nor (c) seem great; it probably would be necessary to pull more information along than just one record". (b) was sticky records; (c) was a kept-record preference that never moves a face an earlier glue placed. So any fix carries more than one record per face, e.g. what each face's region was read against. That is a design fork to weigh with designers before it goes to Ev; it is not an implementation row.

Sources: the designers' rounds, summarised in 8544's body and in its fork-log row.
