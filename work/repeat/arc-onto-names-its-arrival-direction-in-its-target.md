---
id: arc-onto-names-its-arrival-direction-in-its-target
kind: unit
title: arc_onto(target, dir) is one step, and is checked where a bearing is bound
status: closed
opened: 2026-12-26
priority: P1
cost: M
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
branch: repeat/arc-onto
pr: 11501
closed: 2026-12-26
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`. The spec is `docs/PATHS-DESIGN.md` §2a item 6, §2
*Legs* (self-aiming legs) and *Closure*.

- The target carries both the point and the direction: `Point(p, dir)`,
  `Start(dir)` or `StartArrivesTangent`. The director that follows
  `arc_onto` today is part of the step.
- It is admitted from a Point, and from a `Directed` tip, where its
  derived departure goes through the check that `arc_to` and
  `ellipse_to` use there (`PartialPath::leaving_as_bound`).
- **Deleted**: the states `ArcOnto` and `ArcOntoStart` with their
  director rows, `Pending::Onto` and `Walk::onto_start_drawn`.
- Every surface moves in the same PR: the stored `Step`, names, trace,
  the viewer and Python. Saved documents are not migrated: re-bless the
  goldens and list what moved.

**Done when** no `arc_onto` state exists between two steps, the `Directed`
row has a test for each side of its check and for a reversed departure,
and the example of §2a item 6 is a test as it is written there.

Which arm the check reads is `the-pages-walk-reads-a-joint-over-one-arm-and-validation-over-the-lesser-of-two`'s question. Use the check as it stands.

Review: single, full. The step is stored, and the `Directed` row is new
behaviour. Difficulty M.

## Closed

2026-12-26, PR 11501. `arc_onto` takes a `DirectedTarget` and is one step
on every surface, from a point or a directed tip. A flat one leaves along
the line it draws and arrives as `arc_to`'s flat leg does.
