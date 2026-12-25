---
id: main-red-a-held-marched-section-differs-in-the-node-of-its-witness-point
kind: issue
title: Main red: a test-build Boolean over a box panics 'a held value differs from the one derived again' on a marched section, whose witness point is a new node at each derivation
status: dispatched
opened: 2026-12-25
priority: P1
cost: E
---


`topo::kept_reading::Kept` compares a held section with the one derived again by their `Debug` text.
On a section that is marched, the texts part first at the symbolic node id (`geom_core::sym`'s `SymId`)
of the section's witness point. The enclosures printed beside the ids are the same. The point's
coordinates are no expression in the parameters, so each derivation gives them a new node (inferred from
the ids, not read in the code that makes them).

**Pose**, the shortest of nine that panicked, 24 to 35 s unoptimised: two rods of length 3 crossing at
right angles at their middles, radius 0.5 and p = 0.3 ± 1e-3, subtract, unite or intersect, through
`editor_core::drive::drive` at `Sym<Interval>`, ε 1e-9. There are twelve such differences in it.

**Measured** 2026-12-25 on main `dd5bc9d18e`, which holds PR 11105. With the check switched off the same
drives run to their end. PR 11182, which came after, checks a held reading once and not at each ask, and
its comparison is still the text. The pose was not run on a main that holds it.

It is a third cause of the panic that two closed rows had:
`work/green/main-red-a-held-section-is-compared-with-its-proved-again-mark.md` (a test's own mark) and
`work/green/main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows.md` (the number of
a deferred zero). A release build has no comparison, so for this cause no reader gets another answer.

**Owed**: nodes that a derivation makes afresh are left out of what the two are compared by, or are the
same at each derivation, and a row runs this pose.
