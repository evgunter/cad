---
id: a-drags-older-run-takes-cores-from-the-newest
kind: issue
title: On a machine with few cores, the older run of a drag makes the last move's picture come later
status: open
opened: 2026-12-25
priority: P2
---

## What a person sees

Of a drag's runs, the oldest goes on beside the newest
(`crates/viewer/src/evalseam.rs`, `ThreadEvaluator`). When the pointer
rests, that older run may still be in a step, and the two share the cores.
With few of them the newest one's picture comes later for it.

From the last move to its picture, median in ms, release build, as the review
of PR 11194 measured it (10 drags in two rounds):

| Document | cores | every older run given up | the oldest goes on |
|---|---|---|---|
| 40 blocks and a bored 100-gon | 1 | 248 | 343 |
| 40 blocks and a bored 100-gon | 2 | 139 | 162 |
| 200 blocks, one dragged | 1 | 186 | 210 |
| 200 blocks, one dragged | 2 | 135 | 136 |

On 4 cores the cost is within the spread. The review's figures there (21 drags
in three rounds, median and quartiles):

| Document | every older run given up | the oldest goes on |
|---|---|---|
| 40 blocks and a bored 100-gon | 99 (91 to 102) | 105 (96 to 113) |
| 40 blocks and a bored 400-gon | 501 (473 to 518) | 502 (477 to 610) |
| a bored 400-gon | 479 (465 to 539) | 503 (484 to 538) |
| 200 blocks, one dragged | 64 (52 to 71) | 62 (52 to 74) |

The author's, of 9 drags each and before the PR's last changes, had medians
95 to 108, 504 to 720, 580 to 655 and 58 to 66 for the same four, with ranges
that overlap in each. The review did not see the second of these again.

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

## Read 2026-12-26 (nothing run)

Can the older run see that the newest has a step ready? Not today. The board
that holds what is ready (`Board`, in `Desk`, `crates/editor-core/src/eval/crew.rs`)
belongs to one run, and `Board::take` picks from its own `ready` alone.
What the runs share is the kept store (`eval/kept.rs`): it numbers the runs and
lists those still going, but holds no word of a step that is ready and not begun.
So the first repair needs a new count shared by the runs, and a `Wake` for the
older run's seats when it falls to zero.
The second has a place to go in: where a run is over kept results,
`eval/mod.rs` builds its `Seats` as `Seats::here()` with `lent` set, so `most`
and the pools' widths (`width`) are the same for the oldest run as for the
newest. A run does not know there which of the two it is, and it is the newest
when it starts, so a narrower pool can apply only to steps begun later.
