---
id: main-red-a-part-instanced-twice-counts-resolves-its-door-no-longer-makes
kind: issue
title: main red: a_part_instanced_twice_is_replayed_once counts resolves that the door no longer makes
status: open
opened: 2026-12-23
priority: P2
cost: E
---

`editor-core`'s
`atrest_carried_coincidence::a_part_instanced_twice_is_replayed_once`
(`crates/editor-core/tests/atrest_carried_coincidence.rs:814`) fails at
its premise, "the part's replay resolves the part below" (`:874`). It is in
the slow set, so a PR runs it only when it edits the file. PR 9877 did, and
its slow-set job is where it was seen (2026-12-23, head `05ef5f0a50`).

## Why

The test counts how often the store of versions is asked for a part while the
door runs, as its measure of how many replays there were. Since f7e4d2b771
(PR 9816) the door reads the parts its run read
(`Evaluation::parts_as_read`), and asks the store for none, so the count is
0 whether a part is replayed once or once per instance. Read from the code
and the failure; main itself was not run.

## What is needed

The property still matters: a part instanced twice is replayed once. The
test needs a measure of replays that the door still makes, not a
resolver count.

## Merged from `main-red-two-carried-coincidence-rows-assert-what-9873-and-9818-moved`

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

### Fix

The first wants the words the sentence now says. The second needs another
measure of a replay than the resolver's count, since that count can no longer
tell one replay from two.

### Update, 2026-12-23

PR 9877 re-worded the first row's assertion, and it passes in PR 9530's slow set
(run 51326509861, merged with main `42c927aa72`). The second is still red on
main at `42c927aa72`, probe run 51342022834. Probe run 51309875303 shows both
red on main at `9fd4c9ebb5`; run 51300656583, cited above, was replaced before
it ran.
