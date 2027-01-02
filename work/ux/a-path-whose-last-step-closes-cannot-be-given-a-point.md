---
id: a-path-whose-last-step-closes-cannot-be-given-a-point
kind: issue
title: A path whose last step was filled in as Start (close) goes back to it when point is picked
status: open
priority: P3
cost: E
opened: 2027-01-02
---

Driven in the viewer on 2027-01-02 while drawing a thread's outline. **New
path**, **Add step**, and then **Insert step after** the last row with **line
to** picked, three times, with no number typed in between. The filled-in
points go round a square, so the last one comes back to the start and is
written as `Start (close)`. A path cannot close, so it fails: "the path closes
on its start, and a path ends open. Recourse: end its last step somewhere else
than its start".

The way to do that is the row's target, `Start (close)` ▾ → `point`. Picking
`point` changes nothing: the row still reads `Start (close)`, and nothing is
said. I read no code for the cause. A point that lands on the start is written
as the closing target (PR 9033), and `point` may start at the start, which
would close it again.

Typing each step's numbers before adding the next avoids it. On a path, a
filled-in step could stop short of the start, and `point` could open at a
place that is not the start.
