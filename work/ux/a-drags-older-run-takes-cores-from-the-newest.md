---
id: a-drags-older-run-takes-cores-from-the-newest
kind: issue
title: After the last move of a drag, the older run still going shares the cores with the newest
status: open
opened: 2026-12-25
priority: P2
---

## What a person sees

Of a drag's runs, the oldest goes on beside the newest
(`crates/viewer/src/evalseam.rs`, `ThreadEvaluator`). When the pointer
rests, that older run may still be in a step, and the newest one's picture
may come a little later for it. From the last move to its picture, median
and spread of 9, release build, 4 cores:

| Document | every older run given up | the oldest goes on |
|---|---|---|
| 40 blocks and a bored 100-gon | 95 ms (84 to 105) | 108 ms (87 to 116) |
| 40 blocks and a bored 400-gon | 504 ms (471 to 816) | 720 ms (471 to 876) |
| a bored 400-gon | 580 ms (498 to 963) | 655 ms (501 to 845) |
| 200 blocks, one dragged | 58 ms (49 to 90) | 66 ms (53 to 108) |
| a union of 12 blocks | 178 ms (126 to 442) | 169 ms (120 to 206) |

The spreads overlap in each, and four of the five medians are higher by 13%
or more, so there is probably a cost and its size is not known.
`app::drive::drag_rate` (`crates/viewer`) takes these figures.

It is P2: the design that both designers agreed on has the older chain never
delay the newer one (`a-copy-trails-its-body-by-an-edit-during-a-drag`), and
the wait at rest is the answer to where the person let the body stand.

## What would help

- The older run begins no step while the newest has one ready
  (`crates/editor-core/src/eval/crew.rs`). In a chain the newest one's step
  starts at once, so this is for wide documents.
- The older run works in a narrower pool, since what the two share in a
  chain is the cores inside their steps.
