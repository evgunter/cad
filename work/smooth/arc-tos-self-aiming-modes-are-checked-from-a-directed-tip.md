---
id: arc-tos-self-aiming-modes-are-checked-from-a-directed-tip
kind: unit
title: arc_to(Bulge | Via | Center) is admitted from a Directed tip, its departure checked against the bound direction
status: closed
opened: 2026-12-24
priority: P1
cost: M
pr: 10865
branch: smooth/arc-modes-at-directed
closed: 2026-12-25
---

`docs/PATHS-DESIGN.md` §2 Legs (PR 8631): from a `Directed` tip a
self-aiming arc "checks its start tangent, as an angle levered by the
arc's own arm (the lesser of radius and chord), and refuses
`DepartureOffDirection`, or `JunctionCusp` where it leaves in reverse".
Today `ARC_TO_DIRECTED` (`crates/profile/src/path/program.rs`) admits only
the bearing-taking modes, so `.tangent().arc_to(Center { … })` cannot be
written though the page says it can.

## What is true when it is done

- `ARC_TO_DIRECTED` admits `Bulge`, `Via` and `Center`, each to a point,
  `Start` and the token, and the typed row takes them.
- **The check is the one that `ellipse_to` runs**: `departure_check` through
  `PartialPath::leaving_as_bound` (`path.rs`), over `ArcVerbLeg::start_arm`.
  No second check is written.
- A `Bulge` or `Via` flat enough to lower to a line has no arc's arm. It is
  read along its chord, over the chord's length. A row pins it.
- The document layer, Python (`PathDirected.arc_to`) and the viewer admit
  the same modes, and the census binds them.
- The page's *Not yet* row for a self-aiming leg names `arc_onto` alone, and
  points at REPEAT's
  `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`, which
  reshapes that verb and so gives it its row.

Which arm the check reads after `.tangent()` is an open choice of Ev's,
`the-pages-walk-reads-a-joint-over-one-arm-and-validation-over-the-lesser-of-two`.
This unit reads whatever `departure_check` reads, so it does not wait on it.

It waits on `arc-to-gains-the-end-mode` because both widen the one row.

## Review

Tier **single (FULL)**: a check with a tolerance, at a new state.

## Closed

PR 10865. `Bulge`, `Via` and `Center` run from any bound direction, checked
against it, and refuse where the arc leaves another way. Such an arc lies
along the direction by today's values alone, so its wall reads `Unproven`.
`arc_onto` is REPEAT's.
