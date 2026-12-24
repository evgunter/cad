---
id: main-red-two-carried-coincidence-rows-assert-what-9873-and-9818-moved
kind: issue
title: two carried-coincidence rows are red on main: one reads the old copies wording, one counts part resolves the door no longer makes
status: closed
priority: P2
cost: E
refs: [9818, 9873, 9530]
opened: 2026-12-23
closed: 2026-12-24
---

Both are in `crates/editor-core/tests/atrest_carried_coincidence.rs` and in the
slow set, so the PRs that moved them did not run them. They failed in PR 9530's
slow set (run 51280850259), whose code differs from main here in how a node's
result is read and in nothing either row asserts. A probe of main at
`9fd4c9ebb5` is run 51300656583.

- `a_carried_contact_is_quiet_by_the_parts_assertion_alone` (`:345`) asks the
  sentence for `, at copies `. PR 9818 took the word out of
  `FindingSubject::Copies`' sentence (`crates/editor-core/src/checks.rs`), which
  now reads `at Place .. and Place ..`. The row's other half, that the finding
  is quiet by the part's own assertion, holds.
- `a_part_instanced_twice_is_replayed_once` (`:874`) counts what the door
  resolves, and its premise is that the part's own door resolves the part below
  at least once. Since PR 9873 the door reads the parts its evaluation read
  (`Evaluation::parts_as_read`), and asks the resolver for none of them, so the
  count is 0.

## Fix

The first wants the words the sentence now says. The second needs another
measure of a replay than the resolver's count, since that count can no longer
tell one replay from two.

## Update, 2026-12-23

PR 9877 re-worded the first row's assertion, and it passes in PR 9530's slow set
(run 51326509861, merged with main `42c927aa72`). The second is still red on
main at `42c927aa72`, probe run 51342022834. Probe run 51309875303 shows both
red on main at `9fd4c9ebb5`; run 51300656583, cited above, was replaced before
it ran.

## Closed (2026-12-24, tracker clean-up): merged into `main-red-a-part-instanced-twice-counts-resolves-its-door-no-longer-makes`

The same work: one lane would do both in one change. Its text is carried there.
