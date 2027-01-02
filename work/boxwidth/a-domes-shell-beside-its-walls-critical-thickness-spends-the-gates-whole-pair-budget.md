---
id: a-domes-shell-beside-its-walls-critical-thickness-spends-the-gates-whole-pair-budget
kind: issue
title: A dome shelled at a wall within 3e-7 of its critical thickness spends its cavity gate's 65,536 pairs over a box: 135 s and a single allocation of 2.7 GB
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Found by PR 11992's reviewer, and the same on main 6290b964f24 (2027-01-02).

A dome about `y`, in sixty-fourths of a metre: a foot of radius 4 and height 1, and
a sphere's cap from its edge to (0, 3), about (0, -2). Shelled with a wall of
`(√14 − 3)/64 − 3e-7`, moving by ±1e-7 at `Sym<Interval>`. There the cavity's foot
is about 4e-7 m high, and the box changes it by a third either way.

`topo::shell` answers `CavityUncertified` with `EngineRefusal::Budget` at 65,536
pairs, after 135 s. Under a limit of 9 GB of address space one run died on a single
allocation of 2.7 GB and one went through. At a wall of 1/256 m the same dome shells in 5 s.

**The refusal is honest.** What is asked for is that it comes sooner, and without
the memory: each pair read makes new symbolic nodes, which the session keeps.
Which pairs it splits is not traced.
