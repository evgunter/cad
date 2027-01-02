---
id: the-straight-walls-level-cut-refuses-on-a-wall-of-revolution-at-a-fine-epsilon
kind: issue
title: A level cut of a straight closed wall of revolution refuses GraftRecertify at 1e-9
status: open
opened: 2026-12-26
priority: P1
cost: M
---


The solid is `topo::test_support::round_barrel(true)` (a cylinder of radius 1
from `z = 0` to `z = 1` on one rational net), parted at `(0, 0.5)`. `subtract`
of a half space bounded by the plane `z = 0.5` builds at 1e-6, `π/2` to 2.2e-9,
its mesh closed. At 1e-9 and at 1.37e-12 it refuses:

`GraftRecertify(Escalated { check: PlaneNurbsHull, .. })`, predicate
`SectionLimbRead::HullSupChart`, margin `[0, 2.75e-9]` at 1e-9 and
`[0, 3.6e-7]` at 1.37e-12.

The other wall of revolution, `round_barrel(false)`, builds the same cut at 1e-9
and 1e-6 (1.37e-12 was not run).

The refusal does not come from how the parting line is read. It is the same at
1e-9 with `describe_edges` taking every edge inside one spline record unread, as
171d5690e74 has it, and with PR 11649's rule in its place.

Not traced: the margin's upper end is wider at the finer ε, so what is bounded
there is likely the fitted ring's hull and not the wall's place.

Driven in a throwaway merge of `splinewall/seam-ring` at 171d5690e74 with PR
11649, whose fixture stated each rim of `barrel_solid` as a row of the wall's
net; `barrel_solid`'s own rims assume the 16-gon.
