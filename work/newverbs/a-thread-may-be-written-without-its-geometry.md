---
id: a-thread-may-be-written-without-its-geometry
kind: issue
title: Whether a thread can also be written without its geometry
status: parked
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P1
cost: M
design: true
blocked_on: [a-screw-wall-cut-square-keeps-its-screw, a-parts-verdicts-are-worked-out-again-for-every-copy-in-an-assembly]
---

Ev, PR 10203 (2026-12-24): "you can proceed, but i don't want to commit to
"always represent threads", given the performance concerns. the current
numbers seem pretty bad (though i don't know how they compare to the same
thing with plain cylinders)".

So threads are built as geometry, and this question stays open. What was
weighed for it is on that PR: a thread written as "cut" or "blank" (the hole
drilled and the shank turned), a setting on the assembly or the viewer, and
a note on a plain cylinder. The reports are on
`analysis/design-fork/newverbs-1223`, `thread-A-r7` for two written forms
and `thread-B-r7` against them. Do not build anything that would make a
second form hard to add.

**Measured, prototype threads against plain cylinders** (2026-12-24):

| | plain | threaded |
|---|---|---|
| cut 1 hole, 6 turns | 0.011 s | 0.24 s |
| cut 50 holes one at a time | 8 s | 250 s |
| cut 50 holes with one tool | 4.2 s | 95 s |

and a plain bolt against a spring with today's general spline walls:

| 1,000 copies in an assembly | plain | spring |
|---|---|---|
| evaluate | 0.5 s | 260 s |
| fit the tolerance and mesh | 1.2 s | 87 s |
| peak memory | 0.69 GB | 1.48 GB |

**Take it to Ev when a real cut thread is on main** and the reuse of one
part's answers for its copies is in, with this table measured again. What
no fix removes is the triangles, a hundred times as many or more.
