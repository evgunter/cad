---
id: a-failed-nodes-record-and-a-built-nodes-are-two-sets-of-fields
kind: issue
title: A failed node's record (NodeError's verdicts, marks, escalations) and a built node's (NodeValue's, FamilyResult's) are fields kept in step by hand, not one record type
status: open
opened: 2026-12-06
priority: P2
cost: M
---


Left by the parted gate (PR 8455, 2026-12-06), on the orchestrator's
condition for the `NodeError` fields it added. A node's record of what
it decided is the `geom_core::k_stats::Recorded` its bracket closes
with (verdicts, escalations, marks). `crates/editor-core/src/eval/mod.rs`
stores it three ways by hand: `NodeValue` and `FamilyResult` each hold
`verdicts`, `escalations` and `marks` as three `Arc`s, and `NodeError`
now holds the same three (its `verdicts` and `marks` added so the
drive's failure arm can read the decision a failure followed). One
struct both hold would make "what this node decided" one type.

Why it was not done in that PR: the three fields are read or written at
about 460 struct literals and 250 field reads across the crates and
their tests (`grep -rnE '\bverdicts:|escalations:|marks:'`: 461 lines on
the PR's head), and `NodeValue` is being reshaped by the one-walk lane
(`boxfinish/one-walk`) in the same file. Doing it after that lane lands
moves each literal once. (BOXFINISH parted-gate lane)

**Evidence from the review (2026-12-12).** Fields kept in step by hand
went out of step three times in the one PR: the store's duplicate check
(`eval/store.rs`, `Duplicate::check`) and the served-prefix check
(`eval/mod.rs`) compared a refusal's escalations and not its verdicts
or marks, and `eval/members.rs`'s `eval_family` wrote an empty record on
`MemberRefused`. All three are fixed in that PR. The accessors stay
apart too: `NodeResult::verdicts()`, `marks()` and `escalations()`
answer `None` for a failure that holds all three, and
`resolve::record_in` exists beside `path_in` to read a failed node's
record. Readers of a log through `NodeResult`, by disposition:
`vdiff::path_in` (the resolver's `diff_verdicts` and its parting rung:
a failure names no flip there, by that engine's design,
`two-engines-name-what-turned-at-a-node-and-disagree-on-a-turned-check`),
`vdiff::verdict_summary` and `VerdictVector::of` (a failed node's row is
its standing, by design), `drive::turn_at` (`record_in`: reads it).
(BOXFINISH parted-gate lane)


**Since the turn engine (2026-12-13).** `vdiff::path_in` is gone:
`resolve::record_in` is the one reader of a node's record for every
comparison of two runs (`vdiff::compare_at`: the resolver's
`diff_verdicts` and parting rung, the drive's `turn_at`, the parity
test). A failure names its branch's turn in the resolver now. What
still reads a log through `NodeResult::verdicts()` and so sees a failed
node as empty: `vdiff::verdict_summary` and `VerdictVector::of`.
(BOXFINISH turn-engine lane)
A node that failed in both runs can carry a flip in `FlipSet` (its two
partial records turned), while `VerdictVector` and `diff_summaries` see
two equal empty rows; no current reader reads both.
