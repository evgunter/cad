---
id: a-node-past-a-walls-side-takes-three-seconds-to-refuse-beside-a-cylinder
kind: issue
title: A node past a wall's side takes about 3 s to refuse beside a cylinder since the seated nets landed
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Measured by PR 10021's reviewer (2026-12-23), over 392 poses of a spline
wall whose section with its partner has a node at or past the wall's side,
at ε 1e-6, one run at a time:

| tree | time |
|---|---|
| `096fe0114` (PR 10021 before it took PR 9826) | under 170 s |
| `94244cab2f` (PR 10021 with 9826 merged) | 275 s |
| main `a60951674` (9826 in, 10021 not) | 486 s |

So the cost came with PR 9826's seated nets, and is main's. No answer is
wrong. A certificate or a plain arc takes 0.05 to 0.1 s. The slowest poses
are refusals, about 3 s each: the cylinder with the node past the middle of
a side (a = 1, v0 = -1), for one p = 0.1, k = 1.1 (3.3 s on main).

At 1e-12 one nearly osculating row went from an 80 s refusal to 823 s, now
refusing `Pinched`; the open question of an arc's end that no rung can
place (branch `sectarms/side-end-one-ladder`) is the cure for that one, and
may be for these: measure on it first.

## Owed

Where the 3 s go, and a refusal that costs about what a certificate does.
