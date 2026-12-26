---
id: blend-reconcile-says-the-commit-door-admits-only-single-body-targets
kind: issue
title: BlendTool::reconcile's doc describes a gap on a pattern target that the family's names appear to close
status: closed
opened: 2026-11-22
priority: P4
cost: E
branch: embedsmooth/quick-chromedocs
closed: 2026-12-26
pr: 11445
---

Found by FORMWORDS' `denotes-body-enumerates-its-gaps-against-the-operand-door-and-misses-one`
sweep, which retired `combine::denotes_body` into the body arm of
`session::refuse::admits`.

**What.** `BlendTool::reconcile`'s doc (`crates/viewer/src/blend.rs`)
said its survival step's membership test reads the target NODE's edge
names, "not the drawn body's", and that the resulting gap — a name that
survived on another body of a multi-body node is not flagged — "cannot
reach a document — the commit door admits only single-body targets
(`crate::session::admits`)". The body gate is a kind check on the read
a node named alone takes, and a pattern defines a `Body`-kind variable
reached by its index (D10 `[repetition]`): `admits(doc, pattern,
NodeKindWanted::Body)` is true, measured on a box patterned × 2
(`combine_ops::box_and_pattern`), and `DocSession::add_blend` gates
its target through `require_kind(node, NodeKindWanted::Body)`. The same
doc says, a few paragraphs up, that `all_edges` "asked about a pattern"
answers "every instance". So a blend target that is a pattern is a
multi-body node the commit door admits, and the stated reason the gap
cannot reach a document does not hold for it. The doc was corrected
in the PR that filed this row (it now says the commit door admits a
pattern target and points here); the gap itself is this row.

**What a taker decides.** Whether a blend of a pattern can reach the
commit with a name that survived only on another member (then the gap
is real and wants the pick-index narrowing the doc describes, or a
member read at the blend's target), or whether something else stops it
(then the doc names that instead of the body gate).

## Re-banded P2 to P4 (2026-12-24, tracker clean-up)

Read, not run: the gap looks closed by what the commit door does now. A family's table names each member's edges apart, and `picked_selection` (`crates/viewer/src/session.rs`) finds the one member each held name lies in (`pncad::select::member_entity`), reads the blend there, and refuses names lying in two members. `reconcile` drops a name the table no longer holds. So a name that survived only on another member would have to be that member's own name, which is not the one picked.

**Left:** confirm it with a row (edges held on one member of a pattern, the count lowered so that the member goes, the commit asked) and correct `reconcile`'s doc in `crates/viewer/src/blend.rs`, which still describes the gap and points here.

## Closed

There is no gap on a pattern target. The family's table names each
member's edges apart (`RoleSeg::Member`), so a name held on one member is
no other member's and leaves the table with its member. The row that
shows it was already there:
`a_pattern_targets_lost_member_drops_its_picks`
(`crates/viewer/tests/blend_authoring.rs`) holds member 1's edges, lowers
the count to 1, and sees all twelve dropped and named. It now also asks
for the commit and finds nothing to commit. `reconcile`'s doc says this
in place of the gap. `load_all_edges`' doc no longer says that
`all_edges` answers a split's node with both halves: a split named alone
has no one table (`Evaluation::at_var`).
