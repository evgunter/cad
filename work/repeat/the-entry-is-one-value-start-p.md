---
id: the-entry-is-one-value-start-p
kind: unit
title: The entry is one value, start(p), in place of Open and its three directors
status: closed
opened: 2026-12-26
priority: P1
cost: M
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
branch: repeat/start
pr: 11400
closed: 2026-12-26
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`. The spec is `docs/PATHS-DESIGN.md` §2 *The state* and
*Directors*, and §3.

- `start(p)` gives the plain point. `.angle` and `.toward` on it give the
  absolute bearing at the start.
- **Deleted at the entry**: `Open` as an authoring value, `Open.at`,
  `Open.angle`, `Open.toward` and any entry `.to`. So a chain can no
  longer bind its first direction before its first point.
- `Open` keeps its two fused rows, `arc_fillet` and `arc_fillet_arc`,
  which return an open fillet:
  `the-four-fillet-verbs-and-their-arrival-states-retire` rewrites their
  callers and deletes it.
- The rows of `.at`, `.angle` and `.toward` that bind a fillet's or an
  arc's arrival stay for now: `the-four-fillet-verbs-and-their-arrival-states-retire` deletes them.
- The stored step and every surface (Python, the viewer, the guide, the
  demos) move in the same PR. Goldens are re-blessed and listed.

**Done when** no function but `start(p)`, and a director on its result,
returns a tip that has no incoming bearing, apart from the open-fillet
states that `the-four-fillet-verbs-and-their-arrival-states-retire` deletes.

Review: single, style. The compiler finds every caller, and no geometry
moves: a step list shortens only where a direction was written first.
Difficulty S.
