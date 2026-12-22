---
id: a-familys-refusal-carries-its-members-decisions-and-not-their-escalations
kind: issue
title: A family's refusal carries its members' decisions and not their escalations, so a leaf can settle as a flip where a plain node bisects first
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Found by the delta read of PR 8455 (parted gate), 2026-12-13, by
inspection; the reviewer marked it unsure.

**The fact.** Since PR 8455, `eval_family`'s `MemberRefused` carries
the built members' records and the refusing member's, in member order
(`crates/editor-core/src/eval/`, `eval_family`; read back through
`record_in`). The escalations stay empty, as before. A plain node
bisects on its first escalation before any turn is read
(`crates/editor-core/src/drive.rs`, the leaf's settling). So a family
whose refusing member decided a turn and then escalated has a turned
record and no escalation on the family's error, and the leaf can
settle as a flip where the same member standing alone would bisect.

**Why it is P3.** The flip it would report is a true one (the member
did turn), so no certificate is wrong: the two paths disagree on
order, and a reader of the drive sees a flip for a family where it
would see a bisection for a node.

**What settles it.** One rule for what a refusal hands the drive: its
decisions and its escalations together, for a family as for a node.
Related: `a-failed-nodes-record-and-a-built-nodes-are-two-sets-of-fields`.

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).
