---
id: a-rod-cut-from-a-bend-takes-minutes-to-refuse-over-a-box-since-its-crossings-have-a-closed-form
kind: issue
title: A rod cut from a bend over a box takes 24 minutes to refuse: the region's meetings are decided on products of the crossings' closed forms
status: open
opened: 2027-01-02
priority: P2
cost: M
---


A disc of radius r turned a quarter about an axis 3 from its centre, less a rod of radius r − 0.4 and length 3 that stands
on the same plane, half a unit toward the axis, on the other side of it. One variable sets r, 1 ± 1e-6; one leaf at
`Sym<Interval>`, ε 1e-9, on a shared cloud machine. The members build at `f64`.

| the crossing's root | the document |
|---|---|
| searched | refuses in about 7 s, on `ConicQuadricRead::SubSide` |
| in closed form | refuses in about 24 minutes, as `FallbackExtentUnsupported` |

The refusal is the later stage's: the root is no longer what stops it. Six samples of the stack over seven minutes are all
inside the symbolic tier, reducing products and quotients of forms (`sym::form::settle_parts`, `Poly::div_exact_capped`),
asked by `topo::region`: three by `region::meetings` through `curve_pair::Span::end_rule`, and three by a region leg's
comparison of two ends. No sample found the time in the root itself.

**Not traced**: whether a cap that bounds a form's size should have met these, and which of the crossing's terms grow.
