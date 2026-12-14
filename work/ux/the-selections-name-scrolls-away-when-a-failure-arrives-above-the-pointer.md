---
id: the-selections-name-scrolls-away-when-a-failure-arrives-above-the-pointer
kind: issue
title: the selection's name and Delete scroll out of view when a failure arrives above the pointer
status: open
opened: 2026-12-13
priority: P3
cost: M
design: true
---


## Finding

Two rules meet in the inspector. One is the inspector order Ev ratified
on PR 8950 (`work/ux/the-properties-pane-buries-the-selection.md`: the
open tool first, then the selected node's name, status and Delete,
then its acts, values and folds). The other is the hold (`pane::hold`,
from `ux/editing`): nothing moves under a resting pointer.

When a run fails with the pointer resting on a value, the failure's
status arrives above the pointer. The hold then keeps the pointer's
row still by scrolling, so the name and Delete scroll out of view at
the top (PR 9151's FULL review, S5, its `j0.png`). Only the top status
line still says the node failed.

PR 9151's fix pass pinned the name and Delete outside the scroll,
above the open tool. That changes the ratified order, and the delta
review found that it cut Delete off in a narrow pane (the pin sits
outside the horizontal scroll). 9151 goes back to the ratified order,
so the cost stands until this row is decided.

What needs deciding is where the selection's name, its failure, and
Delete sit relative to the open tool and the scroll, so that a failure
arriving above a resting pointer neither moves what is under it nor
hides which node failed. It changes a ratified layout, so it goes to
designers and then to Ev.
