---
id: a-union-renames-what-its-members-hold-when-one-is-re-pointed
kind: issue
title: A cut put just before a union, or a union put into a run, renames every face and edge that the union carries
status: open
opened: 2026-12-24
priority: P2
cost: H
---

**What happens.** An operation that gathers bodies (a union, an
intersect, an assemble, and a cut for its tools) wraps the name of what
it carries in `From { read, of }`, keyed by the variable that the body
came through (`crates/editor-core/REFERENCES.md`, DM4). So the names
change when that variable does, and when such an operation is added.

**Run** (2026-12-24, branch `perf/probe-insertion`,
`j_a_union_in_the_run`), on a plate, two cuts, a union with a boss and two
more cuts, read at the plate's top front edge, which nothing touches.
The names are read as `[ev]` PR 10510 proposes, with cuts passing them on:

| Edit | The edge's name after the last cut |
|---|---|
| a cut before the first | the same |
| a boss added to the union's list | the same |
| a cut between the second cut and the union | another (`read` is the new cut) |
| a second union, between the last two cuts | another (one wrapper more) |

The same holds, by the definition of the key and not run, for a fillet put
on the end of a cut's tool: every face the tool left is renamed.

NS3 asks that a feature added elsewhere rename nothing that survives
(`crates/editor-core/src/names/README.md`).

**Two directions, neither weighed.**

- A member is keyed by an id minted when it is listed, as a profile's
  steps and a loft's sections are (N1: authored things are named by
  minted ids), and not by the variable that it reads. That would answer
  the third row and the tool's fillet. It changes DM4's "the key is the
  read", which was decided against keying by the operation read and did
  not weigh a minted id.
- An operation that adds bodies to one body, with that body in a seat of
  its own as a cut's `from` is. That would answer the fourth row for
  bosses. It is a second way to write a union, against DM4's "an
  operator's shape is its algebra's".

It is a design fork (`docs/DESIGN-FORK-PROTOCOL.md`), and starts once PR
10510 is decided.
