---
id: a-held-pick-costs-tens-of-milliseconds-on-die
kind: issue
title: each change of a draft held between two spaces costs about 70 to 90 ms on die, on the thread that draws
status: open
opened: 2026-12-23
priority: P2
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
