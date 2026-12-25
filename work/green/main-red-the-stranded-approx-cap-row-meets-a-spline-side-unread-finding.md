---
id: main-red-the-stranded-approx-cap-row-meets-a-spline-side-unread-finding
kind: issue
title: main red: the stranded Approx cap's row meets a SplineSideUnread finding that its assertion does not list
status: open
opened: 2026-12-25
priority: P2
cost: L
---


Found by SCALAR's after-merge slow run for PR 10934, and not that PR's.

## What

`sweep`'s
`offc_r1_probes::a_skinned_base_approx_face_earns_the_germ_pair_refusal`
(`crates/sweep/tests/offc_r1_probes.rs`), a slow row, panics at line 560,
on "every finding is the stranded cap's". Its list allows
`DescriptionNotAdjacent`, `ApproxCertification`, `Pcurve` and
`SliverDihedral` at `WedgeCheck::Image`. The body now also answers one
`SplineSideUnread`.

## Where it is red

The same message on main at `229dae4d8a` (just before PR 10934),
`d91aac83bb` (its merge), `232fb375b9` and `6eef550e4d` (2026-12-25).

## Likely cause, by reading and not bisected

PR 10970 (`449fde33fa`) made check 6 refuse a spline side that it cannot
read, and brought `SplineSideUnread` into `topo`. The row that it closed,
`a-spline-loop-whose-rows-do-not-lift-is-exempt-from-check-6`, names this
very test as one of the faces that were exempt. If so the finding is
right, and the cure is one more arm in the test's list.
