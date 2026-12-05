---
id: a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over
kind: issue
title: A one-carrier verdict a fold step is given is restated with no reading and used over accumulation faces the deciding reading did not enclose
status: parked
opened: 2026-11-30
priority: P1
cost: M
blocked_on: [one-record-per-set-of-faces-is-built]
---

Found by the unit `a-whole-face-verdict-is-minted-only-from-the-face` and sent to the orchestrator as a design question on 2026-11-30 before the boolean lane was built. The question went to three designers and is `[ev]` PR 7926 (`analysis/design-fork/given-whole-face-verdicts`); what they found weighing it is `work/oneround/defects-found-weighing-what-a-fold-may-carry.md`, which holds the readers this row first listed (the fold's given verdicts, `nary::tool_parts`, the extent a given verdict is used over). This row keeps only what the unit left in the tree for that rule to remove.

**What the unit built.** `topo::boolean::SameCarrier` ("two faces on one carrier over both") has one reading that mints it (`boolean::carrier_pair::verdict::read`, over a ball enclosing the two faces) and one restatement, `SameCarrier::carried(aligned)`, `pub(in crate::boolean)`, called at one site: `GluedPair::verdict`, for a pair a fold step is given under `GivenDecision::{Rest, Continuation}`. It is a second way to hold the type, kept to that call and named for what it is, because a given pair has no reading in its step ("a step that glues one carrier reads nothing of the carriers") and reaches `fan::meeting`, the lumps, `tables::surviving_copy`, the shell witness and the one-record act as a decided pair does.

**Wanted.** When PR 7926's rule is built, `SameCarrier::carried` goes: a given pair either carries the deciding reading's token or is read through the face-pair door, whichever the rule says, and the type is left with its one mint.
