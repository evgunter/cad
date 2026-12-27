---
id: a-threads-mesh-has-more-area-than-the-thread
kind: issue
title: A thread's mesh has up to five per cent more area than the thread
status: open
opened: 2026-12-27
priority: P3
cost: M
---

The triangles of a thread's mesh add up to more area than the thread has: up
to 5 % more on M6 x 1 with every wall a fit, at a chord of 0.1 mm, while their
volume is within 0.1 %. With the crest and the root as cylinders it is 0.5 %
more at 3 turns and 1 % at 20.

Triangles inscribed in a smooth wall come to less area than it has unless they
lean against it, so some do. The cause is not traced.

## Done when

The mesh's area converges on the wall's as the chord shrinks, or the reason why
it does not is written at the mesher.
