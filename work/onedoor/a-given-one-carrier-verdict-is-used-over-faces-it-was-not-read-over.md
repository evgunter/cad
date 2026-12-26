---
id: a-given-one-carrier-verdict-is-used-over-faces-it-was-not-read-over
kind: issue
title: A one-carrier verdict a fold step is given is restated with no reading and used over accumulation faces the deciding reading did not enclose
status: open
opened: 2026-11-30
priority: P1
cost: M
---

Found by the unit `a-whole-face-verdict-is-minted-only-from-the-face` and sent to the orchestrator as a design question on 2026-11-30 before the boolean lane was built. The question went to three designers and is `[ev]` PR 7926 (`analysis/design-fork/given-whole-face-verdicts`); what they found weighing it is `work/onedoor/defects-found-weighing-what-a-fold-may-carry.md`, which holds the readers this row first listed (the fold's given verdicts, `nary::tool_parts`, the extent a given verdict is used over). This row keeps only what the unit left in the tree for that rule to remove.

**What the unit built.** `topo::boolean::SameCarrier` ("two faces on one carrier over both") has one reading that mints it (`boolean::carrier_pair::verdict::read`, over a ball enclosing the two faces) and one restatement, `SameCarrier::carried(aligned)`, `pub(in crate::boolean)`, called at one site: `GluedPair::verdict`, for a pair a fold step is given under `GivenDecision::{Rest, Continuation}`. It is a second way to hold the type, kept to that call and named for what it is, because a given pair has no reading in its step ("a step that glues one carrier reads nothing of the carriers") and reaches `fan::meeting`, the lumps, `tables::surviving_copy`, the shell witness and the one-record act as a decided pair does.

**Wanted.** When PR 7926's rule is built, `SameCarrier::carried` goes: a given pair either carries the deciding reading's token or is read through the face-pair door, whichever the rule says, and the type is left with its one mint.

**Read against main, 2026-12-11** (`origin/main` at `4b4f980aee`). The unit this row waited on is retired as overtaken by main's `[topo.one-record]`, which did not take the door-act: main's glue door proposes, the output merge reads each glued class and acts (PR 8544), and a fold step is still given one-carrier decisions. The restatement stands on main under a new spelling: `SameCarrier::carried` is gone, and `GluedPair::one_carrier_glue` (`crates/topo/src/boolean/mod.rs:1799`) restates a given pair as `OneCarrierGlue::given(aligned)` with no reading in the operation, reached for `GivenDecision::{Rest, Continuation}` at `mod.rs:8588` and by `ops.rs:7000`. What main's rule changes is what the act moves (a class read whole before any face moves); what this row names, a one-carrier glue a step uses over accumulation faces no reading enclosed, is unchanged. Wanted, re-stated for main: a given one-carrier pair either carries the deciding reading or is read in the step, and `OneCarrierGlue` keeps one mint. Moved from ONEROUND to ONEDOOR's slate with the boolean glue it lives in.

## Read 2026-12-26 (nothing run)

The restatement is still on main and has moved: `GluedPair::one_carrier_glue`
(`topo/src/boolean/mod.rs`) answers `OneCarrierGlue::given` for
`Origin::Given`. A given glue's use on two faces is now minted by one named
door, `OneCarrierGlue::unread_use_on` (`carrier_pair/verdict.rs`), against
`SameCarrier::used_on` for a read one. Outside tests it is called at three
sites: two in `boolean/mod.rs` and one in `boolean/ops.rs`, each the `None`
arm beside a held verdict. Those three calls and the
`GivenDecision::{Rest, Continuation}` arm that fills `verified.one_carrier`
are the places a fix has to give a reading.
