---
id: sweep-blind-spots-the-precheck-sweep-could-not-see
kind: issue
title: What the layer-3 pre-check sweep could not see: three named blind spots
status: closed
opened: 2026-09-04
closed: 2026-12-24
refs: [1846]
priority: P4
cost: E
---


`set-param-prechecks-what-the-door-refuses` (#1846) swept for *a
layer-3 pre-check of a condition a `DocEdit` refuses typed* and found
two instances. Its blind spots were disclosed in the PR body and
nowhere else; this file is them, so that what the sweep could not see
survives the deletion of VIEW's directory. **The sweep is accurate as
of #1846's merge base and nothing re-runs it.**

## The two patterns that ran

1. Every `OpOutcome::refused(...)` preceding a `self.commit(…)` /
   `self.commit_action(…)` in the same function. All 41 remaining
   `OpOutcome::refused` sites live in `crates/viewer/src/session.rs`;
   16 functions matched.
2. Every helper returning `Result<_, Refusal>`
   (`grep -rn "Result<[^>]*Refusal>" crates/viewer/src/`), then each
   caller — for pre-checks raised through `?` rather than an early
   return. Five helpers: `driver_of` (`session.rs:833`),
   `guard_driven` (`:842`), `require_kind` (`:1334`),
   `part_catalogue` (`:779`), and `probe::probe_bounds` with its seed
   reader in `session/probe.rs`.

## Blind spot 1 — CLOSED

*A pre-check separated from its commit by a helper call, where the
helper does not itself name `Refusal`.* Discharged for `session.rs` by
the #1846 style review, which walked every document read that precedes
a commit and classified each as either data the edit needs, a genuine
lookup, the cascade order, or one of the four gates #1846
dispositioned. Nothing was left over. **Closed for `session.rs`; not
run for any other file.**

## Blind spot 2 — OPEN

*A pre-check that never mentions `Refusal` at all*, because it returns
`OpOutcome::default()` and silently declines instead of refusing. Both
patterns keyed on a refusal being constructed, so a door that does
nothing quietly is invisible to them. Not searched. The shape to look
for is an early `return OpOutcome::default()` guarded by a condition
about the document.

## Blind spot 3 — OPEN, and the largest

**Both patterns keyed on the type `Refusal`.** The rule they enforce —
layer 3 must not restate what a lower layer refuses typed — is about a
LAYERING, not about one enum, and `crates/viewer/src/` holds 21 other
typed fault enums (`grep -rn "pub enum .*Error\|pub enum .*Fault"
crates/viewer/src/`). One carries the same shape one layer down and
was found by the #1846 style review, not by either pattern:

- **`PlacementError::SamePick`** (`crates/viewer/src/placement.rs:216-223`).
  Its doc-comment names the lower rule it duplicates: *"the tool
  refuses here rather than authoring the edit the solve would refuse
  as a self-mate."*

It differs from #1846's defect in one way that matters and must not be
skipped over: the lower refusal arrives at **solve time**, not at the
edit door, so the pre-check buys the user an answer *instead of* a
landed-then-broken node rather than *ahead of* an identical answer.
That is the same trade `add_profile`'s doc-comment states and #1846
dispositioned as correct for `require_kind`. It also STATES the
duplication rather than hiding it, which is the discipline working.

The review found a second, `BlendError::NoEdges`, whose lower rule was
an evaluation refusal of an empty blend selection. That rule now lives
at the edit and load doors (`Select::fault`: a set of edges holds at
least one name), so the trade above no longer held for it and it is
gone: the blend tool authors no op while it holds no edge, and any op
it does author takes the insert's own refusal.

So this is not a claim that `SamePick` is a defect. It is the record that
**the sweep never looked**, that the rule generalises past `Refusal`,
and that `crates/viewer/README.md`'s delegation clause is written about
`Refusal` alone while the other 21 enums have no such clause anywhere.

## The one gate the sweep found and left standing

`driver_of`'s `Refusal::NoSuchSlot` (`session.rs:837`) IS a condition
`apply` refuses typed (`EditError::UnknownNode` / `UnknownSlot`,
`crates/editor-core/src/edit.rs:1942-1947`), and it is deliberately
kept: `driver_of` must run anyway to get the driver for
`DrivenByExpression`, and it reads `props::slot_rows` — the panel's
projection — not the node's slot vocabulary, so the two conditions are
not the same set. Recorded here because "a lookup, not a pre-check" is
the load-bearing distinction and the case that most nearly fails it.

## Blind spot 2 — RUN, and empty (VIEW orchestrator, 2026-09-04)

The shape this item said to look for was *"an early
`return OpOutcome::default()` guarded by a condition about the
document"* — a door that declines silently instead of refusing, and so
is invisible to both of #1846's patterns because neither fires without
a `Refusal` being constructed.

Run against the tree at `8604dfb3`:

- `return OpOutcome::default()` across `crates/viewer/src/` — **one
  hit**, `session.rs:1088`, inside `commit_gesture`. It is **not an
  instance.** It is the ratified no-move rule (*a gesture that never
  previewed commits nothing*), it is argued for six lines above itself,
  and the condition it tests is about the GESTURE, not about the
  document — there is no lower door that refuses it, because there is
  no edit.
- `OpOutcome::default()` in any position — 19 hits, all tail-position
  successes.
- No guarded (`if` / `let Some` / `let Ok` / `match`-arm) construction
  precedes any of them in `session.rs`.

**What this sweep could not match**, stated because the item's own
argument is that an undisclosed blind spot is an unverified claim:

- a door that declines by returning a *non-default* outcome that
  nonetheless does nothing (an empty `previewed`, a `superseded` with
  no entries) — the pattern keys on the constructor, not on the
  emptiness;
- a decline expressed as an `if` with no `else` around the commit,
  where the function falls through to a shared tail — the commonest
  spelling of "quietly do nothing" and the one a `return` grep cannot
  see;
- anything outside `crates/viewer/src/`.

**Blind spot 2 is CLOSED for the `return`-shaped spelling and stays
open for the fall-through spelling**, which nobody has looked for.
Blind spot 3 (the rule generalises past `Refusal` to the other 21
typed fault enums in the crate) is untouched and is the large one.

## Blind spot 3's sibling, found by the `is_instance` lane (2026-09-20)

`is-instance-collapses-absent-and-wrong-kind` (VNEWS) names this file
in its `refs:`, and its sweep ran the class *a door that answers a
question with more than two answers by discarding all but one bit*
over every `fn … -> bool` under `crates/viewer/src`. That pattern has
the same shape of hole blind spot 3 records, one level over: **it keys
on the type `bool`, and the class is about discarded ANSWERS.** Two
members it could not match, both verified at the site:

- **`tree::downstream_of_mate(id, error) -> Option<RowStatus>`**
  (`crates/viewer/src/nodes.rs`, the `fn` at `:380`). Its `None` stands
  over three documented and quite different causes: the error is not a
  mate fault at all (`let … else`), the row's own id is among the
  blamed mates (so it is the cause rather than downstream of one), and
  the fault names no mate (`blamed.into_iter().next()?`). A caller
  cannot tell "not a mate problem" from "you ARE the problem".
- **`drafts.rs`'s `let _refused = self.profile_edit(doc, node).is_err();`**
  (`crates/viewer/src/drafts.rs:559`). A typed `Result` is reduced to a
  bool and then the bool is discarded too, on a comment's promise that
  *"a refusal drops the draft (`profile_edit`'s contract) and is said
  by the pane when it next draws."* Whether the pane does say it is
  exactly what the binding stops anyone from checking here.

Neither is claimed as a defect; both are the record that the pattern
could not see them. `tree.rs` is VNEWS's and `drafts.rs` is CHROME's
and VIEW's, so neither is this file's to fix.

Moved from VDOC to CHROME on 2026-11-20, by `git mv`, when VDOC merged into CHROME: VDOC held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CHROME carries.

## Closed (2026-12-24, tracker clean-up): not wanted

The row records what one sweep could not match and says of its remaining entries that neither is claimed as a defect. The sweep was accurate at one merge base, nothing re-runs it, and the code it read has been replaced since, so there is nothing here to build.
