---
id: a-booleans-decision-log-is-most-of-what-its-result-weighs
kind: issue
title: A boolean's decision log is most of what its result weighs
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found while bounding a document's kept results
(`crates/editor-core/src/eval/resident.rs`, 2026-12-24). A node's
value holds the decisions its operation took (`NodeValue::verdicts`,
`crates/editor-core/src/eval/mod.rs`; one `Verdict` a decision,
`crates/geom-core/src/k_stats.rs`). In a boolean they go by the pairs that it
compared, and they outweigh the body it made.

Memory held by one state more of a holed plate less another, shifted beside
it, each with the same square grid of holes, and what of it is the verdicts:

| holes in each | one state | its verdicts |
|---|---|---|
| 16 | 12.0 MB | 9.6 MB |
| 25 | 20.9 MB | 19.1 MB |
| 49 | 95.7 MB | 96.9 MB |

(The first figure is the process's, which reuses what an earlier state freed,
so it can read low.) An entry is 16 bytes, so the last row's is six million
decisions. The escalations are next to nothing and the marks 0.2 to 1 MB.

Two results share a log only where one is the other handed on: a node that a
run did not evaluate again holds the same allocation. Each state of a node
that did run, as every step of a drag makes one, has a log of its own. How
much of it repeats the state before's was not measured.

**What it costs.** The store keeps a few states of a document, a fixed number
of them (`eval/kept.rs`), so an edit that moves the 49-hole cut holds about 96
MB for each. Every evaluation pays it, a drive's leaves and a script's among
them.

**What reads the log.** `resolve::vdiff`, entry by entry in order, so it can
be packed or shared, and not dropped unless every reader is looked at first. An
entry is a predicate, a sign and a role: runs of equal entries, or a log kept
as its differences from the state before, are two ways to look at.

## Read 2026-12-26 (nothing run)

Which readers of the log are there besides `resolve::vdiff`? In
`crates/editor-core/src/eval`, these:
- `members.rs`: `family_value` copies every member's log into one for the
  family (`to_vec`, then a new `Arc`), while the members keep their own. So a
  family of booleans holds each decision twice. A refused family's log is
  gathered the same way in `eval_family`.
- `store.rs` compares two results' logs for equality.
- `mod.rs` asks, in a debug assertion, that a served log starts with the
  decisions just retaken (`starts_with`).
All read in order or compare whole, so runs of equal entries would serve them.
The family's copy could be a list of its members' `Arc`s, which needs no packing.
Not looked at: readers outside `crates/editor-core/src/eval` and `vdiff.rs`.
