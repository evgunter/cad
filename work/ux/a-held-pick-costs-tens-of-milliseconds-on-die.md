---
id: a-held-pick-costs-tens-of-milliseconds-on-die
kind: issue
title: Investigate whether a draft held between two spaces can cost less than its 70 to 90 ms a change on die, on the thread that draws
status: open
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

While a mate is held between two spaces, `DocSession::relating`
(`crates/viewer/src/session.rs`) tries both ways out on scratch
documents, once for each change of the draft over one landed run, on the
thread that draws. Release build, one body held against a bench of two
boxes added to each corpus document (`tests/group_pick_review.rs`,
`what_a_held_pick_costs`, ignored; run it with `--release`):

| document | one whole evaluation | the held offer | both tries |
| --- | --- | --- | --- |
| die, 57 nodes | 690 to 820 ms | 1.4 to 1.7 ms | 69 to 87 ms |
| die_composed_tour, 31 | 630 to 760 ms | 1.8 ms | 91 to 115 ms |
| kitchen_sink, 20 | 109 to 132 ms | 0.4 to 0.5 ms | 25 to 34 ms |
| corner_table, 19 | 88 ms | 0.4 ms | 10 ms |

The aim was 50 ms on die. Before the scratch runs started from the
landed one it was 1.17 s.

Where one run of it goes on die, 69 ms in all:

- moving the placement, 33 ms: the draft's proposal 10.5, writing it on
  the scratch document 9, the evaluation and its solve 8.5, the second
  proposal that asks whether the draft still holds anything 5;
- placing the body here, 36 ms: writing the copy 3.5, its evaluation 8,
  the proposal 6, writing it 3.5, the evaluation 8.5, the second
  proposal 5.

No evaluation is repeated: each of the three is of another document, and
each reuses all but what changed. What is left is spread evenly, so the
next step is the worker, or making an evaluation that changes nothing
cost less than 8 ms.

## 2026-12-26: P1, to investigate and not yet to fix

Ev, in chat: raise it, phrased as "investigate this" rather than "fix
this", because a fix that turns out really complicated should be
deferred. It was P2, under the title "each change of a draft held between two spaces costs about 70 to 90 ms on die, on the thread that draws".

The row asks for the time to be measured again and traced to its cause,
and for the size of each cure to be known. Any fix named above is a
lead, and not the task.

- **A simple cure** is made, and closes this row.
- **A really complicated one is deferred**: what was found goes into a
  row of its own for the fix, which cites this section, and this row
  closes on it.

## Read 2026-12-26 (nothing run)

- The number of tries is not fixed at two. `DocSession::relating`
  (`session.rs`) calls `try_into` once for each space that
  `PlacementEditor::off_target` lists, then `try_here` once. A draft whose
  rows reach two other spaces likely costs one more "moving the placement",
  33 ms on die. The table is for one held row.
- For the worker: the panel already has a state for an answer that is not
  current. `relating_shown` gives the last answer of the same placement with
  `false`, not to be pressed, while a run is out. The tries read the landed
  pair, a clone of the tool and the shared `KeptResults`, and write only
  `Relating`. Whether those can cross a thread was not checked.
