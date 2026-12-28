---
id: cousins-in-one-frontier-level-reach-one-store-key-at-the-same-moment-and-each-computes-it
kind: issue
title: Cousins in one frontier level reach one store key at the same moment and each computes it
status: open
opened: 2026-11-29
priority: P2
cost: M
---



Left by the node-store unit (`boxfinish/node-store`). A drive's node
store (`crates/editor-core/src/eval/store.rs`) has one publisher per
key and no wait: a leaf that finds a key claimed by another leaf
computes the node itself, uses its own result and publishes nothing
(the store's header, "One publisher per key", says why no leaf waits).
Two leaves of one frontier level that reach one key at the same moment
therefore both compute it.

**Measured** on the tour's certified study, the 512-leaf real study
(`demo-tour certified`, release, main's tree with the switch on, the
default rayon pool of 4 threads, the store on): 64 duplicate node runs
of 3,217 built (2.0%), 1.50 s of the 20.0 s of op time built (7.5%).
The drive is 8.0 s against 48.9 s with the store off all the same.

| node | duplicate runs | op time |
|---|---|---|
| 37 (second hole's extrude) | 22 | 0.81 s |
| 29 (first hole's extrude) | 17 | 0.60 s |
| 62 | 11 | 0.05 s |
| 47 | 7 | 0.03 s |
| 33 | 5 | 0.00 s |
| 25 | 2 | 0.00 s |

**Done when** a schedule orders or groups the frontier so that a key
has one computer: staying on rayon, with no leaf waiting on a claim.
Measured by the duplicate share falling under a couple of percent on
the same study.

**Constraint:** it may not change which leaf publishes in a way a
reader can see (DESIGN `[determinism]`): verdicts, every leaf and its
receipt, the drive's total, `serialize()` and `content_key` stay the
same with the store on or off and on one thread or many
(`a_drive_serves_a_node_result_once`'s rows).

A cost, not a correctness matter: a duplicate's result equals the
published one by the key, and a debug build asserts that where the
entry is held by the time the duplicate finishes (`Duplicate::check`).
