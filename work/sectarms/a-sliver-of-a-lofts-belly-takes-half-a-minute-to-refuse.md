---
id: a-sliver-of-a-lofts-belly-takes-half-a-minute-to-refuse
kind: issue
title: A box clipping a barrel's belly 100 eps from its top takes 35 s to refuse DescriptionUncertified
status: open
opened: 2026-12-24
priority: P2
cost: M
---


The square barrel of half-widths 1, 1.4, 1 at z = 0, 1, 2 (v-degree 2), in
common with a box whose face is `x = 1.4 − 1e-7`, at ε 1e-9. It refuses,
typed and before the result gate, after 31 to 36 s in a test build at opt 1
with other runs beside it:

`Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: ResidualExceeded { check: EndpointStart, sample: 0, margin: 6.27e-7 } })))`

At a width of 1e-5 it builds in 3 to 4 s, and at 1e-6 it refuses `Escalated`.
Where the time goes was not read. The margin is six times the width: the
minted edge starts that far from its vertex.
