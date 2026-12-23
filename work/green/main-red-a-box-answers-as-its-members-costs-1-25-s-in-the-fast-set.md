---
id: main-red-a-box-answers-as-its-members-costs-1-25-s-in-the-fast-set
kind: issue
title: Main red (fast set): a_box_answers_as_its_members_or_escalates costs 1.25 s, over the 1 s bar, and fails the gate of every PR that tests topo
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: E
refs: [9850, 9964]
---

`topo::all a_turned_side_leaves_another_record::a_box_answers_as_its_members_or_escalates`
came in with PR 9850 (merged 2026-12-23 10:22Z). `test (kernel)` fails on it in
two unrelated PRs, by `scripts/check-fast-set-times.py`'s own reading:

| PR branch | job | scaled to the median runner | alone |
|---|---|---|---|
| `vigil/gate-long-pole` (no Rust file) | 158526993072 | 1.250 s | 1.363, 1.368, 1.370 s |
| `ciw/decided-sweep` | 158526371319 | 1.248 s | 1.554, 1.556, 1.559 s |

The test passes; only its cost is red. It reads 2 boxes and up to 5 members of
each at every point of `points()`, and asks for more than 100 answered points.

**What done is.** Fewer points at the same floors, or the row in the slow set of
`.config/nextest.toml`.

## Closed (2026-12-23)

Main lists the row in the slow set since `143b2b221a`.
