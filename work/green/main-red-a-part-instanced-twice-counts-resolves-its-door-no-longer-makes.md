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
